//! Traducao pela tela: fotografa so a janela do jogo, le o texto com o leitor do Windows e avisa a tela principal.
//! Nada entra no jogo e nenhuma imagem vai para o disco. Quem traduz e o motor.js; quem desenha por cima e a camada.rs.
use crate::{
    camada::{Bloco, Camada},
    jogo::Jogo,
};
use serde::Serialize;
use std::collections::{hash_map::DefaultHasher, HashMap, HashSet};
use std::{
    hash::{Hash, Hasher},
    path::Path,
    sync::{
        atomic::{AtomicU64, Ordering::SeqCst},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};
use windows::{
    core::HSTRING,
    Globalization::Language,
    Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Storage::Streams::DataWriter,
};

type H = isize;
type R<T> = Result<T, String>;
/// Angulo a partir do qual a leitura nao presta: o leitor confundiu as linhas do cenario com texto torto.
const TORTO: f64 = 1.5;
const FAIXAS: usize = 3;
/// Janela mais baixa que isto tem letra miuda.
const PEQUENA: usize = 640;
const MODERNA: u32 = 3; // so a area do jogo, mesmo desenhada pela placa de video

#[repr(C)]
#[derive(Default)]
struct Cab {
    tam: u32,
    l: i32,
    a: i32,
    planos: u16,
    bits: u16,
    resto: [u32; 6],
    cor: u32,
}
#[link(name = "user32")]
extern "system" {
    fn EnumWindows(f: extern "system" fn(H, isize) -> i32, p: isize) -> i32;
    fn IsWindowVisible(h: H) -> i32;
    fn IsIconic(h: H) -> i32;
    fn GetWindowThreadProcessId(h: H, p: *mut u32) -> u32;
    fn GetClientRect(h: H, r: *mut [i32; 4]) -> i32;
    fn FindWindowExW(p: H, d: H, c: *const u16, n: *const u16) -> H;
    fn MapWindowPoints(de: H, para: H, p: *mut [i32; 4], n: u32) -> i32;
    fn PrintWindow(h: H, dc: H, f: u32) -> i32;
    fn GetDC(h: H) -> H;
    fn ReleaseDC(h: H, dc: H) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(dc: H) -> H;
    fn DeleteDC(dc: H) -> i32;
    fn CreateCompatibleBitmap(dc: H, l: i32, a: i32) -> H;
    fn SelectObject(dc: H, o: H) -> H;
    fn DeleteObject(o: H) -> i32;
    fn GetDIBits(dc: H, b: H, i: u32, n: u32, v: *mut u8, c: *mut Cab, u: u32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(a: u32, h: i32, p: u32) -> H;
    fn QueryFullProcessImageNameW(h: H, f: u32, s: *mut u16, n: *mut u32) -> i32;
    fn CloseHandle(h: H) -> i32;
    fn CreateToolhelp32Snapshot(f: u32, p: u32) -> H;
    fn Process32FirstW(h: H, e: *mut Processo) -> i32;
    fn Process32NextW(h: H, e: *mut Processo) -> i32;
}
#[repr(C)]
struct Processo {
    tam: u32,
    uso: u32,
    id: u32,
    monte: usize,
    modulo: u32,
    fios: u32,
    pai: u32,
    base: i32,
    f: u32,
    nome: [u16; 260],
}
#[link(name = "shell32")]
extern "system" {
    fn SHQueryUserNotificationState(s: *mut i32) -> i32;
}

/// Onde o jogo desenha: a janela e a parte dela que e o jogo (no RPG Maker a barra de titulo e desenhada dentro).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Alvo {
    pub janela: H,
    pub x: i32,
    pub y: i32,
    pub l: i32,
    pub a: i32,
}

/// O executavel de um processo, em minusculas. Do proprio TraduTool, nada.
fn caminho(p: u32) -> Option<String> {
    let (mut s, mut n) = ([0u16; 1024], 1024);
    if p == std::process::id() {
        return None;
    }
    unsafe {
        let k = OpenProcess(0x1000, 0, p);
        if k == 0 {
            return None;
        }
        let ok = QueryFullProcessImageNameW(k, 0, s.as_mut_ptr(), &mut n);
        CloseHandle(k);
        (ok != 0).then(|| String::from_utf16_lossy(&s[..n as usize]).to_lowercase())
    }
}
/// Cada processo aberto: (numero, quem o abriu, nome do arquivo).
fn processos() -> Vec<(u32, u32, String)> {
    let mut v = vec![];
    unsafe {
        let h = CreateToolhelp32Snapshot(2, 0);
        if h == -1 {
            return v;
        }
        let mut e: Processo = std::mem::zeroed();
        e.tam = std::mem::size_of::<Processo>() as u32;
        let mut tem = Process32FirstW(h, &mut e);
        while tem != 0 {
            let fim = e.nome.iter().position(|c| *c == 0).unwrap_or(260);
            v.push((e.id, e.pai, String::from_utf16_lossy(&e.nome[..fim]).to_lowercase()));
            tem = Process32NextW(h, &mut e);
        }
        CloseHandle(h);
    }
    v
}
/// Diz quais processos sao do jogo. Muitos jogos abrem por um programa e rodam em outro, guardado na mesma pasta.
pub struct Dono {
    exes: Vec<String>,
    pastas: Vec<String>,
    solta: bool,
    familia: HashSet<u32>,
}
impl Dono {
    pub fn novo(j: &Jogo) -> Dono {
        // a pasta escolhida pode ser um atalho para outro disco: o Windows devolve o caminho verdadeiro
        let formas = |p: &Path| {
            let limpo = |p: &Path| {
                p.to_string_lossy().to_lowercase().replace('/', "\\").trim_start_matches(r"\\?\").trim_end_matches('\\').to_string()
            };
            let mut v = vec![limpo(p)];
            v.extend(p.canonicalize().ok().map(|r| limpo(&r)).filter(|r| *r != v[0]));
            v
        };
        let pastas = formas(&j.pasta).into_iter().map(|p| p + "\\").collect();
        let casa = std::env::var("USERPROFILE").unwrap_or_default();
        Dono { exes: formas(&j.exe), pastas, solta: j.motor == "outro" || geral(&j.pasta, Path::new(&casa)), familia: HashSet::new() }
    }
    /// Em pasta que pode ter outros programas, so vale o executavel do jogo e o que ele abriu.
    fn parentes(&mut self, todos: &[(u32, u32, String)], caminho: impl Fn(u32) -> Option<String>) {
        let nomes: Vec<&str> = self.exes.iter().filter_map(|e| e.rsplit('\\').next()).collect();
        let achados: Vec<u32> = todos.iter().filter(|(_, _, n)| nomes.contains(&n.as_str())).map(|x| x.0).collect();
        self.familia.extend(achados.into_iter().filter(|p| caminho(*p).is_some_and(|c| self.exes.contains(&c))));
        let pais: HashMap<u32, u32> = todos.iter().map(|x| (x.0, x.1)).collect();
        for (id, _, _) in todos {
            let mut p = *id;
            for _ in 0..8 {
                let Some(pai) = pais.get(&p) else { break };
                if self.familia.contains(pai) {
                    self.familia.insert(*id);
                    break;
                }
                p = *pai;
            }
        }
    }
    fn e_dele(&self, id: u32, caminho: &str) -> bool {
        self.exes.iter().any(|e| e == caminho)
            || self.pastas.iter().any(|p| caminho.starts_with(p)) && (!self.solta || self.familia.contains(&id))
    }
}
/// Pasta que nao e so de um jogo: a raiz do disco, a do usuario, Downloads, Area de Trabalho.
fn geral(pasta: &Path, casa: &Path) -> bool {
    let igual = |p: &Path| p.to_string_lossy().eq_ignore_ascii_case(&casa.to_string_lossy());
    igual(pasta) || pasta.parent().is_none_or(igual)
}
/// A maior janela do jogo.
pub fn acha(dono: &mut Dono) -> Option<(Alvo, bool)> {
    extern "system" fn junta(h: H, p: isize) -> i32 {
        unsafe { (*(p as *mut Vec<H>)).push(h) };
        1
    }
    if dono.solta {
        dono.parentes(&processos(), caminho);
    }
    let mut v: Vec<H> = vec![];
    unsafe { EnumWindows(junta, &mut v as *mut _ as isize) };
    let dele = |h: &H| {
        let mut p = 0;
        unsafe { GetWindowThreadProcessId(*h, &mut p) };
        caminho(p).is_some_and(|c| dono.e_dele(p, &c))
    };
    let do_jogo: Vec<H> = v.into_iter().filter(|h| unsafe { IsWindowVisible(*h) } != 0 && dele(h)).collect();
    let abertas = do_jogo.iter().filter(|h| unsafe { IsIconic(**h) } == 0).filter_map(|h| area(*h));
    match abertas.max_by_key(|a| a.l * a.a) {
        Some(a) => Some((a, false)),
        None => do_jogo.iter().find(|h| unsafe { IsIconic(**h) } != 0).map(|h| (Alvo { janela: *h, x: 0, y: 0, l: 0, a: 0 }, true)),
    }
}
fn area(h: H) -> Option<Alvo> {
    let mut r = [0; 4];
    unsafe { GetClientRect(h, &mut r) };
    if r[2] < 300 || r[3] < 200 || r[2] > 8000 || r[3] > 8000 {
        return None;
    }
    let classe: Vec<u16> = "Chrome_RenderWidgetHostHWND\0".encode_utf16().collect();
    let mut q = [0; 4];
    unsafe {
        let f = FindWindowExW(h, 0, classe.as_ptr(), std::ptr::null());
        if f != 0 && GetClientRect(f, &mut q) != 0 {
            MapWindowPoints(f, h, &mut q, 2);
            let c = [q[0].clamp(0, r[2]), q[1].clamp(0, r[3]), q[2].clamp(0, r[2]), q[3].clamp(0, r[3])];
            if c[2] - c[0] >= 200 && c[3] - c[1] >= 150 {
                return Some(Alvo { janela: h, x: c[0], y: c[1], l: c[2] - c[0], a: c[3] - c[1] });
            }
        }
    }
    Some(Alvo { janela: h, x: 0, y: 0, l: r[2], a: r[3] })
}
/// Os pontos da area do jogo (azul, verde, vermelho, alfa). O Windows entrega so esta janela, mesmo com outra na frente.
fn fotografa(t: &Alvo) -> Option<Vec<u8>> {
    let (l, a) = (t.x + t.l, t.y + t.a);
    unsafe {
        let tela = GetDC(0);
        let dc = CreateCompatibleDC(tela);
        let b = CreateCompatibleBitmap(tela, l, a);
        let velho = SelectObject(dc, b);
        let ok = PrintWindow(t.janela, dc, MODERNA);
        SelectObject(dc, velho);
        let mut c = Cab { tam: 40, l, a: -a, planos: 1, bits: 32, ..Default::default() };
        let mut v = vec![0u8; l as usize * a as usize * 4];
        let lidas = GetDIBits(dc, b, 0, a as u32, v.as_mut_ptr(), &mut c, 0);
        DeleteObject(b);
        DeleteDC(dc);
        ReleaseDC(0, tela);
        if ok == 0 || lidas != a {
            return None;
        }
        Some(if t.x == 0 && t.y == 0 { v } else { recorta(&v, l as usize, t) })
    }
}
fn recorta(v: &[u8], largura: usize, t: &Alvo) -> Vec<u8> {
    let (x, l) = (t.x as usize, t.l as usize);
    (t.y as usize..(t.y + t.a) as usize).flat_map(|y| &v[(y * largura + x) * 4..(y * largura + x + l) * 4]).copied().collect()
}
/// Janela toda de uma cor so: o jogo esta carregando, ou nao deixa o Windows ver a imagem.
fn lisa(v: &[u8]) -> bool {
    let cor = &v[..3];
    v.chunks_exact(4).step_by(37).all(|p| p[..3].iter().zip(cor).all(|(a, b)| a.abs_diff(*b) < 6))
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Linha {
    pub r: [i32; 4],
    pub t: String,
}

struct Palavra {
    q: [f32; 4],
    t: String,
}
/// O leitor cola numa linha so os botoes que estao lado a lado ("SAVE   LOAD"): separa onde o vao e grande.
fn separa(ps: Vec<Palavra>) -> Vec<Linha> {
    let alto = ps.iter().map(|p| p.q[3] - p.q[1]).fold(0.0, f32::max);
    let mut v: Vec<(Vec<String>, [f32; 4])> = vec![];
    for p in ps {
        match v.last_mut() {
            Some((t, q)) if p.q[0] - q[2] < alto * 1.3 => {
                t.push(p.t);
                *q = [q[0].min(p.q[0]), q[1].min(p.q[1]), q[2].max(p.q[2]), q[3].max(p.q[3])];
            }
            _ => v.push((vec![p.t], p.q)),
        }
    }
    v.into_iter()
        .map(|(t, q)| Linha { t: t.join(" "), r: [q[0] as i32, q[1] as i32, (q[2] - q[0]).ceil() as i32, (q[3] - q[1]).ceil() as i32] })
        .collect()
}
/// Muda o tamanho da imagem para n/d do original.
fn escala(v: &[u8], l: usize, a: usize, n: usize, d: usize) -> (usize, usize, Vec<u8>) {
    let (nl, na) = (l * n / d, a * n / d);
    let mut r = Vec::with_capacity(nl * na * 4);
    for y in 0..na {
        let (y0, ty) = (y * d / n, (y * d % n) as u32);
        let y1 = (y0 + 1).min(a - 1);
        for x in 0..nl {
            let (x0, tx) = (x * d / n, (x * d % n) as u32);
            let (x1, n) = ((x0 + 1).min(l - 1), n as u32);
            for c in 0..4 {
                let g = |x: usize, y: usize| v[(y * l + x) * 4 + c] as u32;
                r.push(
                    (((g(x0, y0) * (n - tx) + g(x1, y0) * tx) * (n - ty) + (g(x0, y1) * (n - tx) + g(x1, y1) * tx) * ty) / (n * n)) as u8,
                );
            }
        }
    }
    (nl, na, r)
}

const LATINAS: [&str; 8] = ["en", "pt", "es", "fr", "de", "it", "nl", "pl"];
/// Leitores instalados no Windows: um de letra latina, que serve para ingles e espanhol, e o de japones, se houver.
struct Leitores {
    latino: Option<OcrEngine>,
    japones: Option<OcrEngine>,
}
fn instalados() -> Vec<String> {
    OcrEngine::AvailableRecognizerLanguages()
        .map(|v| v.into_iter().filter_map(|l| l.LanguageTag().ok()).map(|t| t.to_string()).collect())
        .unwrap_or_default()
}
impl Leitores {
    fn abre() -> Self {
        let v = instalados();
        let abre = |t: &String| OcrEngine::TryCreateFromLanguage(&Language::CreateLanguage(&HSTRING::from(t.as_str())).ok()?).ok();
        Self {
            latino: LATINAS.iter().find_map(|p| v.iter().find(|t| t.starts_with(p))).and_then(abre),
            japones: v.iter().find(|t| t.starts_with("ja")).and_then(abre),
        }
    }
}
fn passa(e: &OcrEngine, v: &[u8], l: usize, a: usize) -> windows::core::Result<(f64, Vec<Vec<Palavra>>)> {
    let d = DataWriter::new()?;
    d.WriteBytes(v)?;
    let b = SoftwareBitmap::CreateCopyFromBuffer(&d.DetachBuffer()?, BitmapPixelFormat::Bgra8, l as i32, a as i32)?;
    let r = e.RecognizeAsync(&b)?.join()?;
    let torto = r.TextAngle().and_then(|a| a.Value()).unwrap_or(0.0).abs();
    let mut linhas = vec![];
    for li in r.Lines()? {
        let mut ps = vec![];
        for w in li.Words()? {
            let q = w.BoundingRect()?;
            ps.push(Palavra { q: [q.X, q.Y, q.X + q.Width, q.Y + q.Height], t: w.Text()?.to_string() });
        }
        linhas.push(ps);
    }
    Ok((torto, linhas))
}
/// Le uma faixa. Se sair torta, le de novo em outro tamanho; torta nas duas, nao devolve nada.
fn le(e: &OcrEngine, v: &[u8], l: usize, a: usize, y0: usize, pequena: bool) -> Vec<Linha> {
    let tamanhos = if pequena { [(2, 1), (3, 2)] } else { [(1, 1), (3, 4)] }; // letra miuda precisa de aumento
    for (n, d) in tamanhos {
        let maior;
        let (nl, na, w) = if n == d {
            (l, a, v)
        } else {
            maior = escala(v, l, a, n, d);
            (maior.0, maior.1, &maior.2[..])
        };
        let Ok((torto, mut ls)) = passa(e, w, nl, na) else { return vec![] };
        if torto > TORTO {
            continue;
        }
        let k = d as f32 / n as f32;
        ls.iter_mut().flatten().for_each(|p| {
            p.q.iter_mut().for_each(|x| *x *= k);
            p.q[1] += y0 as f32;
            p.q[3] += y0 as f32;
        });
        return ls.into_iter().flat_map(separa).collect();
    }
    vec![]
}
/// Faixas com sobra, para uma linha cortada em uma estar inteira na vizinha.
fn faixas(a: usize) -> Vec<(usize, usize)> {
    let (passo, sobra) = (a / FAIXAS, (a / 12).max(40));
    (0..FAIXAS).map(|i| ((i * passo).saturating_sub(sobra), if i + 1 == FAIXAS { a } else { ((i + 1) * passo + sobra).min(a) })).collect()
}
fn cobre(a: &[i32; 4], b: &[i32; 4]) -> bool {
    let alto = a[3].min(b[3]);
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && (a[1] + a[3]).min(b[1] + b[3]) - a[1].max(b[1]) > alto * 2 / 5
}
/// Junta listas; onde duas linhas caem no mesmo lugar, fica a mais comprida.
fn une(listas: impl IntoIterator<Item = Linha>) -> Vec<Linha> {
    let mut o: Vec<Linha> = vec![];
    for x in listas {
        match o.iter().position(|y| cobre(&x.r, &y.r)) {
            Some(i) if x.r[2] * x.r[3] > o[i].r[2] * o[i].r[3] => o[i] = x,
            Some(_) => {}
            None => o.push(x),
        }
    }
    o
}
fn e_ja(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}')
}
/// O leitor de japones le ingles como lixo com um kana no meio: so vale a linha que e quase toda japonesa.
fn japonesa(t: &str) -> bool {
    let (ja, todas) = (t.chars().filter(|c| e_ja(*c)).count(), t.chars().filter(|c| c.is_alphanumeric()).count());
    ja > 1 && ja * 10 >= todas * 6
}

/// No automatico, le tambem como japones no comeco e enquanto aparecer japones; depois, so de vez em quando, para pesar menos.
fn quer_japones(de: &str, leituras: u32, viu: u32) -> bool {
    de == "ja" || de == "auto" && (leituras - viu < 60 || leituras % 6 == 0)
}
/// Guarda o que cada faixa tinha: faixa igual nao e lida de novo.
#[derive(Default)]
struct Memoria {
    faixa: [Option<(u64, Vec<Linha>, Vec<Linha>)>; FAIXAS],
    leituras: u32,
    viu_ja: u32,
}
impl Memoria {
    /// `de`: auto, en, es ou ja.
    fn le(&mut self, ls: &Leitores, v: &[u8], l: usize, a: usize, de: &str) -> Vec<Linha> {
        self.leituras += 1;
        let quer_ja = quer_japones(de, self.leituras, self.viu_ja);
        for (i, (y0, y1)) in faixas(a).into_iter().enumerate() {
            let f = &v[y0 * l * 4..y1 * l * 4];
            let mut h = DefaultHasher::new();
            (f, quer_ja, l).hash(&mut h);
            let h = h.finish();
            if self.faixa[i].as_ref().is_some_and(|x| x.0 == h) {
                continue;
            }
            let com = |e: &Option<OcrEngine>| e.as_ref().map(|e| le(e, f, l, y1 - y0, y0, a < PEQUENA)).unwrap_or_default();
            let ja = if quer_ja { com(&ls.japones).into_iter().filter(|x| japonesa(&x.t)).collect() } else { vec![] };
            self.faixa[i] = Some((h, com(&ls.latino), ja));
        }
        let todas = |k: fn(&(u64, Vec<Linha>, Vec<Linha>)) -> &Vec<Linha>| une(self.faixa.iter().flatten().flat_map(k).cloned());
        let (latinas, mut juntas) = (todas(|f| &f.1), todas(|f| &f.2));
        if !juntas.is_empty() {
            self.viu_ja = self.leituras;
        }
        juntas.extend(latinas.into_iter().filter(|x| !juntas.iter().any(|j| cobre(&x.r, &j.r))).collect::<Vec<_>>());
        juntas
    }
}
/// Amostra do brilho de um pedaco da imagem, para saber se o texto continua ali mesmo quando uma leitura falha.
fn amostra(v: &[u8], l: usize, a: usize, r: &[i32; 4]) -> Vec<u8> {
    const N: (usize, usize) = (48, 10);
    let em = |ini: i32, tam: i32, i: usize, n: usize, fim: usize| (ini.max(0) as usize + tam.max(1) as usize * i / n).min(fim - 1);
    (0..N.1)
        .flat_map(|j| (0..N.0).map(move |i| (em(r[0], r[2], i, N.0, l), em(r[1], r[3], j, N.1, a))))
        .map(|(x, y)| v[(y * l + x) * 4 + 1])
        .collect()
}
/// O quanto mudou e comparado com o contraste do proprio texto: letra que escureceu no fundo preto muda pouco, mas muda tudo.
fn continua(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() || a.is_empty() {
        return false;
    }
    let meio = a.iter().map(|x| *x as usize).sum::<usize>() / a.len();
    let contraste: usize = a.iter().map(|x| (*x as usize).abs_diff(meio)).sum();
    let mudou: usize = a.iter().zip(b).map(|(x, y)| x.abs_diff(*y) as usize).sum();
    mudou < a.len() * 16 && mudou * 100 < contraste * 35
}
/// Quantas letras e preciso trocar para um texto virar o outro.
fn distancia(a: &[char], b: &[char]) -> usize {
    let mut d: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut antes = d[0];
        d[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let troca = antes + (x != y) as usize;
            antes = d[j + 1];
            d[j + 1] = troca.min(antes + 1).min(d[j] + 1);
        }
    }
    d[b.len()]
}
/// A mesma linha, mesmo com uma ou outra letra lida diferente. Texto que cresceu no fim e outro: a fala ainda esta aparecendo.
fn mesma(a: &Linha, b: &Linha) -> bool {
    if !cobre(&a.r, &b.r) {
        return false;
    }
    let so = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<Vec<_>>();
    let (x, y) = (so(&a.t), so(&b.t));
    let (curto, longo) = if x.len() < y.len() { (&x, &y) } else { (&y, &x) };
    let tolera = longo.len() / 6;
    if longo.len() > curto.len() + 1 && distancia(curto, &longo[..curto.len()]) <= curto.len() / 10 {
        return false;
    }
    distancia(curto, longo) <= tolera
}
/// So passa adiante a linha vista em duas leituras seguidas: a fala que ainda esta aparecendo e o lixo do cenario mudam toda hora.
#[derive(Default)]
struct Firme {
    antes: Vec<Linha>,
    mostra: Vec<(Linha, Vec<u8>)>,
}
impl Firme {
    /// Devolve as linhas firmes, se mudaram desde a ultima vez. `olha` da a amostra da imagem de agora num lugar.
    fn passa(&mut self, agora: Vec<Linha>, parada: bool, olha: impl Fn(&[i32; 4]) -> Vec<u8>) -> Option<Vec<Linha>> {
        let mut nova: Vec<(Linha, Vec<u8>)> = vec![];
        // o que ja esta na tela fica enquanto o texto estiver la, para nao piscar
        for (v, m) in &self.mostra {
            let m2 = olha(&v.r);
            if agora.iter().any(|x| mesma(v, x)) {
                nova.push((v.clone(), m2));
            } else if continua(m, &m2) && !agora.iter().any(|x| cobre(&x.r, &v.r) && x.t.len() > v.t.len()) {
                nova.push((v.clone(), m.clone()));
            }
        }
        for x in &agora {
            if !nova.iter().any(|(v, _)| cobre(&v.r, &x.r)) && (parada || self.antes.iter().any(|v| mesma(v, x))) {
                nova.push((x.clone(), olha(&x.r)));
            }
        }
        let mudou = nova.len() != self.mostra.len() || nova.iter().any(|(x, _)| !self.mostra.iter().any(|(v, _)| v == x));
        self.antes = agora;
        self.mostra = nova;
        mudou.then(|| self.mostra.iter().map(|x| x.0.clone()).collect())
    }
}

/// O que a leitura conta para a tela principal.
#[derive(Serialize, Clone)]
#[serde(tag = "tipo", rename_all = "lowercase")]
pub enum Aviso {
    /// esperando, lendo, minimizado, cega (o Windows nao entrega a imagem), cheia (tela cheia exclusiva) ou fim
    Estado {
        id: String,
        estado: &'static str,
    },
    Linhas {
        id: String,
        vez: u64,
        largura: i32,
        linhas: Vec<Linha>,
    },
}
#[derive(Default)]
pub struct Leitura {
    ligando: Mutex<()>,
    vez: Arc<AtomicU64>,
    camada: Mutex<Option<Camada>>,
    de: Arc<Mutex<String>>,
}
impl Leitura {
    pub fn para(&self) {
        self.vez.fetch_add(1, SeqCst);
        *self.camada.lock().unwrap() = None;
    }
    pub fn lingua(&self, de: &str) {
        *self.de.lock().unwrap() = de.into();
    }
    pub fn mostra(&self, vez: u64, blocos: Vec<Bloco>) {
        if vez == self.vez.load(SeqCst) {
            if let Some(c) = &*self.camada.lock().unwrap() {
                c.mostra(blocos);
            }
        }
    }
    pub fn liga(&self, j: &Jogo, conta: impl Fn(Aviso) + Send + 'static) -> R<()> {
        // um de cada vez: clique repetido nao deixa duas leituras vivas
        let _um = self.ligando.lock().unwrap();
        let minha = self.vez.fetch_add(1, SeqCst) + 1;
        *self.camada.lock().unwrap() = None;
        let leitores = Leitores::abre();
        if leitores.latino.is_none() && leitores.japones.is_none() {
            return Err("O Windows deste PC não tem um leitor de texto instalado. \
                 Em Configurações, Hora e idioma, Idioma e região, adicione o idioma Inglês."
                .into());
        }
        if j.de == "ja" && leitores.japones.is_none() {
            return Err(
                "O Windows deste PC ainda não lê japonês. Em Configurações, Hora e idioma, Idioma e região, adicione o idioma Japonês."
                    .into(),
            );
        }
        self.lingua(&j.de);
        let camada = Camada::abre();
        let alvo = camada.alvo();
        {
            let mut lugar = self.camada.lock().unwrap();
            if self.vez.load(SeqCst) != minha {
                return Ok(()); // mandaram parar enquanto abria
            }
            *lugar = Some(camada);
        }
        let (vez, de, id, mut dono) = (self.vez.clone(), self.de.clone(), j.id.clone(), Dono::novo(j));
        std::thread::spawn(move || {
            let estou = || vez.load(SeqCst) == minha;
            let diz = |estado| {
                if estou() {
                    conta(Aviso::Estado { id: id.clone(), estado });
                }
            };
            let (mut mem, mut firme, mut quadro, mut estado) = (Memoria::default(), Firme::default(), 0u64, "");
            let (inicio, mut visto, mut lisas, mut tamanho) = (Instant::now(), None::<Instant>, 0, (0, 0));
            while estou() {
                let volta = Instant::now();
                let achou = acha(&mut dono);
                let novo = match (&achou, visto) {
                    (None, Some(t)) if t.elapsed() > Duration::from_secs(8) => "fim",
                    (None, None) if inicio.elapsed() > Duration::from_secs(120) => "fim",
                    (None, _) => "esperando",
                    (Some((_, true)), _) => "minimizado",
                    _ if lisas > 20 => "cega",
                    _ => "lendo",
                };
                let novo = if novo == "lendo" && exclusiva() { "cheia" } else { novo };
                if novo != estado {
                    estado = novo;
                    diz(estado);
                }
                if estado == "fim" {
                    break;
                }
                let Some((t, false)) = achou else {
                    if achou.is_some() {
                        visto = Some(Instant::now());
                    }
                    *alvo.lock().unwrap() = None;
                    std::thread::sleep(Duration::from_millis(300));
                    continue;
                };
                visto = Some(Instant::now());
                *alvo.lock().unwrap() = Some(t);
                if let Some(v) = fotografa(&t) {
                    let mut h = DefaultHasher::new();
                    v.hash(&mut h);
                    let parada = h.finish() == quadro;
                    quadro = h.finish();
                    if (t.l, t.a) != tamanho {
                        tamanho = (t.l, t.a);
                        (mem, firme) = (Memoria::default(), Firme::default());
                        // o portugues do tamanho antigo sai na hora
                        if estou() {
                            conta(Aviso::Linhas { id: id.clone(), vez: minha, largura: t.l, linhas: vec![] });
                        }
                    }
                    lisas = if lisa(&v) { lisas + 1 } else { 0 };
                    let lingua = de.lock().unwrap().clone();
                    let lidas = mem.le(&leitores, &v, t.l as usize, t.a as usize, &lingua);
                    if let Some(linhas) = firme.passa(lidas, parada, |r| amostra(&v, t.l as usize, t.a as usize, r)) {
                        if estou() {
                            conta(Aviso::Linhas { id: id.clone(), vez: minha, largura: t.l, linhas });
                        }
                    }
                }
                // descansa pelo menos o dobro do que trabalhou, para sobrar PC para o jogo
                std::thread::sleep((volta.elapsed() * 2).clamp(Duration::from_millis(160), Duration::from_millis(900)));
            }
        });
        Ok(())
    }
}
/// Um jogo tomou a tela inteira do jeito antigo, em que nada aparece por cima dele.
fn exclusiva() -> bool {
    let mut s = 0;
    unsafe { SHQueryUserNotificationState(&mut s) == 0 && s == 3 }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn li(x: i32, y: i32, l: i32, t: &str) -> Linha {
        Linha { r: [x, y, l, 30], t: t.into() }
    }
    fn dono(motor: &str, pasta: &str, exe: &str) -> Dono {
        Dono::novo(&Jogo { motor: motor.into(), pasta: pasta.into(), exe: exe.into(), ..Default::default() })
    }
    #[test]
    fn outro_programa_da_mesma_pasta_nao_e_o_jogo() {
        let mut d = dono("outro", r"Z:\Baixados", r"Z:\Baixados\Jogo.exe");
        let p = |id, pai, n: &str| (id, pai, n.to_string());
        let onde = |id| match id {
            10 => Some(r"z:\baixados\jogo.exe".to_string()),
            30 => Some(r"z:\outra\jogo.exe".to_string()),
            _ => None,
        };
        d.parentes(
            &[
                p(1, 0, "explorer.exe"),
                p(10, 1, "jogo.exe"),
                p(11, 10, "jogo-win64.exe"),
                p(20, 1, "banco.exe"),
                p(30, 1, "jogo.exe"),
                p(31, 30, "filho.exe"),
            ],
            onde,
        );
        assert!(d.e_dele(10, r"z:\baixados\jogo.exe"));
        assert!(d.e_dele(11, r"z:\baixados\bin\jogo-win64.exe"), "o que o jogo abriu");
        assert!(!d.e_dele(20, r"z:\baixados\banco.exe"));
        assert!(!d.e_dele(31, r"z:\baixados\filho.exe"), "aberto por um xara de outra pasta");
        assert!(!d.e_dele(11, r"c:\windows\notepad.exe"), "fora da pasta do jogo");
        // o que abriu o jogo fechou: continua valendo
        d.parentes(&[p(1, 0, "explorer.exe"), p(12, 11, "jogo-tela.exe")], onde);
        assert!(d.e_dele(12, r"z:\baixados\bin\jogo-tela.exe"));
    }
    #[test]
    fn jogo_conhecido_vale_pela_pasta_inteira() {
        let d = dono("renpy", r"Z:\Jogos\Novela", r"Z:\Jogos\Novela\Novela.exe");
        assert!(d.e_dele(5, r"z:\jogos\novela\lib\py3-windows-x86_64\pythonw.exe"));
        assert!(!d.e_dele(5, r"z:\jogos\novela2\outro.exe"));
    }
    #[test]
    fn pasta_de_uso_geral_nao_e_do_jogo() {
        let casa = Path::new(r"C:\Users\ana");
        for p in [r"D:\", r"C:\Users\ana", r"C:\Users\ana\Downloads", r"C:\Users\ana\Desktop"] {
            assert!(geral(Path::new(p), casa), "{p}");
        }
        assert!(!geral(Path::new(r"C:\Users\ana\Downloads\Novela"), casa) && !geral(Path::new(r"D:\Novela"), casa));
    }
    #[test]
    fn lista_de_processos_tem_este_teste() {
        assert!(processos().iter().any(|x| x.0 == std::process::id() && x.1 != 0));
    }
    #[test]
    fn botoes_lado_a_lado_se_separam() {
        let p = |x: f32, l: f32, t: &str| Palavra { q: [x, 0.0, x + l, 20.0], t: t.into() };
        let v = separa(vec![p(0.0, 50.0, "SAVE"), p(58.0, 50.0, "GAME"), p(180.0, 60.0, "LOAD")]);
        assert_eq!(v.iter().map(|x| x.t.as_str()).collect::<Vec<_>>(), ["SAVE GAME", "LOAD"]);
        assert_eq!(v[0].r, [0, 0, 108, 20]);
    }
    #[test]
    fn linha_repetida_nas_faixas_entra_uma_vez() {
        let v = une([li(10, 100, 200, "Good morning"), li(10, 102, 90, "Good mo"), li(10, 200, 80, "Bye")]);
        assert_eq!(v.iter().map(|x| x.t.as_str()).collect::<Vec<_>>(), ["Good morning", "Bye"]);
    }
    #[test]
    fn faixas_cobrem_tudo_com_sobra() {
        let f = faixas(1080);
        assert_eq!((f[0].0, f[2].1), (0, 1080));
        assert!(f[0].1 > f[1].0 && f[1].1 > f[2].0);
        assert!(faixas(200).iter().all(|(a, b)| a < b && *b <= 200));
    }
    #[test]
    fn ingles_lido_como_japones_e_lixo() {
        assert!(japonesa("言 語 を 択 し て く だ さ い 。"));
        assert!(!japonesa("lnput 5 リ bm is ” )( ” 0 「 ち p ョ ( E ” in kEYbord."));
        assert!(!japonesa("ロ"));
    }
    /// Imagem de mentira: `n` muda quando o que esta na tela muda.
    /// Amostra de um texto claro (250) num fundo com este brilho.
    fn ve(fundo: u8) -> impl Fn(&[i32; 4]) -> Vec<u8> {
        move |_| (0..480).map(|i| if i % 5 == 0 { 250 } else { fundo }).collect()
    }
    #[test]
    fn texto_que_apagou_aos_poucos_some() {
        // um quinto da amostra e letra; o resto e fundo
        let texto = |letra: u8, fundo: u8| (0..480).map(|i| if i % 5 == 0 { letra } else { fundo }).collect::<Vec<u8>>();
        assert!(continua(&texto(250, 10), &texto(250, 10)));
        assert!(continua(&texto(250, 10), &texto(250, 22)), "fundo animado mexe pouco");
        assert!(!continua(&texto(40, 0), &texto(0, 0)), "ja estava escuro na ultima leitura boa");
        assert!(!continua(&texto(40, 0), &texto(12, 0)));
        assert!(!continua(&texto(0, 0), &texto(0, 0)), "lugar liso nao tem texto");
    }
    #[test]
    fn japones_e_procurado_no_comeco_e_enquanto_aparece() {
        assert!(quer_japones("auto", 1, 0) && quer_japones("auto", 59, 0) && quer_japones("auto", 1000, 950));
        assert!(!quer_japones("auto", 61, 0) && quer_japones("auto", 66, 0));
        assert!(quer_japones("ja", 500, 0) && !quer_japones("en", 1, 0));
    }
    #[test]
    fn fala_aparecendo_espera_ficar_inteira() {
        let mut f = Firme::default();
        assert!(f.passa(vec![li(0, 0, 50, "He")], false, ve(1)).is_none());
        assert!(f.passa(vec![li(0, 0, 90, "Hello th")], false, ve(1)).is_none());
        assert!(f.passa(vec![li(0, 0, 120, "Hello there my dear")], false, ve(1)).is_none());
        assert_eq!(f.passa(vec![li(0, 0, 120, "Hello there my dear")], false, ve(1)).unwrap()[0].t, "Hello there my dear");
        assert!(f.passa(vec![li(0, 1, 121, "Hello, there my dcar")], false, ve(1)).is_none(), "uma letra lida diferente");
    }
    #[test]
    fn leitura_que_falha_nao_pisca() {
        let mut f = Firme::default();
        f.passa(vec![li(0, 0, 120, "Continue")], true, ve(50)).unwrap();
        assert!(f.passa(vec![], false, ve(55)).is_none(), "o texto continua na imagem");
        assert!(f.passa(vec![li(8, 0, 112, "ontinue")], false, ve(52)).is_none());
        assert!(f.passa(vec![], false, ve(200)).unwrap().is_empty(), "o texto saiu da imagem");
    }
    #[test]
    fn fala_nova_no_mesmo_lugar_apaga_a_velha_na_hora() {
        let mut f = Firme::default();
        f.passa(vec![li(0, 0, 120, "Hello there")], true, ve(50)).unwrap();
        assert!(f.passa(vec![li(0, 0, 60, "Come")], false, ve(120)).unwrap().is_empty());
        assert_eq!(f.passa(vec![li(0, 0, 60, "Come")], false, ve(120)).unwrap()[0].t, "Come");
    }
    #[test]
    fn fala_que_cresceu_troca_a_parcial() {
        let mut f = Firme::default();
        let longa = "I never thought that you would come back to this old house";
        f.passa(vec![li(0, 0, 500, longa)], true, ve(50)).unwrap();
        let maior = format!("{longa} again");
        f.passa(vec![li(0, 0, 560, &maior)], false, ve(51));
        assert_eq!(f.passa(vec![li(0, 0, 560, &maior)], false, ve(51)).unwrap()[0].t, maior);
    }
    #[test]
    fn imagem_muda_de_tamanho_sem_entortar() {
        let v: Vec<u8> = (0..40 * 30).flat_map(|i| [(i % 40 * 6) as u8, 0, 0, 255]).collect();
        for (n, d) in [(2, 1), (3, 2), (3, 4)] {
            let (l, a, r) = escala(&v, 40, 30, n, d);
            assert_eq!((l, a, r.len()), (40 * n / d, 30 * n / d, 40 * n / d * (30 * n / d) * 4));
            assert!(r[(l / 2) * 4].abs_diff(120) < 8);
        }
    }
    #[test]
    fn recorte_tira_a_barra_do_titulo() {
        let mut v = vec![];
        for y in 0..6u8 {
            for x in 0..5u8 {
                v.extend([x, y, 0, 255]);
            }
        }
        let r = recorta(&v, 5, &Alvo { janela: 0, x: 1, y: 2, l: 4, a: 4 });
        assert_eq!((r.len(), &r[..4]), (64, &[1, 2, 0, 255][..]));
    }
    #[test]
    fn tela_de_uma_cor_so_e_lisa() {
        assert!(lisa(&[9, 9, 9, 255].repeat(4000)));
        let mut v = [9, 9, 9, 255].repeat(4000);
        v[37 * 4 * 5] = 200;
        assert!(!lisa(&v));
    }
    #[test]
    fn sem_jogo_aberto_nao_acha_janela() {
        assert!(acha(&mut dono("outro", "C:/pasta/que/nao/existe", "C:/pasta/que/nao/existe/a.exe")).is_none());
    }
}
