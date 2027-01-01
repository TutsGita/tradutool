//! Mede a letra que o jogo usa, do mesmo jeito que o RPG Maker mede, e diz que letras a fonte nao tem.
//! Conferido dentro dos motores do XP e do VX Ace: a mesma frase deu a mesma largura, ponto por ponto.
use std::{
    cell::RefCell,
    collections::HashMap,
    fs,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
};

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(h: isize) -> isize;
    fn DeleteDC(h: isize) -> i32;
    fn CreateFontW(
        alt: i32,
        l: i32,
        e: i32,
        o: i32,
        peso: i32,
        i: u32,
        s: u32,
        r: u32,
        c: u32,
        p: u32,
        k: u32,
        q: u32,
        f: u32,
        n: *const u16,
    ) -> isize;
    fn SelectObject(h: isize, o: isize) -> isize;
    fn DeleteObject(o: isize) -> i32;
    fn GetTextExtentPoint32W(h: isize, s: *const u16, n: i32, t: *mut [i32; 2]) -> i32;
    fn GetGlyphIndicesW(h: isize, s: *const u16, n: i32, g: *mut u16, f: u32) -> u32;
    fn AddFontResourceExW(n: *const u16, f: u32, r: isize) -> i32;
    fn RemoveFontResourceExW(n: *const u16, f: u32, r: isize) -> i32;
    fn EnumFontFamiliesExW(h: isize, l: *const Procura, f: extern "system" fn(isize, isize, u32, isize) -> i32, p: isize, x: u32) -> i32;
}
#[link(name = "advapi32")]
extern "system" {
    fn RegGetValueW(h: isize, s: *const u16, v: *const u16, f: u32, t: usize, d: *mut u16, n: *mut u32) -> i32;
}
/// LOGFONTW, com so o que a procura usa.
#[repr(C)]
struct Procura {
    medidas: [i32; 5],
    opcoes: [u8; 8],
    nome: [u16; 32],
}
fn largo(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
/// So este programa enxerga a fonte, e so enquanto mede.
const SO_MINHA: u32 = 0x10;

pub struct Letra {
    dc: isize,
    fontes: RefCell<HashMap<i32, isize>>,
    postas: Vec<Vec<u16>>,
    larg: RefCell<HashMap<(i32, char), i32>>,
    pub tamanho: i32,
    pub nome: String,
}
impl Letra {
    /// A primeira fonte da lista que existir, contando as que vem na pasta do jogo.
    pub fn nova(nomes: &[String], tamanho: i32, pastas: &[PathBuf]) -> Self {
        let mut postas = vec![];
        for e in pastas.iter().filter_map(|p| fs::read_dir(p).ok()).flatten().flatten().map(|e| e.path()) {
            let serve = e.extension().is_some_and(|x| ["ttf", "otf", "ttc"].contains(&x.to_string_lossy().to_lowercase().as_str()));
            let n: Vec<u16> = e.as_os_str().encode_wide().chain([0]).collect();
            if serve && unsafe { AddFontResourceExW(n.as_ptr(), SO_MINHA, 0) } > 0 {
                postas.push(n);
            }
        }
        let dc = unsafe { CreateCompatibleDC(0) };
        let nome = nomes.iter().find(|n| existe(dc, n)).cloned().unwrap_or("Arial".into());
        let l = Self { dc, fontes: Default::default(), postas, larg: Default::default(), tamanho, nome };
        l.usa(tamanho);
        l
    }
    fn usa(&self, tam: i32) {
        let mut f = self.fontes.borrow_mut();
        let nova = || unsafe { CreateFontW(tam, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 0, 0, largo(&self.nome).as_ptr()) };
        unsafe { SelectObject(self.dc, *f.entry(tam).or_insert_with(nova)) };
    }
    fn letra(&self, tam: i32, c: char) -> i32 {
        *self.larg.borrow_mut().entry((tam, c)).or_insert_with(|| {
            self.usa(tam);
            let (mut b, mut t) = ([0; 2], [0; 2]);
            let n = c.encode_utf16(&mut b).len() as i32;
            unsafe { GetTextExtentPoint32W(self.dc, b.as_ptr(), n, &mut t) };
            t[0]
        })
    }
    /// O jogo desenha a fala letra por letra e arredonda cada uma: da ate 1% a mais do que esta soma.
    pub fn largura(&self, tam: i32, s: &str) -> i32 {
        s.chars().map(|c| self.letra(tam, c)).sum()
    }
    pub fn tem(&self, c: char) -> bool {
        let (mut b, mut g) = ([0; 2], [0; 2]);
        let n = c.encode_utf16(&mut b).len();
        let r = unsafe { GetGlyphIndicesW(self.dc, b.as_ptr(), n as i32, g.as_mut_ptr(), 1) };
        r != u32::MAX && g[0] != 0xffff
    }
}
impl Drop for Letra {
    fn drop(&mut self) {
        unsafe {
            DeleteDC(self.dc);
            self.fontes.borrow().values().for_each(|f| {
                DeleteObject(*f);
            });
            self.postas.iter().for_each(|n| {
                RemoveFontResourceExW(n.as_ptr(), SO_MINHA, 0);
            });
        }
    }
}
fn existe(dc: isize, n: &str) -> bool {
    extern "system" fn achou(_: isize, _: isize, _: u32, p: isize) -> i32 {
        unsafe { *(p as *mut bool) = true };
        0
    }
    let mut l = Procura { medidas: [0; 5], opcoes: [0, 0, 0, 1, 0, 0, 0, 0], nome: [0; 32] };
    for (a, b) in l.nome.iter_mut().zip(n.encode_utf16().take(31)) {
        *a = b;
    }
    let mut r = false;
    if !n.is_empty() {
        unsafe { EnumFontFamiliesExW(dc, &l, achou, &mut r as *mut bool as isize, 0) };
    }
    r
}
/// Pasta do pacote RTP que o jogo pede no Game.ini. Nele vem a fonte padrao do VX Ace.
pub fn rtp(versao: u8, nome: &str) -> Option<PathBuf> {
    const MAQUINA: isize = 0x80000002_u32 as i32 as isize;
    const TEXTO_32: u32 = 0x2 | 0x20000;
    let (mut b, mut n) = ([0_u16; 520], 1040_u32);
    let chave = largo(&format!("SOFTWARE\\Enterbrain\\RGSS{}\\RTP", if versao == 1 { String::new() } else { versao.to_string() }));
    let r = unsafe { RegGetValueW(MAQUINA, chave.as_ptr(), largo(nome).as_ptr(), TEXTO_32, 0, b.as_mut_ptr(), &mut n) };
    let s = String::from_utf16_lossy(&b[..(n as usize / 2).min(520)]);
    (r == 0 && !nome.is_empty()).then(|| Path::new(s.trim_end_matches('\0')).to_path_buf())
}

/// Letra que a fonte nao tem apareceria vazia: usa a mesma sem acento.
pub fn troca(s: &str, tem: impl Fn(char) -> bool) -> String {
    const PARES: &str = "áa àa âa ãa äa ée êe èe íi ìi óo òo ôo õo öo úu ùu üu çc ñn “\" ”\" ‘' ’' –- —- ªa ºo";
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii() || tem(c) {
            r.push(c);
            continue;
        }
        let igual = |c: char| PARES.split(' ').find_map(|p| p.strip_prefix(c)).filter(|x| x.len() == 1);
        let minuscula = c.to_lowercase().next().unwrap_or(c);
        match (c, igual(c), igual(minuscula)) {
            ('…', ..) => r.push_str("..."),
            ('¿' | '¡', ..) => {}
            (_, Some(x), _) => r.push_str(x),
            (_, _, Some(x)) => r.push_str(&x.to_uppercase()),
            _ => r.push(c),
        }
    }
    r
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn mede_como_o_rpg_maker() {
        // numeros tirados de dentro do RGSS104E e do RGSS301
        let frase = "The quick brown fox jumps over the lazy dog.";
        for (n, t, l) in [("Arial", 22, 378), ("Verdana", 20, 395), ("Courier New", 24, 572)] {
            assert_eq!(Letra::nova(&["Fonte Que Nao Existe".into(), n.into()], t, &[]).largura(t, frase), l, "{n}");
        }
    }
    #[test]
    fn fonte_sem_acento_recebe_letra_simples() {
        assert_eq!(troca("Não, você É… “ação”", |_| false), "Nao, voce E... \"acao\"");
        assert_eq!(troca("Não é", |c| c == 'ã'), "Não e");
        assert_eq!(troca("Não é", |_| true), "Não é");
        let l = Letra::nova(&["Arial".into()], 22, &[]);
        assert!("ãõçÁÉÍÓÚâêô“”…".chars().all(|c| l.tem(c)) && !l.tem('\u{e123}'));
    }
}
