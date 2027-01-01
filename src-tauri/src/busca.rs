//! Busca de valores (Unity, Godot e RPG Maker XP, VX e VX Ace): acha na memoria do jogo escolhido o numero que a pessoa ve na tela e troca.
//! So abre o processo cujo programa e o do jogo. Sem driver e sem pedir administrador.
use crate::jogo::Jogo;
use std::{
    path::Path,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

type R<T> = Result<T, String>;
type H = isize;
/// Mais que isto nao ajuda ninguem e pesa na memoria (8 bytes por lugar).
const TETO: usize = 12_000_000;
/// So deixa mudar quando restam poucos lugares: mudar muitos quebraria o jogo.
pub const POUCOS: usize = 20;
const BLOCO: usize = 1 << 20;

#[repr(C)]
#[derive(Default)]
struct Regiao {
    base: usize,
    dona: usize,
    prot_ini: u32,
    parte: u32,
    tam: usize,
    estado: u32,
    prot: u32,
    tipo: u32,
    fim: u32,
}
#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(a: u32, h: i32, p: u32) -> H;
    fn CloseHandle(h: H) -> i32;
    fn QueryFullProcessImageNameW(h: H, f: u32, s: *mut u16, n: *mut u32) -> i32;
    fn K32EnumProcesses(p: *mut u32, n: u32, u: *mut u32) -> i32;
    fn VirtualQueryEx(h: H, e: usize, r: *mut Regiao, n: usize) -> usize;
    fn ReadProcessMemory(h: H, e: usize, b: *mut u8, n: usize, l: *mut usize) -> i32;
    fn WriteProcessMemory(h: H, e: usize, b: *const u8, n: usize, l: *mut usize) -> i32;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
}

struct Processo(H);
impl Drop for Processo {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}
impl Processo {
    fn vivo(&self) -> bool {
        unsafe { WaitForSingleObject(self.0, 0) == 0x102 }
    }
    fn le(&self, e: usize, b: &mut [u8]) -> usize {
        let mut l = 0;
        unsafe { ReadProcessMemory(self.0, e, b.as_mut_ptr(), b.len(), &mut l) };
        l
    }
    /// Le um bloco. Se o jogo soltou uma pagina no meio, aproveita as outras e deixa zero no lugar dela.
    fn le_bloco(&self, e: usize, b: &mut [u8]) {
        if self.le(e, b) == b.len() {
            return;
        }
        for (i, pagina) in b.chunks_mut(4096).enumerate() {
            if self.le(e + i * 4096, pagina) != pagina.len() {
                pagina.fill(0);
            }
        }
    }
    fn escreve(&self, e: usize, b: &[u8]) -> bool {
        let mut l = 0;
        unsafe { WriteProcessMemory(self.0, e, b.as_ptr(), b.len(), &mut l) != 0 && l == b.len() }
    }
    /// Pedacos de memoria onde o jogo guarda dados que mudam.
    fn regioes(&self) -> Vec<(usize, usize)> {
        let (mut v, mut e, mut r) = (vec![], 0, Regiao::default());
        while unsafe { VirtualQueryEx(self.0, e, &mut r, std::mem::size_of::<Regiao>()) } != 0 {
            // 0x600: memoria da placa de video, lentissima de ler e sem valores do jogo
            let gravavel = r.prot & 0xff & (0x04 | 0x08 | 0x40 | 0x80) != 0 && r.prot & 0x700 == 0;
            if r.estado == 0x1000 && gravavel && r.tipo != 0x40000 {
                // 0x40000: arquivo ou video mapeado
                v.push((r.base, r.tam));
            }
            match r.base.checked_add(r.tam) {
                Some(n) if n > e => e = n,
                _ => break,
            }
        }
        v
    }
}
fn baixo(p: &Path) -> String {
    p.to_string_lossy().to_lowercase().replace('/', "\\")
}
/// Acha o jogo aberto pelo caminho completo do programa dele. Nunca abre outro processo para ler ou escrever.
fn acha(exe: &Path) -> Option<u32> {
    let alvo = baixo(exe);
    // a pasta escolhida pode ser um atalho para outro disco: o Windows devolve o caminho verdadeiro
    let nome = exe.file_name()?.to_string_lossy().to_lowercase();
    let real = exe.canonicalize().ok();
    let (mut ids, mut usado) = (vec![0u32; 8192], 0);
    unsafe { K32EnumProcesses(ids.as_mut_ptr(), (ids.len() * 4) as u32, &mut usado) };
    for &p in ids[..usado as usize / 4].iter().filter(|p| **p != 0 && **p != std::process::id()) {
        let h = unsafe { OpenProcess(0x1000 | 0x100000, 0, p) }; // so perguntar o nome e se ainda roda
        if h == 0 {
            continue;
        }
        let h = Processo(h);
        let (mut s, mut n) = ([0u16; 1024], 1024);
        let ok = unsafe { QueryFullProcessImageNameW(h.0, 0, s.as_mut_ptr(), &mut n) } != 0;
        if !ok || !h.vivo() {
            continue;
        }
        let dele = String::from_utf16_lossy(&s[..n as usize]);
        let igual = || {
            let q = Path::new(&dele);
            q.file_name().is_some_and(|x| x.to_string_lossy().to_lowercase() == nome) && real.is_some() && q.canonicalize().ok() == real
        };
        if dele.to_lowercase() == alvo || igual() {
            return Some(p);
        }
    }
    None
}
pub fn aberto(j: &Jogo) -> bool {
    acha(&j.exe).is_some()
}

#[derive(Clone, Copy, PartialEq)]
enum Tipo {
    Inteiro,
    Real,
    Duplo,
    /// O Ruby do RPG Maker antigo guarda o inteiro n como 2n+1. Medido nos motores do XP e do VX Ace.
    Ruby,
}
/// A posicao aqui vai guardada em dois bits de cada lugar achado.
const TIPOS: [Tipo; 4] = [Tipo::Inteiro, Tipo::Real, Tipo::Duplo, Tipo::Ruby];
fn procura_em(motor: &str, t: Tipo) -> bool {
    match t {
        Tipo::Duplo => true,
        Tipo::Ruby => motor == "rgss",
        _ => motor != "rgss",
    }
}
/// Maior numero que cabe: (limite, como dizer).
fn maximo(t: Tipo) -> Option<(f64, &'static str)> {
    match t {
        Tipo::Inteiro => Some((i32::MAX as f64, "2.147.483.647")),
        Tipo::Ruby => Some(((i32::MAX / 2) as f64, "1.073.741.823")),
        _ => None,
    }
}

/// Tira o separador de milhar e deixa ponto no decimal: "1.234,50" e "1,234.50" viram "1234.50".
/// So um separador seguido de tres algarismos ("10.000") e milhar, como nos jogos. "0,125" continua decimal.
fn sem_milhar(t: &str) -> Option<String> {
    let seps: Vec<char> = t.chars().filter(|c| matches!(c, '.' | ',')).collect();
    let (Some(&primeiro), Some(&ultimo)) = (seps.first(), seps.last()) else { return Some(t.into()) };
    let grupos = |s: &str| {
        let mut g = s.trim_start_matches('-').split(primeiro);
        let ini = g.next().unwrap_or("");
        (1..=3).contains(&ini.len()) && !ini.starts_with('0') && g.all(|x| x.len() == 3)
    };
    if primeiro == ultimo {
        if seps.iter().any(|c| *c != primeiro) {
            return None;
        }
        return match (grupos(t), seps.len()) {
            (true, _) => Some(t.replace(primeiro, "")),
            (false, 1) => Some(t.replace(primeiro, ".")),
            _ => None,
        };
    }
    let (inteiro, casas) = t.rsplit_once(ultimo)?;
    (!inteiro.contains(ultimo) && grupos(inteiro)).then(|| format!("{}.{casas}", inteiro.replace(primeiro, "")))
}

/// O numero como aparece na tela: "12,5" tem uma casa. O jogo pode guardar 12,53 e mostrar arredondado ou cortado.
#[derive(Clone, Copy)]
struct Visto {
    v: f64,
    escala: f64,
}
impl Visto {
    fn de(t: &str) -> R<Self> {
        let t = sem_milhar(t.trim()).unwrap_or_default();
        let casas = t.split_once('.').map_or(0, |x| x.1.len());
        match t.parse::<f64>() {
            Ok(v) if v.is_finite() && v.abs() < 1e12 && casas < 7 => Ok(Self { v, escala: 10f64.powi(casas as i32) }),
            _ => Err("Digite um número, como aparece no jogo.".into()),
        }
    }
    fn bate(&self, b: &[u8], t: Tipo) -> bool {
        let real = |x: f64| {
            // quase tudo na memoria cai fora: so arredonda (caro) o que esta perto
            if !(x > self.v - 1.0 && x < self.v + 1.0) {
                return false;
            }
            let (x, v) = (x * self.escala, self.v * self.escala);
            (x - v).abs() < 1.0 && (x.round() == v.round() || x.trunc() == v.round())
        };
        match t {
            Tipo::Inteiro => self.escala == 1.0 && i32::from_le_bytes(b[..4].try_into().unwrap()) as f64 == self.v,
            Tipo::Ruby => self.escala == 1.0 && i32::from_le_bytes(b[..4].try_into().unwrap()) as f64 == self.v * 2.0 + 1.0,
            Tipo::Real => real(f32::from_le_bytes(b[..4].try_into().unwrap()) as f64),
            Tipo::Duplo => b.len() >= 8 && real(f64::from_le_bytes(b[..8].try_into().unwrap())),
        }
    }
    fn bytes(&self, t: Tipo) -> Vec<u8> {
        match t {
            Tipo::Inteiro => (self.v as i32).to_le_bytes().to_vec(),
            Tipo::Ruby => (self.v as i32 * 2 + 1).to_le_bytes().to_vec(),
            Tipo::Real => (self.v as f32).to_le_bytes().to_vec(),
            Tipo::Duplo => self.v.to_le_bytes().to_vec(),
        }
    }
}

/// Uma busca em andamento. Cada lugar guarda endereco e tipo no mesmo numero.
/// `longo`: o Godot guarda inteiro em 8 bytes.
pub struct Busca {
    id: String,
    p: Processo,
    lugares: Vec<u64>,
    visto: Visto,
    longo: bool,
}
impl Busca {
    /// `vale` diz se ainda interessa: sair da pagina para a procura no bloco seguinte.
    pub fn comeca(j: &Jogo, valor: &str, vale: &(dyn Fn() -> bool + Sync)) -> R<Self> {
        let visto = Visto::de(valor)?;
        if visto.v == 0.0 {
            return Err("O zero aparece em lugares demais. Comece quando o valor for outro.".into());
        }
        let pid = acha(&j.exe).ok_or("O jogo está fechado. Abra o jogo e tente de novo.")?;
        let h = unsafe { OpenProcess(0x1000 | 0x400 | 0x10 | 0x20 | 0x8 | 0x100000, 0, pid) };
        if h == 0 {
            return Err("O Windows não deixou ler este jogo. Se ele foi aberto como administrador, abra do jeito normal.".into());
        }
        let p = Processo(h);
        // blocos de 1 MB repartidos entre poucas linhas de trabalho, para nao parar o jogo num PC fraco
        let blocos: Vec<(usize, usize)> =
            p.regioes().into_iter().flat_map(|(b, t)| (0..t).step_by(BLOCO).map(move |o| (b + o, (t - o).min(BLOCO + 4)))).collect();
        let (vez, total) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let tipos: Vec<_> = TIPOS.iter().enumerate().filter(|(_, t)| procura_em(&j.motor, **t)).collect();
        let trabalha = || {
            let (mut l, mut b) = (vec![], vec![0u8; BLOCO + 4]); // 4 a mais: o numero de 8 bytes pode cruzar o bloco
            while let Some(&(base, tam)) = blocos.get(vez.fetch_add(1, Relaxed)) {
                if !vale() {
                    break;
                }
                let (n, antes) = (tam, l.len());
                p.le_bloco(base, &mut b[..tam]);
                for i in (0..n.min(BLOCO)).step_by(4).filter(|i| i + 4 <= n) {
                    for (k, t) in &tipos {
                        if visto.bate(&b[i..n.min(i + 8)], **t) {
                            l.push(((base + i) as u64) << 2 | *k as u64);
                        }
                    }
                }
                if total.fetch_add(l.len() - antes, Relaxed) > TETO {
                    break;
                }
            }
            l
        };
        let linhas = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 4);
        let mut lugares: Vec<u64> = std::thread::scope(|s| {
            let t: Vec<_> = (0..linhas).map(|_| s.spawn(trabalha)).collect();
            t.into_iter().flat_map(|t| t.join().unwrap_or_default()).collect()
        });
        if !vale() {
            return Err("A procura foi parada.".into());
        }
        if lugares.len() > TETO {
            return Err("Esse valor aparece em lugares demais. Comece quando ele for um número maior ou menos comum.".into());
        }
        lugares.sort_unstable();
        Ok(Self { id: j.id.clone(), p, lugares, visto, longo: j.motor.starts_with("godot") })
    }
    /// Fica so com os lugares que mostram o valor de agora.
    pub fn estreita(&mut self, valor: &str) -> R<()> {
        self.visto = Visto::de(valor)?;
        self.confere()
    }
    fn confere(&mut self) -> R<()> {
        if !self.p.vivo() {
            return Err("O jogo foi fechado. Abra de novo e recomece a busca.".into());
        }
        let (mut b, mut ini, mut n) = (vec![0u8; 1 << 16], 0usize, 0usize);
        let (p, visto) = (&self.p, self.visto);
        self.lugares.retain(|l| {
            let (e, t) = ((l >> 2) as usize, TIPOS[(l & 3) as usize]);
            if e < ini || e + 8 > ini + n {
                ini = e;
                // perto do fim da regiao a leitura grande falha inteira: tenta ate o fim da pagina
                n = p.le(e, &mut b);
                if n == 0 {
                    n = p.le(e, &mut b[..4096 - e % 4096]);
                }
            }
            let i = e - ini;
            i + 4 <= n && visto.bate(&b[i..n.min(i + 8)], t)
        });
        self.lugares.shrink_to_fit();
        Ok(())
    }
    /// Escreve o valor novo onde ainda esta o ultimo valor buscado. Devolve em quantos lugares mudou.
    pub fn muda(&mut self, novo: &str) -> R<usize> {
        let novo = Visto::de(novo)?;
        self.confere()?;
        if self.lugares.is_empty() {
            return Err("O valor já não está mais lá. Recomece a busca.".into());
        }
        if self.lugares.len() > POUCOS {
            return Err("Ainda há lugares demais. Mude o valor no jogo e busque de novo.".into());
        }
        let tipo = |l: &u64| TIPOS[(l & 3) as usize];
        let menor = self.lugares.iter().filter_map(|l| maximo(tipo(l))).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((limite, escrito)) = menor {
            if novo.v.fract() != 0.0 {
                return Err("Este valor não aceita vírgula. Digite um número inteiro.".into());
            }
            if novo.v.abs() > limite {
                return Err(format!("Esse número é grande demais para o jogo. O máximo é {escrito}."));
            }
        }
        let mut n = 0;
        for l in &self.lugares {
            let e = (l >> 2) as usize;
            let mut b = novo.bytes(tipo(l));
            // trocar de sinal muda tambem a metade de cima do inteiro de 8 bytes, se ela for mesmo dele
            if self.longo && tipo(l) == Tipo::Inteiro && (novo.v < 0.0) != (self.visto.v < 0.0) {
                let (mut alto, sinal) = ([0u8; 4], |neg: bool| if neg { [0xffu8; 4] } else { [0; 4] });
                if self.p.le(e + 4, &mut alto) == 4 && alto == sinal(self.visto.v < 0.0) {
                    b.extend(sinal(novo.v < 0.0));
                }
            }
            n += self.p.escreve(e, &b) as usize;
        }
        self.visto = novo;
        if n == 0 {
            Err("O jogo não deixou mudar esse valor.".into())
        } else {
            Ok(n)
        }
    }
    pub fn quantos(&self) -> usize {
        self.lugares.len()
    }
    pub fn e_de(&self, id: &str) -> bool {
        self.id == id && self.p.vivo()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Child, Command, Stdio};

    /// Nao e um teste: vira o "jogo" quando outro teste chama este mesmo programa.
    #[test]
    fn alvo() {
        if std::env::var("TRADUTOOL_ALVO").is_err() {
            return;
        }
        let mut v = Box::new((73_511i32, 73_511.4f32, 73_511.0f64, 73_511i64, 73_511i32 * 2 + 1));
        println!("PRONTO");
        for l in std::io::stdin().lock().lines().map_while(Result::ok) {
            let v = std::hint::black_box(&mut v);
            if let Ok(n) = l.parse::<i32>() {
                **v = (n, n as f32 + 0.4, n as f64, n as i64, n.wrapping_mul(2).wrapping_add(1));
            }
            println!("VALOR {} {} {} {}", v.0, v.1, v.2, v.3);
            println!("RUBY {}", v.4);
        }
    }
    struct Alvo {
        c: Child,
        l: BufReader<std::process::ChildStdout>,
        j: Jogo,
    }
    impl Drop for Alvo {
        fn drop(&mut self) {
            let _ = self.c.kill();
            let _ = self.c.wait();
        }
    }
    impl Alvo {
        fn novo(nome: &str) -> Self {
            // copia com nome proprio: cada teste acha so o seu
            let exe = std::env::temp_dir().join(format!("tradutool-alvo-{nome}.exe"));
            std::fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
            let mut c = Command::new(&exe)
                .args(["--exact", "busca::testes::alvo", "--nocapture"])
                .env("TRADUTOOL_ALVO", "1")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let l = BufReader::new(c.stdout.take().unwrap());
            let mut a = Self { c, l, j: Jogo { id: nome.into(), exe, ..Default::default() } };
            a.espera("PRONTO");
            a
        }
        fn espera(&mut self, o_que: &str) -> String {
            loop {
                let mut s = String::new();
                assert!(self.l.read_line(&mut s).unwrap() > 0, "o alvo fechou");
                if let Some(i) = s.find(o_que) {
                    return s[i + o_que.len()..].trim().into();
                }
            }
        }
        fn diz(&mut self, s: &str) -> String {
            writeln!(self.c.stdin.as_mut().unwrap(), "{s}").unwrap();
            self.espera("VALOR")
        }
    }

    #[test]
    fn acha_estreita_e_muda_em_outro_processo() {
        let mut a = Alvo::novo("muda");
        let mut b = Busca::comeca(&a.j, "73511", &|| true).unwrap();
        assert!(b.quantos() >= 3, "{}", b.quantos());
        a.diz("73498");
        b.estreita("73498").unwrap();
        assert!((3..=POUCOS).contains(&b.quantos()), "{}", b.quantos());
        assert!(b.muda("999").unwrap() >= 3);
        assert_eq!(a.diz("?"), "999 999 999 999");
    }
    #[test]
    fn valor_que_mudou_depois_da_busca_nao_e_sobrescrito() {
        let mut a = Alvo::novo("velho");
        let mut b = Busca::comeca(&a.j, "73511", &|| true).unwrap();
        a.diz("61234");
        b.estreita("61234").unwrap();
        a.diz("50");
        assert!(b.muda("999").is_err());
        assert_eq!(a.diz("?"), "50 50.4 50 50");
    }
    #[test]
    fn jogo_fechado_avisa_e_nunca_procura_em_outro() {
        let mut a = Alvo::novo("fecha");
        let mut b = Busca::comeca(&a.j, "73511", &|| true).unwrap();
        assert!(b.e_de("fecha") && !b.e_de("outro"));
        a.c.kill().unwrap();
        a.c.wait().unwrap();
        assert!(!b.e_de("fecha") && !aberto(&a.j));
        assert!(b.estreita("1").is_err());
        assert!(Busca::comeca(&a.j, "73511", &|| true).is_err());
        let eu = Jogo { exe: std::env::current_exe().unwrap(), ..Default::default() };
        assert!(acha(&eu.exe) != Some(std::process::id()), "nunca o proprio programa");
    }
    #[test]
    fn numero_como_aparece_na_tela() {
        let f = |t: &str, x: f32| Visto::de(t).unwrap().bate(&x.to_le_bytes(), Tipo::Real);
        assert!(f("12,5", 12.53) && f("12.5", 12.46) && f("12", 12.9) && f("13", 12.9) && f("-3", -3.0));
        assert!(!f("12", 13.0) && !f("12", 11.4) && !f("12,5", 12.3) && !f("5", f32::NAN));
        for t in ["", "abc", "1e99", "inf", "NaN"] {
            assert!(Visto::de(t).is_err(), "{t}");
        }
        assert!(Busca::comeca(&Jogo::default(), "0", &|| true).is_err());
    }
    #[test]
    fn ponto_de_milhar_nao_vira_virgula() {
        let casos = [
            ("10.000", 10000.0),
            ("1,234", 1234.0),
            ("1.234.567", 1234567.0),
            ("1.234,50", 1234.5),
            ("1,234.5", 1234.5),
            ("-2.500", -2500.0),
            ("0,125", 0.125),
            ("12,5", 12.5),
            ("1234,567", 1234.567),
            ("12.34", 12.34),
        ];
        for (t, v) in casos {
            assert_eq!(Visto::de(t).map(|x| x.v), Ok(v), "{t}");
        }
        assert_eq!(Visto::de("10.000").unwrap().escala, 1.0);
        for t in ["1.23.456", "1.234.56", "1,2,3", "1.234,567,8", "."] {
            assert!(Visto::de(t).is_err(), "{t}");
        }
    }
    #[test]
    fn valor_que_nao_cabe_e_recusado_sem_mudar_nada() {
        let mut a = Alvo::novo("cabe");
        let mut b = Busca::comeca(&a.j, "73511", &|| true).unwrap();
        a.diz("73498");
        b.estreita("73498").unwrap();
        for t in ["99,5", "3000000000"] {
            assert!(b.muda(t).is_err(), "{t}");
        }
        assert_eq!(a.diz("?"), "73498 73498.4 73498 73498");
    }
    #[test]
    fn inteiro_do_godot_troca_de_sinal_inteiro() {
        let mut a = Alvo::novo("sinal");
        a.j.motor = "godot3".into();
        let mut b = Busca::comeca(&a.j, "73511", &|| true).unwrap();
        a.diz("73498");
        b.estreita("73498").unwrap();
        b.muda("-5").unwrap();
        assert_eq!(a.diz("?"), "-5 -5 -5 -5");
        b.muda("7").unwrap();
        assert_eq!(a.diz("?"), "7 7 7 7");
    }
    #[test]
    fn rpg_maker_antigo_guarda_o_dobro_mais_um() {
        let mut a = Alvo::novo("ruby");
        a.j.motor = "rgss".into();
        let mut b = Busca::comeca(&a.j, "73511", &|| true).unwrap();
        a.diz("-60");
        b.estreita("-60").unwrap();
        assert!((1..=POUCOS).contains(&b.quantos()), "{}", b.quantos());
        assert!(b.muda("1.073.741.824").is_err_and(|e| e.contains("1.073.741.823")));
        assert!(b.muda("2,5").is_err());
        b.muda("999").unwrap();
        // so o numero guardado do jeito do Ruby e o de 8 bytes mudam; o inteiro comum nao e deste motor
        assert_eq!(a.diz("?"), "-60 -59.6 999 -60");
        assert_eq!(a.espera("RUBY"), "1999");
    }
    #[test]
    fn acha_o_jogo_por_um_atalho_de_pasta() {
        let mut a = Alvo::novo("atalho");
        let pasta = std::env::temp_dir().join("tradutool-atalho");
        let _ = std::fs::remove_dir(&pasta); // tira so o atalho
        let feito =
            Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&pasta).arg(std::env::temp_dir()).stdout(Stdio::null()).status().unwrap();
        assert!(feito.success());
        a.j.exe = pasta.join("tradutool-alvo-atalho.exe");
        let achou = aberto(&a.j);
        std::fs::remove_dir(&pasta).unwrap();
        assert!(achou);
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn VirtualAlloc(e: usize, n: usize, t: u32, p: u32) -> *mut u8;
        fn VirtualFree(e: *mut u8, n: usize, t: u32) -> i32;
    }
    #[test]
    fn pagina_solta_no_meio_nao_esconde_as_outras() {
        let p = Processo(unsafe { OpenProcess(0x10 | 0x400, 0, std::process::id()) });
        let m = unsafe { VirtualAlloc(0, 3 * 4096, 0x3000, 0x04) };
        assert!(!m.is_null() && p.0 != 0);
        unsafe {
            m.write_bytes(7, 3 * 4096);
            VirtualFree(m.add(4096), 4096, 0x4000);
        }
        let mut b = vec![1u8; 3 * 4096];
        p.le_bloco(m as usize, &mut b);
        assert_eq!((b[0], b[4096], b[3 * 4096 - 1]), (7, 0, 7));
        unsafe { VirtualFree(m, 0, 0x8000) };
    }
    #[test]
    fn sair_da_pagina_para_a_procura() {
        let a = Alvo::novo("para");
        let blocos = AtomicUsize::new(0);
        let r = Busca::comeca(&a.j, "73511", &|| blocos.fetch_add(1, Relaxed) < 1);
        assert_eq!(r.err().as_deref(), Some("A procura foi parada."));
        assert!(blocos.load(Relaxed) < 12, "parou logo: {}", blocos.load(Relaxed));
    }
}
