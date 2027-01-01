//! "Editar jogo": a conversa com o jogo aberto e a copia dos saves.
//! O jogo pergunta o que fazer e fica esperando; so quem tem a chave daquele jogo e atendido.
use crate::{
    encaixe::{direto, seguro, DESVIO},
    jogo::Jogo,
};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, VecDeque},
    fs,
    path::{Path, PathBuf},
    sync::{mpsc, Condvar, Mutex},
    time::{Duration, Instant, SystemTime},
};

type R<T> = Result<T, String>;
/// Quanto o jogo espera por um pedido antes de perguntar de novo.
const ESPERA: Duration = Duration::from_secs(4);
/// Sem noticia por este tempo, o jogo foi fechado.
const SUMIU: Duration = Duration::from_secs(6);

#[derive(Default)]
struct Canal {
    chave: String,
    fila: VecDeque<(u64, Value)>,
    respostas: HashMap<u64, mpsc::Sender<Value>>,
    visto: Option<Instant>,
}
#[derive(Default)]
pub struct Ponte {
    canais: Mutex<HashMap<String, Canal>>,
    sinal: Condvar,
    n: std::sync::atomic::AtomicU64,
}

fn sorteia() -> R<String> {
    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptGenRandom(h: isize, b: *mut u8, n: u32, f: u32) -> i32;
    }
    let mut b = [0u8; 16];
    if unsafe { BCryptGenRandom(0, b.as_mut_ptr(), 16, 2) } != 0 {
        return Err("O Windows não conseguiu criar a chave deste jogo.".into());
    }
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

impl Ponte {
    /// Deixa na pasta do jogo o endereco e a chave. O jogo le de novo a cada tentativa.
    pub fn liga(&self, j: &Jogo, porta: u16) -> R<()> {
        let mut m = self.canais.lock().unwrap();
        let c = m.entry(j.id.clone()).or_default();
        let p = j.pasta.join("_tradutool/liga.json");
        if c.chave.is_empty() {
            // programa fechado e aberto com o jogo rodando: vale a chave que o jogo ja tem
            let velha = fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok());
            c.chave = match velha.as_ref().and_then(|v| v["chave"].as_str()) {
                Some(k) if k.len() == 32 => k.into(),
                _ => sorteia()?,
            };
        }
        let v = json!({ "porta": porta, "id": j.id, "chave": c.chave });
        seguro(&p, v.to_string().as_bytes()).map_err(|e| format!("Não consegui gravar no jogo. ({e})"))
    }
    pub fn desliga(&self, id: &str) {
        self.canais.lock().unwrap().remove(id);
        self.sinal.notify_all();
    }

    /// A chave e a deste jogo? Visto antes de ler o que veio, para estranho nao ocupar memoria.
    pub fn confere(&self, id: &str, chave: &str) -> bool {
        self.canais.lock().unwrap().get(id).is_some_and(|c| !c.chave.is_empty() && c.chave == chave)
    }
    /// O jogo bateu na porta: recebe a resposta dele e segura ate haver um pedido. None = chave errada.
    pub fn atende(&self, id: &str, chave: &str, corpo: &str) -> Option<String> {
        let mut m = self.canais.lock().unwrap();
        let ate = Instant::now() + ESPERA;
        let c = m.get_mut(id).filter(|c| !c.chave.is_empty() && c.chave == chave)?;
        if let Ok(mut v) = serde_json::from_str::<Value>(corpo) {
            if let Some(s) = v["n"].as_u64().and_then(|n| c.respostas.remove(&n)) {
                let _ = s.send(v["r"].take());
            }
        }
        loop {
            let c = m.get_mut(id).filter(|c| c.chave == chave)?;
            c.visto = Some(Instant::now());
            if let Some((n, p)) = c.fila.pop_front() {
                return Some(json!({ "n": n, "p": p }).to_string());
            }
            let falta = ate.saturating_duration_since(Instant::now());
            if falta.is_zero() {
                return Some(String::new());
            }
            m = self.sinal.wait_timeout(m, falta).unwrap().0;
        }
    }
    pub fn aberto(&self, id: &str) -> bool {
        let m = self.canais.lock().unwrap();
        m.get(id).and_then(|c| c.visto).is_some_and(|v| v.elapsed() < SUMIU)
    }

    /// Faz um pedido ao jogo e espera. None = o jogo nao esta aberto ou nao respondeu.
    pub fn pede(&self, id: &str, pedido: Value, espera: Duration) -> Option<Value> {
        if !self.aberto(id) {
            return None;
        }
        let (tx, rx) = mpsc::channel();
        let n = self.n.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        {
            let mut m = self.canais.lock().unwrap();
            let c = m.get_mut(id)?;
            c.fila.push_back((n, pedido));
            c.respostas.insert(n, tx);
        }
        self.sinal.notify_all();
        let r = rx.recv_timeout(espera).ok();
        if r.is_none() {
            // desistiu: esse pedido nao pode ser feito mais tarde, de surpresa
            if let Some(c) = self.canais.lock().unwrap().get_mut(id) {
                c.fila.retain(|x| x.0 != n);
                c.respostas.remove(&n);
                c.visto = None;
            }
        }
        r
    }
}

// ---- copia dos saves ----

const PASTAS: [&str; 2] = ["save", "www/save"];

fn copia_pasta(de: &Path, para: &Path) -> std::io::Result<usize> {
    fs::create_dir_all(para)?;
    let mut n = 0;
    for e in fs::read_dir(de)? {
        let e = e?;
        let p = para.join(e.file_name());
        if e.file_type()?.is_dir() {
            n += copia_pasta(&e.path(), &p)?;
        } else {
            fs::copy(e.path(), p)?;
            n += 1;
        }
    }
    Ok(n)
}
fn mesma(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}
fn agora() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// O que ja foi copiado: {quando, arquivos}, ou nada.
pub fn copia_feita(dados: &Path, id: &str) -> Value {
    fs::read(dados.join(id).join("saves.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null)
}
/// Ha saves da pessoa guardados aqui, que sairam do jogo quando ele voltou a uma copia?
pub fn tem_trocados(dados: &Path, id: &str) -> bool {
    dados.join(id).join("saves-trocados").exists()
}
/// Aviso que a tela transforma em pergunta: "mudar assim mesmo?".
pub const FORA: &str = "FORA";
/// Guarda os saves como estavam antes da primeira alteracao. Uma vez por jogo; sem saves ainda, tenta na proxima.
/// `onde` e a pasta que o proprio jogo diz usar: se for fora dele, so segue com o ok da pessoa (`sem_copia`).
pub fn copia_saves(j: &Jogo, dados: &Path, onde: &str, sem_copia: bool) -> R<()> {
    static UMA: Mutex<()> = Mutex::new(()); // duas mudancas juntas nao podem mexer na mesma copia
    let _uma = UMA.lock().unwrap_or_else(|e| e.into_inner());
    if !copia_feita(dados, &j.id).is_null() {
        return Ok(());
    }
    let falha = |e: std::io::Error| format!("Não consegui copiar os seus saves, então nada foi mudado. ({e})");
    let onde = Path::new(onde);
    let fora = PASTAS.iter().any(|p| !direto(&j.pasta, p)) || onde.exists() && !PASTAS.iter().any(|p| mesma(onde, &j.pasta.join(p)));
    let casa = dados.join(&j.id);
    let guarda = casa.join("saves");
    if fora {
        if !sem_copia {
            return Err(FORA.into());
        }
        let v = json!({ "quando": agora(), "arquivos": 0, "fora": true });
        return fs::create_dir_all(&casa).and_then(|_| seguro(&casa.join("saves.json"), v.to_string().as_bytes())).map_err(falha);
    }
    if guarda.exists() {
        fs::remove_dir_all(&guarda).map_err(falha)?; // copia que parou no meio
    }
    let mut n = 0;
    for p in PASTAS {
        let de = j.pasta.join(p);
        if de.is_dir() {
            n += copia_pasta(&de, &guarda.join(p)).map_err(falha)?;
        }
    }
    if n == 0 {
        return Ok(());
    }
    let v = json!({ "quando": agora(), "arquivos": n, "fora": false });
    seguro(&casa.join("saves.json"), v.to_string().as_bytes()).map_err(falha)
}
/// Volta aos saves da copia. Os de agora vao para "saves-trocados", nada se perde.
pub fn volta_saves(j: &Jogo, dados: &Path) -> R<()> {
    let falha = |e: std::io::Error| format!("Não consegui trocar os saves. Feche o jogo e tente de novo. ({e})");
    if copia_feita(dados, &j.id)["arquivos"].as_u64().unwrap_or(0) == 0 {
        return Err("Não há cópia de saves deste jogo.".into());
    }
    if PASTAS.iter().any(|p| !direto(&j.pasta, p)) {
        return Err(DESVIO.into());
    }
    let casa = dados.join(&j.id);
    let trocados: PathBuf = casa.join("saves-trocados").join(agora().to_string());
    for p in PASTAS {
        let (vivo, copia) = (j.pasta.join(p), casa.join("saves").join(p));
        if !copia.is_dir() {
            continue;
        }
        if vivo.is_dir() {
            copia_pasta(&vivo, &trocados.join(p)).map_err(falha)?;
            for e in fs::read_dir(&vivo).map_err(falha)? {
                let c = e.map_err(falha)?.path();
                if c.is_dir() { fs::remove_dir_all(&c) } else { fs::remove_file(&c) }.map_err(falha)?;
            }
        }
        copia_pasta(&copia, &vivo).map_err(falha)?;
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Arc;

    fn jogo(nome: &str) -> (Jogo, PathBuf) {
        let b = std::env::temp_dir().join(format!("tradutool-editor-{nome}"));
        let _ = fs::remove_dir_all(&b);
        let p = b.join("jogo");
        fs::create_dir_all(p.join("_tradutool")).unwrap();
        fs::create_dir_all(b.join("dados")).unwrap();
        (Jogo { id: "abc".into(), pasta: p, ..Default::default() }, b)
    }
    fn chave(j: &Jogo) -> String {
        let v: Value = serde_json::from_slice(&fs::read(j.pasta.join("_tradutool/liga.json")).unwrap()).unwrap();
        v["chave"].as_str().unwrap().into()
    }
    /// Um jogo de mentira que responde ate ser desligado.
    fn finge(p: &Arc<Ponte>, k: &str) -> std::thread::JoinHandle<()> {
        let (p, k) = (p.clone(), k.to_string());
        std::thread::spawn(move || {
            let mut r = String::new();
            while let Some(t) = p.atende("abc", &k, &r) {
                let v: Value = serde_json::from_str(&t).unwrap_or_default();
                r = json!({ "n": v["n"], "r": { "eco": v["p"] } }).to_string();
            }
        })
    }
    fn ate(f: impl Fn() -> bool) {
        let t = Instant::now();
        while !f() {
            assert!(t.elapsed() < Duration::from_secs(3), "demorou demais");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn saves_atras_de_um_atalho_nao_sao_trocados() {
        let (j, b) = jogo("saves-atalho");
        let (fora, save) = (b.join("fora"), j.pasta.join("save"));
        fs::create_dir_all(&fora).unwrap();
        fs::write(fora.join("meu.txt"), "meu").unwrap();
        let liga = || {
            let mut c = std::process::Command::new("cmd");
            assert!(c.args(["/c", "mklink", "/J"]).arg(&save).arg(&fora).stdout(std::process::Stdio::null()).status().unwrap().success());
        };
        liga();
        let (d, onde) = (b.join("dados"), save.to_string_lossy().into_owned());
        assert_eq!(copia_saves(&j, &d, &onde, false).unwrap_err(), FORA);
        fs::remove_dir(&save).unwrap();
        fs::create_dir_all(&save).unwrap();
        fs::write(save.join("file1.rmmzsave"), "a").unwrap();
        copia_saves(&j, &d, &onde, false).unwrap();
        fs::remove_dir_all(&save).unwrap();
        liga();
        assert!(volta_saves(&j, &d).is_err());
        assert_eq!(fs::read_dir(&fora).unwrap().count(), 1);
    }
    #[test]
    fn pedido_vai_e_volta() {
        let (j, _) = jogo("vaivem");
        let p = Arc::new(Ponte::default());
        p.liga(&j, 51733).unwrap();
        assert!(!p.aberto("abc"));
        assert!(p.pede("abc", json!(1), ESPERA).is_none());
        let t = finge(&p, &chave(&j));
        ate(|| p.aberto("abc"));
        for i in 0..5 {
            assert_eq!(p.pede("abc", json!(i), ESPERA).unwrap()["eco"], i);
        }
        p.desliga("abc");
        t.join().unwrap();
        assert!(!p.aberto("abc"));
    }
    #[test]
    fn sem_a_chave_ninguem_e_atendido() {
        let (j, _) = jogo("chave");
        let p = Ponte::default();
        assert!(p.atende("abc", "", "").is_none(), "jogo nunca ligado");
        p.liga(&j, 1).unwrap();
        for k in ["", "errada", &chave(&j)[1..]] {
            assert!(p.atende("abc", k, "").is_none(), "{k}");
        }
        assert!(!p.confere(&j.id, "") && !p.confere("outro", &chave(&j)) && p.confere(&j.id, &chave(&j)));
        assert!(p.atende("outro", &chave(&j), "").is_none(), "a chave so vale para o jogo dela");
        assert!(!p.aberto("abc"));
        let (k, _) = jogo("chave2");
        Ponte::default().liga(&k, 1).unwrap();
        assert_ne!(chave(&j), chave(&k));
    }
    #[test]
    fn programa_reaberto_usa_a_chave_que_o_jogo_ja_tem() {
        let (j, _) = jogo("reaberto");
        Ponte::default().liga(&j, 51733).unwrap();
        let k = chave(&j);
        Ponte::default().liga(&j, 51734).unwrap();
        assert_eq!(k, chave(&j));
        assert!(fs::read_to_string(j.pasta.join("_tradutool/liga.json")).unwrap().contains("51734"));
    }
    #[test]
    fn pedido_sem_resposta_nao_e_feito_depois() {
        let (j, _) = jogo("mudo");
        let p = Ponte::default();
        p.liga(&j, 1).unwrap();
        p.canais.lock().unwrap().get_mut("abc").unwrap().visto = Some(Instant::now());
        assert!(p.pede("abc", json!("tarde"), Duration::from_millis(30)).is_none());
        assert!(!p.aberto("abc"));
        assert!(p.canais.lock().unwrap()["abc"].fila.is_empty());
    }
    #[test]
    fn copia_uma_vez_e_volta_sem_perder_os_de_agora() {
        let (j, b) = jogo("saves");
        let (d, s) = (b.join("dados"), j.pasta.join("www/save"));
        fs::create_dir_all(&s).unwrap();
        copia_saves(&j, &d, s.to_str().unwrap(), false).unwrap(); // sem saves ainda: nao vale como copia
        assert!(copia_feita(&d, "abc").is_null());
        fs::write(s.join("file1.rpgsave"), "antes").unwrap();
        std::thread::scope(|t| {
            for _ in 0..4 {
                t.spawn(|| copia_saves(&j, &d, s.to_str().unwrap(), false).unwrap());
            }
        });
        fs::write(s.join("file1.rpgsave"), "mudado").unwrap();
        fs::write(s.join("file2.rpgsave"), "novo").unwrap();
        copia_saves(&j, &d, "", false).unwrap(); // a segunda alteracao nao copia por cima
        let f = copia_feita(&d, "abc");
        assert_eq!((f["arquivos"].as_u64(), f["fora"].as_bool()), (Some(1), Some(false)));
        assert!(!tem_trocados(&d, "abc"));
        volta_saves(&j, &d).unwrap();
        assert!(tem_trocados(&d, "abc"));
        assert_eq!(fs::read_to_string(s.join("file1.rpgsave")).unwrap(), "antes");
        assert!(!s.join("file2.rpgsave").exists());
        let t = fs::read_dir(d.join("abc/saves-trocados")).unwrap().next().unwrap().unwrap().path().join("www/save");
        assert_eq!(fs::read_to_string(t.join("file1.rpgsave")).unwrap(), "mudado");
        assert_eq!(fs::read_to_string(t.join("file2.rpgsave")).unwrap(), "novo");
    }
    #[test]
    fn pasta_de_fora_so_segue_com_permissao() {
        let (j, b) = jogo("vazio");
        let d = b.join("dados");
        fs::create_dir_all(b.join("outro/save")).unwrap();
        let onde = b.join("outro/save");
        let onde = onde.to_str().unwrap();
        assert_eq!(copia_saves(&j, &d, onde, false), Err(FORA.into()));
        assert!(copia_feita(&d, "abc").is_null());
        copia_saves(&j, &d, onde, true).unwrap();
        assert_eq!(copia_feita(&d, "abc")["fora"], true);
        assert!(volta_saves(&j, &d).is_err());
        assert!(!j.pasta.join("save").exists());
    }
}
