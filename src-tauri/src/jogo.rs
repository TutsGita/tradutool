//! Reconhece de que motor e o jogo e onde fica o que importa.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Jogo {
    pub id: String,
    pub nome: String,
    pub pasta: PathBuf,
    pub exe: PathBuf,
    pub motor: String, // renpy, unity, godot3, godot4, rpgmaker, rgss (RPG Maker XP, VX e VX Ace), outro
    pub versao: String,
    pub motivo: Option<String>, // por que ainda nao da para traduzir
    pub aplicado: bool,
    pub total: usize,
    pub feitas: usize,
    pub idiomas: Vec<String>, // traducoes que o jogo ja traz
    pub de: String,           // auto, en, ja
    pub original: bool,
    pub fonte: bool,
    pub encolher: bool,
    pub urm: bool,
    pub editor: bool, // "Editar jogo" esta dentro do jogo
    pub capa: String, // vazio, icone, arte, foto ou sua
    pub tela: bool,   // traduz lendo a janela do jogo; com `motivo`, e o unico jeito
    pub favorito: bool,
    pub ultimo: u64, // quando foi aberto pela ultima vez, em milissegundos desde 1970
}

pub fn id_de(p: &Path) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in p.to_string_lossy().to_lowercase().bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}
fn itens(p: &Path) -> Vec<PathBuf> {
    let mut v: Vec<_> = fs::read_dir(p).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    v.sort();
    v
}
fn ext(p: &Path, e: &str) -> bool {
    p.extension().is_some_and(|x| x.eq_ignore_ascii_case(e))
}
fn radical(p: &Path) -> String {
    p.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}
fn inicio(p: &Path, n: u64) -> Vec<u8> {
    let mut v = vec![];
    if let Ok(f) = fs::File::open(p) {
        let _ = f.take(n).read_to_end(&mut v);
    }
    v
}

/// x86 (false) ou x64 (true), lido do cabecalho do executavel.
pub fn x64(exe: &Path) -> bool {
    let b = inicio(exe, 4096);
    let o = b.get(0x3c..0x40).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize).unwrap_or(0);
    b.get(o + 4..o + 6).map(|m| m == [0x64, 0x86]).unwrap_or(true)
}
fn versao_unity(dados: &Path) -> String {
    for a in ["globalgamemanagers", "mainData", "data.unity3d"] {
        let b = inicio(&dados.join(a), 200);
        for i in 0..b.len() {
            let f: String = b[i..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'.').map(|c| *c as char).collect();
            if f.matches('.').count() == 2 && f.len() > 5 && f.starts_with(|c: char| c.is_ascii_digit()) {
                return f;
            }
        }
    }
    String::new()
}
fn pck(p: &Path) -> Option<(u32, String)> {
    let b = inicio(p, 20);
    if b.len() < 20 || b[..4] != *b"GDPC" {
        return None;
    }
    let n = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    Some((n(8), format!("{}.{}.{}", n(8), n(12), n(16))))
}

fn olha(p: &Path) -> Option<Jogo> {
    let v = itens(p);
    let exes: Vec<_> = v.iter().filter(|x| ext(x, "exe")).cloned().collect();
    let mut j = Jogo { pasta: p.into(), de: "auto".into(), encolher: true, ..Default::default() };
    if p.join("renpy").is_dir() && p.join("game").is_dir() {
        j.motor = "renpy".into();
        j.exe = exes.iter().find(|e| e.with_extension("py").exists()).or(exes.first())?.clone();
        j.versao = fs::read_to_string(p.join("game/script_version.txt"))
            .unwrap_or_default()
            .trim_matches(|c| "() \n\r".contains(c))
            .replace(", ", ".");
    } else if let Some(e) = exes.iter().find(|e| p.join(format!("{}_Data", radical(e))).is_dir()) {
        let d = p.join(format!("{}_Data", radical(e)));
        j.motor = "unity".into();
        j.versao = versao_unity(&d);
        j.exe = e.clone();
        if p.join("GameAssembly.dll").exists() || d.join("il2cpp_data").is_dir() || !d.join("Managed").is_dir() {
            j.motivo = Some(SO_TELA.into());
        }
    } else if let Some((e, (m, ver))) = exes.iter().find_map(|e| pck(&e.with_extension("pck")).map(|x| (e, x))) {
        j.motor = format!("godot{m}");
        j.versao = ver;
        j.exe = e.clone();
        if !(3..=4).contains(&m) {
            j.motivo = Some(SO_TELA.into());
        }
    } else if p.join("www/data/System.json").exists() || p.join("data/System.json").exists() {
        j.motor = "rpgmaker".into();
        j.versao = if p.join("js/rmmz_core.js").exists() || p.join("www/js/rmmz_core.js").exists() { "MZ" } else { "MV" }.into();
        j.exe = exes.first()?.clone();
        if !p.join("www/js/plugins.js").exists() && !p.join("js/plugins.js").exists() {
            j.motivo = Some(SO_TELA.into());
        }
    } else if let Some((e, ed)) = exes.iter().find_map(|e| crate::rgss::edicao(e).map(|x| (e, x))) {
        j.motor = "rgss".into();
        j.versao = ed.nome().into();
        j.exe = e.clone();
        if crate::rgss::arquivos(e, ed, |n| p.join(n)).is_err() {
            j.motivo = Some(SO_TELA.into());
        }
    } else {
        return None;
    }
    j.nome = if ["renpy", "rpgmaker", "rgss"].contains(&j.motor.as_str()) {
        let r = radical(&j.exe);
        if r.eq_ignore_ascii_case("game") {
            p.file_name()?.to_string_lossy().into_owned()
        } else {
            r
        }
    } else {
        radical(&j.exe)
    };
    j.fonte = j.motor == "renpy";
    j.tela = j.motivo.is_some();
    j.id = id_de(p);
    Some(j)
}
const SO_TELA: &str = "Os textos deste jogo não abrem por dentro. O TraduTool lê a janela dele.";
/// Programas que vem junto com o jogo e nao sao ele.
const NAO_E_JOGO: [&str; 14] = [
    "unins",
    "setup",
    "install",
    "redist",
    "vcredist",
    "vc_redist",
    "dxwebsetup",
    "directx",
    "crash",
    "helper",
    "launcher_helper",
    "dotnet",
    "config",
    "updater",
];
const VARIOS: &str = "Essa pasta tem vários programas. Solte aqui o arquivo que abre o jogo.";
/// Motor que o programa nao conhece: fica o executavel, e a traducao e pela tela.
fn outro(p: &Path, dado: Option<&Path>) -> Result<Option<Jogo>, String> {
    let serve = |e: &PathBuf| ext(e, "exe") && !NAO_E_JOGO.iter().any(|n| radical(e).to_lowercase().contains(n));
    let exes: Vec<_> = match dado {
        Some(e) => vec![e.to_path_buf()],
        None => itens(p).into_iter().filter(serve).collect(),
    };
    if exes.len() > 4 {
        return Err(VARIOS.into());
    }
    let pasta = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    let tamanho = |e: &PathBuf| fs::metadata(e).map(|m| m.len()).unwrap_or(0);
    let Some(exe) = exes.into_iter().max_by_key(|e| (pasta.contains(&radical(e).to_lowercase()), tamanho(e))) else { return Ok(None) };
    let comum = ["game", "start", "play"].contains(&radical(&exe).to_lowercase().as_str());
    let nome = if comum { p.file_name().unwrap_or_default().to_string_lossy().into_owned() } else { radical(&exe) };
    Ok(Some(Jogo {
        id: id_de(&exe),
        nome,
        pasta: p.into(),
        exe,
        motor: "outro".into(),
        de: "auto".into(),
        encolher: true,
        motivo: Some(SO_TELA.into()),
        tela: true,
        ..Default::default()
    }))
}
/// O mesmo programa, mesmo que a pasta tenha vindo escrita de outro jeito.
pub fn mesmo(a: &Jogo, b: &Jogo) -> bool {
    let n = |p: &Path| p.to_string_lossy().to_lowercase().replace('/', "\\");
    n(&a.exe) == n(&b.exe)
}
/// Jogo que so dava pela tela numa versao anterior e agora abre por dentro. Continua sendo o mesmo da lista: id, nome e capa ficam.
pub fn atualiza(j: &mut Jogo) {
    if j.motivo.is_none() {
        return;
    }
    let Ok(n) = reconhece(&j.pasta) else { return };
    // noutra pasta ou com outro executavel, e outro jogo
    if !mesmo(j, &n) {
        return;
    }
    j.motor = n.motor;
    j.versao = n.versao;
    j.motivo = n.motivo;
    // ler a tela era o unico jeito, e nao uma escolha da pessoa
    j.tela = n.tela;
}
/// Aceita a pasta do jogo, uma pasta acima dela ou o proprio executavel.
pub fn reconhece(p: &Path) -> Result<Jogo, String> {
    if !p.exists() {
        return Err("Essa pasta não existe mais.".into());
    }
    let base = if p.is_file() { p.parent().unwrap_or(p).to_path_buf() } else { p.to_path_buf() };
    let dado = (p.is_file() && ext(p, "exe")).then_some(p);
    let mut nivel = vec![base.clone()];
    let mut niveis = vec![];
    for _ in 0..3 {
        if let Some(j) = nivel.iter().find_map(|x| olha(x)) {
            return Ok(j);
        }
        niveis.push(nivel.clone());
        nivel = nivel.iter().flat_map(|x| itens(x)).filter(|x| x.is_dir()).take(200).collect();
    }
    if let Some(e) = dado {
        return outro(&base, Some(e)).map(|j| j.unwrap());
    }
    let mut varios = None;
    for x in niveis.iter().flatten() {
        match outro(x, None) {
            Ok(Some(j)) => return Ok(j),
            Ok(None) => {}
            Err(e) => varios = varios.or(Some(e)),
        }
    }
    if let Some(e) = varios {
        return Err(e);
    }
    Err("Não reconheci esse jogo. Solte a pasta onde fica o arquivo que abre o jogo.".into())
}

/// Os jogos dentro de uma pasta que guarda varios. Conta a parte as pastas com programa que nao deu para reconhecer.
pub fn reconhece_varios(p: &Path) -> (Vec<Jogo>, usize) {
    let (mut jogos, mut fora) = (vec![], 0);
    for x in itens(p).iter().filter(|x| x.is_dir()) {
        match reconhece(x) {
            Ok(j) if j.motor != "outro" => jogos.push(j),
            Ok(_) => fora += 1,
            Err(e) if e == VARIOS => fora += 1,
            Err(_) => {}
        }
    }
    (jogos, fora)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn acha_os_jogos_de_uma_pasta_inteira() {
        let p = pasta(
            "muitos",
            &[
                "Farol/game/script.rpa",
                "Farol/renpy/x.py",
                "Farol/Farol.exe",
                "Bosque/www/data/System.json",
                "Bosque/www/js/rpg_core.js",
                "Bosque/Game.exe",
                "Programa/programa.exe",
                "Pacote/a.exe",
                "Pacote/b.exe",
                "Pacote/c.exe",
                "Pacote/d.exe",
                "Pacote/e.exe",
                "fotos/a.png",
            ],
        );
        let (jogos, fora) = reconhece_varios(&p);
        let motores: Vec<_> = jogos.iter().map(|j| j.motor.as_str()).collect();
        assert_eq!((motores, fora), (vec!["rpgmaker", "renpy"], 2));
    }
    fn pasta(n: &str, arquivos: &[&str]) -> PathBuf {
        let p = std::env::temp_dir().join("tradutool-jogo").join(n);
        let _ = fs::remove_dir_all(&p);
        for a in arquivos {
            fs::create_dir_all(p.join(a).parent().unwrap()).unwrap();
            fs::write(p.join(a), vec![0; a.len()]).unwrap();
        }
        p
    }
    #[test]
    fn motor_desconhecido_entra_para_traduzir_pela_tela() {
        let p = pasta("Meu Jogo", &["MeuJogo.exe", "unins000.exe", "UnityCrashHandler64.exe", "data.win"]);
        let j = reconhece(&p).unwrap();
        assert_eq!((j.motor.as_str(), j.tela, j.motivo.is_some(), j.nome.as_str()), ("outro", true, true, "MeuJogo"));
        assert!(j.exe.ends_with("MeuJogo.exe"));
    }
    fn antigo(n: &str) -> PathBuf {
        let p = pasta(n, &["Game.exe", "Config.exe", "Data/leia.txt"]);
        fs::write(p.join("Game.ini"), "[Game]\r\nLibrary=RGSS104E.dll\r\n").unwrap();
        for a in crate::rgss::testes::jogo(crate::rgss::Edicao::Xp, vec![]) {
            fs::write(p.join(a.nome), a.bytes).unwrap();
        }
        p
    }
    #[test]
    fn rpg_maker_antigo_e_reconhecido() {
        let p = antigo("Meu RPG");
        let j = reconhece(&p).unwrap();
        assert_eq!((j.motor.as_str(), j.versao.as_str(), j.nome.as_str(), j.tela), ("rgss", "XP", "Meu RPG", false));
        assert!(j.motivo.is_none() && j.exe.ends_with("Game.exe"));
        fs::write(p.join("Data/System.rxdata"), "trancado").unwrap();
        let j = reconhece(&p).unwrap();
        assert!(j.motivo.is_some() && j.tela, "trancado continua pela tela");
    }
    #[test]
    fn jogo_que_era_pela_tela_passa_a_abrir_por_dentro() {
        let p = antigo("Era Pela Tela");
        let mut j = outro(&p, Some(&p.join("Game.exe"))).unwrap().unwrap();
        j.nome = "Nome escolhido".into();
        j.capa = "foto".into();
        let id = j.id.clone();
        atualiza(&mut j);
        assert_eq!((j.motor.as_str(), j.tela, j.motivo.is_none()), ("rgss", false, true));
        assert_eq!((j.id, j.nome.as_str(), j.capa.as_str()), (id, "Nome escolhido", "foto"));
        // outro programa da mesma pasta nao vira o jogo
        let mut c = outro(&p, Some(&p.join("Config.exe"))).unwrap().unwrap();
        atualiza(&mut c);
        assert_eq!((c.motor.as_str(), c.tela), ("outro", true));
    }
    #[test]
    fn unity_compilada_tambem() {
        let j = reconhece(&pasta("il2cpp", &["Jogo.exe", "GameAssembly.dll", "Jogo_Data/globalgamemanagers"])).unwrap();
        assert_eq!((j.motor.as_str(), j.tela), ("unity", true));
    }
    #[test]
    fn executavel_solto_vale_mesmo_com_outros_na_pasta() {
        let p = pasta("varios", &["a.exe", "b.exe", "c.exe", "d.exe", "e.exe"]);
        assert!(reconhece(&p).is_err_and(|e| e.contains("vários")));
        let (c, d) = (reconhece(&p.join("c.exe")).unwrap(), reconhece(&p.join("d.exe")).unwrap());
        assert!(c.exe.ends_with("c.exe") && d.exe.ends_with("d.exe") && c.id != d.id);
    }
    #[test]
    fn pasta_de_ferramentas_nao_esconde_o_jogo_ao_lado() {
        let p = pasta("misto", &["a/1.exe", "a/2.exe", "a/3.exe", "a/4.exe", "a/5.exe", "b/Jogo.exe"]);
        assert!(reconhece(&p).unwrap().exe.ends_with("Jogo.exe"));
    }
    #[test]
    fn jogo_conhecido_numa_pasta_de_dentro_vem_antes() {
        let p = pasta("dentro", &["abre.exe", "x/Jogo.exe", "x/Jogo_Data/Managed/a.dll"]);
        assert_eq!(reconhece(&p).unwrap().motor, "unity");
    }
    #[test]
    fn pasta_sem_programa_nao_e_jogo() {
        assert!(reconhece(&pasta("vazia", &["leia.txt"])).is_err());
    }
}
