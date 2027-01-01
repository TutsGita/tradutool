//! A camada transparente que fica logo acima da janela do jogo, com o portugues no lugar do texto.
//! E uma janela comum do Windows que nao recebe clique nem foco. Nao encosta no jogo.
use crate::tela::Alvo;
use serde::Deserialize;
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering::SeqCst},
        Arc, Mutex,
    },
    time::Duration,
};

type H = isize;
const FUNDO: [u8; 3] = [22, 18, 20]; // #141216, na ordem azul, verde, vermelho
const LETRA: u32 = 0xf3f1f4;
const CANTO: f32 = 7.0;
/// Passa o clique, e transparente, nao aparece na barra de tarefas e nunca toma o foco.
const ESTILO: u32 = 0x20 | 0x80000 | 0x80 | 0x8000000;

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
#[repr(C)]
struct Mistura {
    op: u8,
    fl: u8,
    forca: u8,
    formato: u8,
}
#[repr(C)]
struct Classe {
    tam: u32,
    estilo: u32,
    f: unsafe extern "system" fn(H, u32, usize, isize) -> isize,
    a: i32,
    b: i32,
    inst: H,
    icone: H,
    seta: H,
    fundo: H,
    menu: *const u16,
    nome: *const u16,
    mini: H,
}
#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(c: *const Classe) -> u16;
    fn CreateWindowExW(e: u32, c: *const u16, n: *const u16, s: u32, x: i32, y: i32, l: i32, a: i32, p: H, m: H, i: H, d: isize) -> H;
    fn DestroyWindow(h: H) -> i32;
    fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    fn PeekMessageW(m: *mut [u64; 6], h: H, a: u32, b: u32, r: u32) -> i32;
    fn DispatchMessageW(m: *const [u64; 6]) -> isize;
    fn ShowWindow(h: H, c: i32) -> i32;
    fn IsIconic(h: H) -> i32;
    fn IsWindowVisible(h: H) -> i32;
    fn GetWindow(h: H, c: u32) -> H;
    fn GetWindowLongW(h: H, i: i32) -> i32;
    fn SetWindowPos(h: H, d: H, x: i32, y: i32, l: i32, a: i32, f: u32) -> i32;
    fn ClientToScreen(h: H, p: *mut [i32; 2]) -> i32;
    fn UpdateLayeredWindow(
        h: H,
        t: H,
        p: *const [i32; 2],
        s: *const [i32; 2],
        dc: H,
        o: *const [i32; 2],
        c: u32,
        m: *const Mistura,
        f: u32,
    ) -> i32;
    fn DrawTextW(dc: H, t: *const u16, n: i32, r: *mut [i32; 4], f: u32) -> i32;
    fn GetDC(h: H) -> H;
    fn GetAsyncKeyState(t: i32) -> i16;
    fn GetForegroundWindow() -> H;
    fn ReleaseDC(h: H, dc: H) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(dc: H) -> H;
    fn DeleteDC(dc: H) -> i32;
    fn CreateDIBSection(dc: H, c: *const Cab, u: u32, v: *mut *mut u8, s: H, o: u32) -> H;
    fn SelectObject(dc: H, o: H) -> H;
    fn DeleteObject(o: H) -> i32;
    fn SetBkMode(dc: H, m: i32) -> i32;
    fn SetTextColor(dc: H, c: u32) -> u32;
    fn GdiFlush() -> i32;
    fn CreateFontW(
        a: i32,
        l: i32,
        e: i32,
        o: i32,
        p: i32,
        i: u32,
        s: u32,
        r: u32,
        c: u32,
        op: u32,
        cp: u32,
        q: u32,
        f: u32,
        n: *const u16,
    ) -> H;
}

/// Um texto pronto e o lugar do original: x, y, largura e altura, a altura de uma linha e ate onde pode crescer para a direita.
#[derive(Deserialize, Clone, PartialEq, Debug)]
pub struct Bloco {
    pub t: String,
    pub r: [i32; 4],
    pub alt: i32,
    pub fim: i32,
    pub centro: bool,
}

#[derive(Default)]
struct Dados {
    blocos: Mutex<Vec<Bloco>>,
    versao: AtomicU64,
    fecha: AtomicBool,
}
pub struct Camada {
    dados: Arc<Dados>,
    alvo: Arc<Mutex<Option<Alvo>>>,
}
impl Drop for Camada {
    fn drop(&mut self) {
        self.dados.fecha.store(true, SeqCst);
    }
}
impl Camada {
    pub fn abre() -> Self {
        let c = Self { dados: Default::default(), alvo: Default::default() };
        let (d, a) = (c.dados.clone(), c.alvo.clone());
        std::thread::spawn(move || cuida(&d, &a));
        c
    }
    pub fn alvo(&self) -> Arc<Mutex<Option<Alvo>>> {
        self.alvo.clone()
    }
    pub fn mostra(&self, b: Vec<Bloco>) {
        *self.dados.blocos.lock().unwrap() = b;
        self.dados.versao.fetch_add(1, SeqCst);
    }
}
fn largo(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// F8 esconde ou mostra o portugues, so com o jogo na frente. A tecla continua chegando ao jogo.
const ATALHO: i32 = 0x77;
/// Diz se a tecla acabou de ser apertada e se continua presa. O bit mais baixo conta o toque rapido entre duas olhadas.
fn aperto(presa: bool, estado: i16) -> (bool, bool) {
    (!presa && estado & (i16::MIN | 1) != 0, estado < 0)
}

/// Mantem a camada colada no jogo: anda com ele, some quando ele some e fica logo acima dele, sem cobrir outros programas.
fn cuida(d: &Dados, alvo: &Mutex<Option<Alvo>>) {
    unsafe extern "system" fn conversa(h: H, m: u32, w: usize, l: isize) -> isize {
        if m == 0x84 {
            return -1;
        } // o clique passa direto para o jogo
        DefWindowProcW(h, m, w, l)
    }
    let (nome, vazio) = (largo("TraduToolCamada"), largo("TraduTool, tradução"));
    unsafe {
        let c = Classe {
            tam: std::mem::size_of::<Classe>() as u32,
            estilo: 0,
            f: conversa,
            a: 0,
            b: 0,
            inst: 0,
            icone: 0,
            seta: 0,
            fundo: 0,
            menu: std::ptr::null(),
            nome: nome.as_ptr(),
            mini: 0,
        };
        RegisterClassExW(&c);
        let h = CreateWindowExW(ESTILO, nome.as_ptr(), vazio.as_ptr(), 0x80000000, 0, 0, 1, 1, 0, 0, 0, 0);
        let (mut feita, mut aparece, mut onde) = ((u64::MAX, 0, 0), false, [i32::MIN; 2]);
        let (mut escondida, mut presa) = (false, false);
        while h != 0 && !d.fecha.load(SeqCst) {
            let mut m = [0u64; 6];
            while PeekMessageW(&mut m, 0, 0, 0, 1) != 0 {
                DispatchMessageW(&m);
            }
            let a = alvo.lock().unwrap().filter(|a| IsWindowVisible(a.janela) != 0 && IsIconic(a.janela) == 0);
            let versao = d.versao.load(SeqCst);
            let (apertou, segue) = aperto(presa, GetAsyncKeyState(ATALHO));
            presa = segue;
            escondida ^= apertou && a.is_some_and(|a| GetForegroundWindow() == a.janela);
            let tem = a.is_some() && !escondida && !d.blocos.lock().unwrap().is_empty();
            if let (Some(a), true) = (a, tem) {
                let mut p = [a.x, a.y];
                ClientToScreen(a.janela, &mut p);
                if feita != (versao, a.l, a.a) {
                    let b = d.blocos.lock().unwrap().clone();
                    desenha(h, &b, a.l, a.a, p);
                    (feita, onde) = ((versao, a.l, a.a), p);
                } else if onde != p {
                    SetWindowPos(h, 0, p[0], p[1], 0, 0, 0x1 | 0x4 | 0x10);
                    onde = p;
                }
                acima(h, a.janela);
            }
            if aparece != tem {
                ShowWindow(h, if tem { 4 } else { 0 });
                aparece = tem;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        if h != 0 {
            DestroyWindow(h);
        }
    }
}
unsafe fn acima(h: H, jogo: H) {
    let antes = GetWindow(jogo, 3);
    if antes == h {
        return;
    }
    let jogo_no_topo = GetWindowLongW(jogo, -20) & 8 != 0;
    SetWindowPos(h, if jogo_no_topo { -1 } else { antes }, 0, 0, 0, 0, 0x1 | 0x2 | 0x10);
}

unsafe fn letra(px: i32) -> H {
    let n = largo("Segoe UI");
    CreateFontW(-px, 0, 0, 0, 500, 0, 0, 0, 1, 0, 0, 4, 0, n.as_ptr())
}
/// Altura que o texto ocupa nessa largura, com essa letra. Devolve tambem a largura usada.
unsafe fn mede(dc: H, t: &[u16], px: i32, largura: i32) -> (i32, i32) {
    let f = letra(px);
    let velha = SelectObject(dc, f);
    let mut r = [0, 0, largura, 0];
    DrawTextW(dc, t.as_ptr(), t.len() as i32, &mut r, 0x400 | 0x10 | 0x800);
    SelectObject(dc, velha);
    DeleteObject(f);
    (r[2], r[3])
}
/// Caixa e tamanho da letra: comeca do tamanho do original e so encolhe se o portugues nao couber.
fn encaixa(b: &Bloco, l: i32, a: i32, chao: i32, mut mede: impl FnMut(i32, i32) -> (i32, i32)) -> ([i32; 4], i32) {
    let [x, y, bl, ba] = b.r;
    let maior = b.alt.clamp(13, 72);
    let (borda, folga) = ((maior / 3).max(5), (maior / 5).max(3));
    let cabe = if b.centro { 2 * (b.fim - (x + bl / 2)).min(x + bl / 2 - 8) } else { b.fim - x };
    let cabe = (cabe - borda).max(bl).max(40);
    let quer = (bl + bl / 4).max(maior * 9).min(cabe);
    let livre = if chao >= a { a } else { chao - y - folga }; // encostado na borda de baixo, a caixa sobe
    let teto = (ba + ba / 3).max(livre.min(ba + maior * 2));
    let (mut px, mut m) = (maior, (0, 0));
    // antes de diminuir a letra, usa o espaco livre ao lado
    'letra: while px == maior || px >= 11 && px * 10 >= maior * 6 {
        for largura in [quer, cabe] {
            m = mede(px, largura);
            if m.1 <= teto && m.0 <= largura {
                break 'letra;
            }
        }
        px -= 1;
    }
    let (tl, ta) = (m.0.max(bl), m.1.max(ba));
    let x0 = if b.centro { x + bl / 2 - tl / 2 } else { x };
    let y0 = (y + (ba - ta) / 2).max(y - folga);
    let caixa = [(x0 - borda).max(0), (y0 - folga).max(0), (x0 + tl + borda).min(l), (y0 + ta + folga).min((chao - 2).max(y + ba)).min(a)];
    let sobe = (y0 + ta + folga - a).max(0);
    ([caixa[0], (caixa[1] - sobe).max(0), caixa[2], caixa[3]], px)
}
/// Quanto do ponto fica dentro da caixa de cantos redondos, de 0 a 1.
fn dentro(x: i32, y: i32, q: &[i32; 4]) -> f32 {
    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
    let dx = (q[0] as f32 + CANTO - px).max(px - (q[2] as f32 - CANTO)).max(0.0);
    let dy = (q[1] as f32 + CANTO - py).max(py - (q[3] as f32 - CANTO)).max(0.0);
    (CANTO - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0)
}
unsafe fn desenha(h: H, blocos: &[Bloco], l: i32, a: i32, onde: [i32; 2]) {
    let tela = GetDC(0);
    let dc = CreateCompatibleDC(tela);
    let c = Cab { tam: 40, l, a: -a, planos: 1, bits: 32, ..Default::default() };
    let mut v: *mut u8 = std::ptr::null_mut();
    let bmp = CreateDIBSection(dc, &c, 0, &mut v, 0, 0);
    if bmp != 0 {
        let velho = SelectObject(dc, bmp);
        pinta(dc, std::slice::from_raw_parts_mut(v, l as usize * a as usize * 4), blocos, l, a);
        UpdateLayeredWindow(h, tela, &onde, &[l, a], dc, &[0, 0], 0, &Mistura { op: 0, fl: 0, forca: 255, formato: 1 }, 2);
        SelectObject(dc, velho);
        DeleteObject(bmp);
    }
    DeleteDC(dc);
    ReleaseDC(0, tela);
}
unsafe fn pinta(dc: H, p: &mut [u8], blocos: &[Bloco], l: i32, a: i32) {
    SetBkMode(dc, 1);
    SetTextColor(dc, LETRA);
    for b in blocos {
        let t: Vec<u16> = b.t.encode_utf16().collect();
        let em_baixo = blocos
            .iter()
            .filter(|o| o.r[1] > b.r[1] + b.r[3] / 2 && o.r[0] < b.r[0] + b.r[2] && b.r[0] < o.r[0] + o.r[2])
            .map(|o| o.r[1])
            .min()
            .unwrap_or(a);
        let (q, px) = encaixa(b, l, a, em_baixo, |px, quer| mede(dc, &t, px, quer));
        for y in q[1]..q[3] {
            for x in q[0]..q[2] {
                let i = ((y * l + x) * 4) as usize;
                p[i..i + 3].copy_from_slice(&FUNDO);
            }
        }
        let f = letra(px);
        let velha = SelectObject(dc, f);
        let borda = (b.alt.clamp(13, 72) / 3).max(5);
        let largura = q[2] - q[0] - 2 * borda;
        let alto = mede(dc, &t, px, largura.max(20)).1;
        let topo = q[1] + (q[3] - q[1] - alto) / 2;
        SelectObject(dc, f);
        DrawTextW(
            dc,
            t.as_ptr(),
            t.len() as i32,
            &mut [q[0] + borda, topo, q[2] - borda, q[3]],
            0x10 | 0x800 | if b.centro { 1 } else { 0 },
        );
        SelectObject(dc, velha);
        DeleteObject(f);
        GdiFlush();
        for y in q[1]..q[3] {
            for x in q[0]..q[2] {
                let (i, k) = (((y * l + x) * 4) as usize, dentro(x, y, &q));
                p[i..i + 3].iter_mut().for_each(|c| *c = (*c as f32 * k) as u8);
                p[i + 3] = (255.0 * k) as u8;
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn atalho_conta_um_aperto_de_cada_vez() {
        assert_eq!(aperto(false, 0), (false, false));
        assert_eq!(aperto(false, i16::MIN | 1), (true, true));
        assert_eq!(aperto(true, i16::MIN), (false, true));
        assert_eq!(aperto(true, 0), (false, false));
        assert_eq!(aperto(false, 1), (true, false));
    }
    fn b(r: [i32; 4], alt: i32, fim: i32, centro: bool) -> Bloco {
        Bloco { t: String::new(), r, alt, fim, centro }
    }
    /// Letra de mentira: cada ponto de tamanho ocupa 10 pontos de largura no texto todo.
    fn texto(tamanho: i32) -> impl FnMut(i32, i32) -> (i32, i32) {
        move |px, l| {
            let n = px * tamanho;
            let linhas = (n + l - 1) / l;
            (n.min(l), linhas * px * 13 / 10)
        }
    }
    #[test]
    fn texto_que_cabe_fica_do_tamanho_do_original() {
        let (q, px) = encaixa(&b([400, 880, 880, 30], 30, 1900, false), 1920, 1080, 1080, texto(25));
        assert_eq!(px, 30);
        assert!(q[0] <= 400 && q[2] >= 1280 && q[1] <= 880 && q[3] >= 910, "cobre o original: {q:?}");
    }
    #[test]
    fn texto_comprido_encolhe_e_nao_sai_da_tela() {
        let (q, px) = encaixa(&b([1700, 1040, 200, 30], 30, 1912, false), 1920, 1080, 1080, texto(40));
        assert!(px < 30 && px >= 17, "{px}");
        assert!(q[2] <= 1920 && q[3] <= 1080 && q[0] >= 0, "{q:?}");
    }
    #[test]
    fn centralizado_cresce_para_os_dois_lados() {
        let (q, _) = encaixa(&b([900, 500, 120, 30], 30, 1912, true), 1920, 1080, 1080, texto(8));
        assert_eq!((q[0] + q[2]) / 2, 960);
    }
    #[test]
    fn nao_invade_o_vizinho() {
        let (q, _) = encaixa(&b([100, 500, 100, 30], 30, 250, false), 1920, 1080, 1080, texto(30));
        assert!(q[2] <= 260, "{q:?}");
    }
    #[test]
    fn usa_o_espaco_ao_lado_antes_de_quebrar_em_cima_do_outro_texto() {
        let (q, px) = encaixa(&b([170, 30, 300, 28], 28, 632, true), 640, 480, 90, texto(12));
        assert_eq!(px, 28);
        assert!(q[3] <= 90 && q[2] - q[0] >= 336, "{q:?}");
    }
    #[test]
    fn nao_tapa_a_linha_de_baixo() {
        let (q, _) = encaixa(&b([15, 22, 190, 22], 22, 632, false), 640, 480, 50, texto(9));
        assert!(q[3] < 50 && q[3] >= 44, "{q:?}");
    }
    #[test]
    fn canto_e_redondo() {
        let q = [0, 0, 100, 50];
        assert!(dentro(0, 0, &q) < 0.1 && dentro(50, 25, &q) == 1.0 && dentro(0, 25, &q) > 0.9);
    }
}
