//! Imagem de capa: a que o jogo traz nos arquivos, o icone do executavel ou uma foto da janela dele. Nada sai deste PC.
use crate::jogo::Jogo;
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

const PNG: [u8; 16] = [0x89, b'P', b'N', b'G', 13, 10, 26, 10, 0, 0, 0, 13, b'I', b'H', b'D', b'R'];
const MENU: [&str; 4] = ["gui/main_menu.png", "gui/main_menu.jpg", "gui/main_menu.webp", "gui/main_menu.jpeg"];

/// Imagem maior que isto nao e capa.
const GRANDE: u64 = 50_000_000;
fn imagem(p: &Path) -> Option<Vec<u8>> {
    fs::metadata(p).ok().filter(|m| m.len() <= GRANDE)?;
    fs::read(p).ok()
}
/// Imagem da tela de titulo, se estiver nos arquivos.
pub fn arte(j: &Jogo) -> Option<Vec<u8>> {
    match j.motor.as_str() {
        "renpy" => {
            let g = j.pasta.join("game");
            if let Some(b) = MENU.iter().find_map(|m| imagem(&g.join(m))) {
                return Some(b);
            }
            let mut v: Vec<_> = fs::read_dir(&g)
                .ok()?
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("rpa")))
                .collect();
            v.sort();
            v.iter().find_map(|p| do_rpa(p))
        }
        "rpgmaker" => {
            let b = j.pasta.join(crate::rpg::base(&j.pasta));
            let s = fs::read_to_string(b.join("data/System.json")).ok()?;
            let s: serde_json::Value = serde_json::from_str(s.trim_start_matches('\u{feff}')).ok()?;
            let n = s["title1Name"].as_str().filter(|n| !n.is_empty() && crate::encaixe::dentro(n))?;
            ["png", "png_", "rpgmvp"].iter().find_map(|e| imagem(&b.join(format!("img/titles1/{n}.{e}")))).map(abre_png)
        }
        _ => None,
    }
}
/// Icone que o autor pos na pasta; o do executavel do RPG Maker e sempre o mesmo.
pub fn desenho(j: &Jogo) -> Option<Vec<u8>> {
    if j.motor != "rpgmaker" {
        return None;
    }
    ["icon/icon.png", "www/icon/icon.png"].iter().find_map(|p| imagem(&j.pasta.join(p)))
}
/// O RPG Maker troca so o comeco do PNG, que e sempre igual.
fn abre_png(b: Vec<u8>) -> Vec<u8> {
    if b.starts_with(b"RPGMV") && b.len() > 32 {
        [&PNG[..], &b[32..]].concat()
    } else {
        b
    }
}

/// Procura a imagem do menu num pacote do Ren'Py (RPA 2 e 3).
fn do_rpa(p: &Path) -> Option<Vec<u8>> {
    let mut f = fs::File::open(p).ok()?;
    let mut c = [0u8; 64];
    let n = f.read(&mut c).ok()?;
    let l = String::from_utf8_lossy(c[..n].split(|b| *b == b'\n').next()?).into_owned();
    let mut l = l.split_whitespace();
    let v = l.next()?;
    if v != "RPA-3.0" && v != "RPA-2.0" {
        return None;
    }
    let onde = u64::from_str_radix(l.next()?, 16).ok()?;
    let chave = if v == "RPA-3.0" { u64::from_str_radix(l.next()?, 16).ok()? } else { 0 };
    f.seek(SeekFrom::Start(onde)).ok()?;
    let mut i = vec![];
    flate2::read::ZlibDecoder::new(&mut f).take(80_000_000).read_to_end(&mut i).ok()?;
    let (o, t, pre) = MENU.iter().find_map(|m| no_indice(&i, m))?;
    let (o, t) = (o ^ chave, t ^ chave);
    if t > 60_000_000 {
        return None;
    }
    f.seek(SeekFrom::Start(o)).ok()?;
    let mut b = pre;
    f.take(t).read_to_end(&mut b).ok()?;
    Some(b)
}
/// O indice e um pickle do Python: acha o nome e le os dois numeros e o prefixo que vem depois dele.
fn no_indice(b: &[u8], nome: &str) -> Option<(u64, u64, Vec<u8>)> {
    let n = nome.as_bytes();
    let mut i = (4..b.len().checked_sub(n.len())?)
        .find(|&i| b[i..].starts_with(n) && (b[i - 4..i] == (n.len() as u32).to_le_bytes() || b[i - 1] as usize == n.len()))?
        + n.len();
    let mut v = vec![];
    let le = |i: usize, t: usize| -> Option<u64> {
        if t > 8 {
            return None;
        }
        Some(b.get(i..i.checked_add(t)?)?.iter().rev().fold(0, |a, x| a << 8 | *x as u64))
    };
    for _ in 0..40 {
        let c = *b.get(i)?;
        i += 1;
        match c {
            b'J' => {
                v.push(le(i, 4)?);
                i += 4;
            }
            b'K' => {
                v.push(le(i, 1)?);
                i += 1;
            }
            b'M' => {
                v.push(le(i, 2)?);
                i += 2;
            }
            0x8a => {
                let t = le(i, 1)? as usize;
                v.push(le(i + 1, t)?);
                i += 1 + t;
            }
            b'q' | b'h' => i += 1,
            b'r' | b'j' => i += 4,
            b'(' | b']' | b')' | 0x94 => {}
            b'U' | b'C' | 0x8c if v.len() == 2 => {
                let t = le(i, 1)? as usize;
                return Some((v[0], v[1], b.get(i + 1..i + 1 + t)?.to_vec()));
            }
            _ => break,
        }
    }
    (v.len() == 2).then(|| (v[0], v[1], vec![]))
}

type H = isize;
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
#[derive(Default)]
struct Icone {
    ic: i32,
    x: u32,
    y: u32,
    mascara: H,
    cor: H,
}
#[link(name = "user32")]
extern "system" {
    fn PrivateExtractIconsW(f: *const u16, i: i32, l: i32, a: i32, h: *mut H, id: *mut u32, n: u32, fl: u32) -> u32;
    fn GetIconInfo(h: H, i: *mut Icone) -> i32;
    fn DestroyIcon(h: H) -> i32;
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
}

/// Largura, altura e os pontos (azul, verde, vermelho, alfa), de cima para baixo.
fn pontos(dc: H, bmp: H, l: i32, a: i32) -> Option<Vec<u8>> {
    let mut c = Cab { tam: 40, l, a: -a, planos: 1, bits: 32, ..Default::default() };
    let mut v = vec![0u8; l as usize * a as usize * 4];
    if unsafe { GetDIBits(dc, bmp, 0, a as u32, v.as_mut_ptr(), &mut c, 0) } != a {
        return None;
    }
    Some([&(l as u32).to_le_bytes()[..], &(a as u32).to_le_bytes(), &v].concat())
}
pub fn icone(exe: &Path) -> Option<Vec<u8>> {
    use std::os::windows::ffi::OsStrExt;
    let f: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
    let (mut h, mut id) = (0, 0);
    unsafe {
        if PrivateExtractIconsW(f.as_ptr(), 0, 256, 256, &mut h, &mut id, 1, 0) != 1 || h == 0 {
            return None;
        }
        let mut i = Icone::default();
        let ok = GetIconInfo(h, &mut i) != 0;
        let dc = GetDC(0);
        let r = if ok && i.cor != 0 { pontos(dc, i.cor, 256, 256) } else { None };
        ReleaseDC(0, dc);
        DeleteObject(i.cor);
        DeleteObject(i.mascara);
        DestroyIcon(h);
        r.map(|mut v| {
            if v[8..].chunks(4).all(|p| p[3] == 0) {
                v[8..].chunks_mut(4).for_each(|p| p[3] = 255);
            }
            v
        })
    }
}
fn recorta(v: Vec<u8>, q: [i32; 4]) -> Vec<u8> {
    let n = |i: usize| u32::from_le_bytes(v[i..i + 4].try_into().unwrap()) as i32;
    let (l, a) = (n(0), n(4));
    let [x, y, x2, y2] = [q[0].clamp(0, l), q[1].clamp(0, a), q[2].clamp(0, l), q[3].clamp(0, a)];
    if x2 - x < 200 || y2 - y < 150 {
        return v;
    }
    let mut r = [((x2 - x) as u32).to_le_bytes(), ((y2 - y) as u32).to_le_bytes()].concat();
    for k in y..y2 {
        let i = 8 + (k as usize * l as usize) * 4;
        r.extend(&v[i + x as usize * 4..i + x2 as usize * 4]);
    }
    r
}
/// Fotografa so a janela de um programa que e o do jogo (no Ren'Py, ele pode rodar de dentro de "lib").
pub fn foto(j: &Jogo) -> Option<Vec<u8>> {
    extern "system" fn junta(h: H, p: isize) -> i32 {
        unsafe {
            (*(p as *mut Vec<H>)).push(h);
        }
        1
    }
    let mut v: Vec<H> = vec![];
    let baixo = |p: &Path| p.to_string_lossy().to_lowercase().replace('/', "\\");
    let (exe, lib) = (baixo(&j.exe), format!("{}\\", baixo(&j.pasta.join("lib"))));
    unsafe {
        EnumWindows(junta, &mut v as *mut _ as isize);
        let (h, l, a) = v
            .into_iter()
            .filter(|h| IsWindowVisible(*h) != 0 && IsIconic(*h) == 0)
            .filter_map(|h| {
                let mut r = [0; 4];
                GetClientRect(h, &mut r);
                if r[2] < 300 || r[3] < 200 || r[2] > 8000 || r[3] > 8000 {
                    return None;
                }
                let mut p = 0;
                GetWindowThreadProcessId(h, &mut p);
                let k = OpenProcess(0x1000, 0, p);
                if k == 0 || p == std::process::id() {
                    if k != 0 {
                        CloseHandle(k);
                    }
                    return None;
                }
                let mut s = [0u16; 1024];
                let mut n = 1024;
                let ok = QueryFullProcessImageNameW(k, 0, s.as_mut_ptr(), &mut n);
                CloseHandle(k);
                let s = String::from_utf16_lossy(&s[..n as usize]).to_lowercase();
                (ok != 0 && (s == exe || j.motor == "renpy" && s.starts_with(&lib))).then_some((h, r[2], r[3]))
            })
            .max_by_key(|x| x.1 * x.2)?;
        let tela = GetDC(0);
        let dc = CreateCompatibleDC(tela);
        let b = CreateCompatibleBitmap(tela, l, a);
        let velho = SelectObject(dc, b);
        let ok = PrintWindow(h, dc, 3);
        SelectObject(dc, velho);
        let r = if ok != 0 { pontos(dc, b, l, a) } else { None };
        DeleteObject(b);
        DeleteDC(dc);
        ReleaseDC(0, tela);
        // no RPG Maker a barra de titulo e desenhada dentro da janela: fica so com o quadro do jogo
        let c: Vec<u16> = "Chrome_RenderWidgetHostHWND\0".encode_utf16().collect();
        let f = FindWindowExW(h, 0, c.as_ptr(), std::ptr::null());
        let mut q = [0; 4];
        if f == 0 || GetClientRect(f, &mut q) == 0 {
            return r;
        }
        MapWindowPoints(f, h, &mut q, 2);
        r.map(|v| recorta(v, q))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    fn pasta(n: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("tradutool-capa-{n}"));
        let _ = fs::remove_dir_all(&p);
        p
    }
    fn jogo(motor: &str, p: &Path) -> Jogo {
        Jogo { motor: motor.into(), pasta: p.into(), ..Default::default() }
    }
    #[test]
    fn capa_enorme_ou_de_fora_do_jogo_fica_de_lado() {
        let p = std::env::temp_dir().join("tradutool-capa-fora");
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(p.join("data")).unwrap();
        fs::create_dir_all(p.join("img/titles1")).unwrap();
        fs::write(p.join("segredo.png"), "x").unwrap();
        fs::write(p.join("data/System.json"), r#"{"title1Name":"../../segredo"}"#).unwrap();
        assert!(arte(&jogo("rpgmaker", &p)).is_none());
        let g = p.join("grande.png");
        fs::File::create(&g).unwrap().set_len(GRANDE + 1).unwrap();
        assert!(imagem(&g).is_none());
        assert!(imagem(&p.join("segredo.png")).is_some());
    }
    #[test]
    fn capa_do_rpgmaker_trancada_abre() {
        let p = pasta("rpg");
        fs::create_dir_all(p.join("data")).unwrap();
        fs::create_dir_all(p.join("img/titles1")).unwrap();
        fs::write(p.join("data/System.json"), "\u{feff}{\"title1Name\":\"Noite\"}").unwrap();
        fs::write(p.join("img/titles1/Noite.png_"), [b"RPGMV\0\0\0\0\x03\x01\0\0\0\0\0".to_vec(), vec![7; 16], b"resto".to_vec()].concat())
            .unwrap();
        assert_eq!(arte(&jogo("rpgmaker", &p)).unwrap(), [&PNG[..], b"resto"].concat());
    }
    #[test]
    fn capa_de_dentro_do_pacote_do_renpy() {
        let p = pasta("rpy");
        fs::create_dir_all(p.join("game")).unwrap();
        let k = 0xdeadbeefu32;
        let img = b"imagem do menu";
        let mut b = vec![b' '; 34];
        b.extend(img);
        let mut i = b"\x80\x02}q\0(".to_vec();
        for (n, o, t) in [("gui/overlay/main_menu.png", 1u32, 2u32), ("gui/main_menu.png", 37, 11)] {
            i.push(b'X');
            i.extend((n.len() as u32).to_le_bytes());
            i.extend(n.bytes());
            i.extend(b"q\x01]q\x02\x8a\x05");
            i.extend((o ^ k).to_le_bytes());
            i.push(0);
            i.extend(b"\x8a\x05");
            i.extend((t ^ k).to_le_bytes());
            i.push(0);
            i.extend(b"U\x03ima\x87q\x03a");
        }
        let onde = b.len();
        let mut z = flate2::write::ZlibEncoder::new(vec![], Default::default());
        z.write_all(&i).unwrap();
        b.extend(z.finish().unwrap());
        b.splice(..34, format!("RPA-3.0 {onde:016x} {k:08x}\n").bytes());
        fs::write(p.join("game/a.rpa"), &b).unwrap();
        assert_eq!(arte(&jogo("renpy", &p)).unwrap(), img);
        for n in 0..b.len() {
            fs::write(p.join("game/a.rpa"), &b[..n]).unwrap();
            let _ = arte(&jogo("renpy", &p));
        }
    }
    #[test]
    fn icone_da_pasta_vem_antes() {
        let p = pasta("ico");
        fs::create_dir_all(p.join("www/icon")).unwrap();
        fs::write(p.join("www/icon/icon.png"), "x").unwrap();
        assert_eq!(desenho(&jogo("rpgmaker", &p)).unwrap(), b"x");
        assert!(desenho(&jogo("unity", &p)).is_none());
    }
    #[test]
    fn icone_vem_do_programa() {
        let v = icone(Path::new("C:/Windows/explorer.exe")).unwrap();
        assert_eq!(v.len(), 8 + 256 * 256 * 4);
        assert!(v[8..].chunks(4).any(|p| p[3] > 0));
        assert!(icone(Path::new("C:/nao-existe.exe")).is_none());
    }
    #[test]
    fn recorte_tira_a_barra() {
        let mut v = [300u32.to_le_bytes(), 200u32.to_le_bytes()].concat();
        for y in 0..200u32 {
            for x in 0..300u32 {
                v.extend([x as u8, y as u8, 0, 255]);
            }
        }
        let r = recorta(v.clone(), [0, 30, 300, 200]);
        assert_eq!((r[0..2].to_vec(), r[4]), (vec![44, 1], 170));
        assert_eq!(r[8..12], [0, 30, 0, 255]);
        assert_eq!(r.len(), 8 + 300 * 170 * 4);
        assert_eq!(recorta(v.clone(), [0, 0, 10, 10]), v);
        assert_eq!(recorta(v.clone(), [-50, -9, 9999, 9999]), v);
    }
    #[test]
    fn foto_so_da_janela_do_jogo() {
        assert!(foto(&jogo("unity", &pasta("sem-janela"))).is_none());
    }
}
