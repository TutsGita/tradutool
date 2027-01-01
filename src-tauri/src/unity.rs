//! Procura os textos nos arquivos de um jogo Unity, para traduzir antes de jogar.
//! Sobrar texto nao faz mal: o jogo so troca o que aparece igual na tela. O que faltar e traduzido enquanto se joga.
use crate::rpg::{csv, legivel, Leitura};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn u32be(b: &[u8], i: usize) -> Option<usize> {
    Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize)
}
fn u64be(b: &[u8], i: usize) -> Option<usize> {
    Some(u64::from_be_bytes(b.get(i..i + 8)?.try_into().ok()?) as usize)
}
fn fim(b: &[u8], i: usize) -> Option<usize> {
    b.get(i..)?.iter().position(|x| *x == 0).map(|n| i + n + 1)
}

/// O LZ4 nunca aumenta mais de 255 vezes: quem promete mais do que isso esta estragado.
fn cabe(veio: usize, tam: usize) -> bool {
    tam <= 1 << 30 && tam / 255 <= veio
}
fn lz4(b: &[u8], tam: usize) -> Option<Vec<u8>> {
    if !cabe(b.len(), tam) {
        return None;
    }
    let mut r: Vec<u8> = Vec::with_capacity(tam);
    let mut i = 0;
    let mais = |i: &mut usize, mut n: usize| -> Option<usize> {
        if n == 15 {
            loop {
                let x = *b.get(*i)? as usize;
                *i += 1;
                n += x;
                if x != 255 {
                    break;
                }
            }
        }
        Some(n)
    };
    while i < b.len() {
        let t = b[i] as usize;
        i += 1;
        let n = mais(&mut i, t >> 4)?;
        r.extend_from_slice(b.get(i..i + n)?);
        i += n;
        if i >= b.len() {
            break;
        }
        let d = b[i] as usize | (*b.get(i + 1)? as usize) << 8;
        i += 2;
        let n = mais(&mut i, t & 15)? + 4;
        if d == 0 || d > r.len() || r.len() + n > tam {
            return None;
        }
        for _ in 0..n {
            r.push(r[r.len() - d]);
        }
    }
    (r.len() == tam).then_some(r)
}
/// Pacote UnityFS: entrega um por um os arquivos de dentro (menos imagem e som), abrindo so os blocos deles para poupar memoria.
fn pacote(b: &[u8], faz: &mut dyn FnMut(&[u8])) -> Option<()> {
    let v = u32be(b, 8)?;
    let i = fim(b, fim(b, 12)?)?;
    let (tc, tu, fl) = (u32be(b, i + 8)?, u32be(b, i + 12)?, u32be(b, i + 16)?);
    let mut i = i + 20;
    if v >= 7 {
        i = i.next_multiple_of(16);
    }
    let c = if fl & 0x80 != 0 {
        b.get(b.len().checked_sub(tc)?..)?
    } else {
        let c = b.get(i..i.checked_add(tc)?)?;
        i += tc;
        c
    };
    if fl & 0x200 != 0 {
        i = i.next_multiple_of(16);
    }
    let info = match fl & 0x3f {
        0 => c.to_vec(),
        2 | 3 => lz4(c, tu)?,
        _ => return None,
    };
    let n = u32be(&info, 16)?;
    let mut k = 20;
    let mut blocos = vec![];
    let mut o = 0usize;
    for _ in 0..n {
        let (u, c, f) = (u32be(&info, k)?, u32be(&info, k + 4)?, info.get(k + 9)? & 0x3f);
        k += 10;
        blocos.push((o, u, b.get(i..i.checked_add(c)?)?, f));
        i += c;
        o = o.checked_add(u)?;
    }
    let n = u32be(&info, k)?;
    k += 4;
    // pacote estragado pode pedir o mesmo bloco sem parar
    let mut resta = 8usize << 30;
    for _ in 0..n {
        let (o, t) = (u64be(&info, k)?, u64be(&info, k + 8)?);
        let f = fim(&info, k + 20)?;
        let nome = String::from_utf8_lossy(info.get(k + 20..f - 1)?).into_owned();
        k = f;
        let ate = o.checked_add(t)?;
        if nome.ends_with(".resS") || nome.ends_with(".resource") || t > 1_000_000_000 {
            continue;
        }
        let mut d: Vec<u8> = vec![];
        for (p, u, c, f) in blocos.iter().filter(|x| x.0 < ate && x.0 + x.1 > o) {
            resta = resta.checked_sub(*u)?;
            let y = match f {
                0 => c.to_vec(),
                2 | 3 => lz4(c, *u)?,
                _ => return None,
            };
            d.extend_from_slice(y.get(o.saturating_sub(*p)..(ate - p).min(*u))?);
        }
        faz(&d);
    }
    Some(())
}
fn valores(v: &serde_json::Value, l: &mut Leitura) {
    match v {
        serde_json::Value::String(t) => {
            let t = t.strip_prefix('^').unwrap_or(t);
            if legivel(t) {
                l.poe(t.trim());
            }
        }
        serde_json::Value::Array(a) => {
            for x in a {
                valores(x, l);
            }
        }
        serde_json::Value::Object(o) => {
            for x in o.values() {
                valores(x, l);
            }
        }
        _ => {}
    }
}
/// Um texto grande e um arquivo do jogo (roteiro, tabela ou JSON): separa as falas de dentro.
fn arquivo(t: &str, l: &mut Leitura) {
    let t = t.trim_start_matches('\u{feff}');
    if t.trim_start().starts_with(['{', '[']) {
        if let Ok(v) = serde_json::from_str(t) {
            return valores(&v, l);
        }
    }
    let cab = t.lines().next().unwrap_or("");
    if cab.matches(',').count() > 1 || cab.contains('\t') {
        for c in csv(t).into_iter().flatten() {
            if legivel(&c) {
                l.poe(c.trim());
            }
        }
    } else {
        for x in t.lines() {
            if legivel(x) {
                l.poe(x.trim());
            }
        }
    }
}
/// "Pipe (2)": objeto duplicado no editor, nao e fala.
fn copia(t: &str) -> bool {
    t.strip_suffix(')').and_then(|x| x.rsplit_once(" (")).is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
}
/// A Unity grava texto como tamanho + letras, sempre em posicao multipla de 4.
fn varre(b: &[u8], l: &mut Leitura) {
    let mut i = 0;
    while i + 8 <= b.len() {
        let n = u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize;
        if (2..4_000_000).contains(&n) && i + 4 + n <= b.len() && b[i + 4] >= 9 {
            let f = i + 4 + n;
            let g = f.next_multiple_of(4).min(b.len());
            if b[f..g].iter().all(|x| *x == 0) {
                if let Ok(t) = std::str::from_utf8(&b[i + 4..f]) {
                    if !t.chars().any(|c| c.is_control() && !"\n\r\t".contains(c)) {
                        if t.len() > 1500 || t.lines().count() > 12 {
                            arquivo(t, l);
                        } else if legivel(t) && !copia(t) {
                            l.poe(t);
                            if t.contains('\r') {
                                l.poe(&t.replace("\r\n", "\n"));
                            }
                        }
                        i = g;
                        continue;
                    }
                }
            }
        }
        i += 4;
    }
}
/// Textos escritos dentro do programa do jogo (Assembly-CSharp.dll, trecho "#US").
fn programa(b: &[u8], l: &mut Leitura) -> Option<()> {
    let r = b.windows(4).position(|x| x == b"BSJB")?;
    let le = |i: usize| -> Option<usize> { Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize) };
    let mut k = r + 16 + le(r + 12)?;
    let n = u16::from_le_bytes(b.get(k + 2..k + 4)?.try_into().ok()?);
    k += 4;
    for _ in 0..n {
        let (o, t) = (r + le(k)?, le(k + 4)?);
        let f = fim(b, k + 8)?;
        let nome = &b[k + 8..f - 1];
        k = k + 8 + (f - k - 8).next_multiple_of(4);
        if nome != b"#US" {
            continue;
        }
        let u = b.get(o..o + t)?;
        let mut i = 1;
        while i < u.len() {
            let (n, m) = match u[i] {
                x if x < 0x80 => (x as usize, 1),
                x if x < 0xc0 => ((x as usize & 0x3f) << 8 | *u.get(i + 1)? as usize, 2),
                x => (
                    (x as usize & 0x1f) << 24 | (*u.get(i + 1)? as usize) << 16 | (*u.get(i + 2)? as usize) << 8 | *u.get(i + 3)? as usize,
                    4,
                ),
            };
            i += m;
            if n > 4 {
                let c: Vec<u16> = u.get(i..i + n - 1)?.chunks_exact(2).map(|x| u16::from_le_bytes([x[0], x[1]])).collect();
                let t = String::from_utf16_lossy(&c);
                if legivel(&t) {
                    l.poe(&t);
                }
            }
            i += n;
        }
    }
    Some(())
}
fn junta(p: &Path, v: &mut Vec<PathBuf>, fundo: u8) {
    for e in fs::read_dir(p).into_iter().flatten().flatten() {
        let Ok(t) = e.file_type() else { continue };
        if t.is_dir() {
            if fundo < 6 {
                junta(&e.path(), v, fundo + 1);
            }
        } else if t.is_file() {
            v.push(e.path());
        }
    }
}

pub fn le(exe: &Path) -> Leitura {
    let d = exe.with_file_name(format!("{}_Data", exe.file_stem().unwrap_or_default().to_string_lossy()));
    let mut l = Leitura::default();
    let mut v = vec![];
    for e in fs::read_dir(&d).into_iter().flatten().flatten().map(|e| e.path()).filter(|e| e.is_file()) {
        v.push(e);
    }
    junta(&d.join("StreamingAssets"), &mut v, 0);
    v.sort();
    for f in v {
        let nome = f.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        let ext = f.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        if ["ress", "resource", "mp4", "webm", "ogg", "wav", "mp3", "bank", "png", "jpg", "dll", "info", "config"].contains(&ext.as_str())
            || nome.starts_with("globalgamemanagers")
            || fs::metadata(&f).map(|m| m.len() > 1_000_000_000).unwrap_or(true)
        {
            continue;
        }
        let Ok(b) = fs::read(&f) else { continue };
        if b.starts_with(b"UnityFS\0") {
            let _ = pacote(&b, &mut |x| varre(x, &mut l));
        } else if ["json", "txt", "csv", "tsv", "ink", "yarn"].contains(&ext.as_str()) {
            arquivo(&String::from_utf8_lossy(&b), &mut l);
        } else if ext == "assets" || nome.starts_with("level") || nome.starts_with("sharedassets") || nome == "maindata" {
            varre(&b, &mut l);
        }
    }
    for e in fs::read_dir(d.join("Managed")).into_iter().flatten().flatten().map(|e| e.path()) {
        if e.file_name().is_some_and(|n| n.to_string_lossy().starts_with("Assembly-CSharp") && n.to_string_lossy().ends_with(".dll")) {
            if let Ok(b) = fs::read(&e) {
                programa(&b, &mut l);
            }
        }
    }
    l
}
/// Lista pronta que o XUnity carrega ao abrir.
pub fn lista(t: &std::collections::HashMap<String, String>) -> String {
    let e = |s: &str| s.replace('\\', "\\\\").replace('\r', "\\r").replace('\n', "\\n").replace('=', "\\=").replace("//", "/\\u002f");
    let mut v: Vec<_> = t
        .iter()
        .filter(|(a, b)| a != b && !b.is_empty() && !a.starts_with('#') && !a.starts_with("r:") && !a.starts_with("sr:"))
        .map(|(a, b)| format!("{}={}\r\n", e(a), e(b)))
        .collect();
    v.sort();
    v.concat()
}

#[cfg(test)]
mod testes {
    use super::*;
    fn t(s: &str) -> Vec<u8> {
        let mut b = (s.len() as u32).to_le_bytes().to_vec();
        b.extend(s.bytes());
        b.resize(b.len().next_multiple_of(4), 0);
        b
    }
    #[test]
    fn acha_texto_solto_e_ignora_nome_de_arquivo() {
        let mut b = vec![7, 0, 0, 0];
        for x in ["Press any key", "Sprites/hero_01", "PlayerController", "Pipe (2)", "Start", "開始する"] {
            b.extend(t(x));
        }
        let mut l = Leitura::default();
        varre(&b, &mut l);
        assert_eq!(l.falas, ["Press any key", "Start", "開始する"]);
    }
    #[test]
    fn bloco_que_promete_mais_do_que_cabe_e_recusado() {
        assert!(!cabe(16, 1 << 30), "16 bytes nao viram 1 GB");
        assert!(cabe(16, 255 * 16) && cabe(1 << 20, 100 << 20));
    }
    #[test]
    fn separa_as_falas_de_um_roteiro() {
        let mut l = Leitura::default();
        arquivo(r#"{"root":["^Hello there.","\n",{"f":1,"txt":"Who are you?"}]}"#, &mut l);
        arquivo("id,en,ja\na1,\"Hi, friend\",やあ\n", &mut l);
        for x in ["Hello there.", "Who are you?", "Hi, friend"] {
            assert!(l.falas.iter().any(|y| y == x), "{:?}", l.falas);
        }
    }
    #[test]
    fn pacote_unityfs_le_so_o_que_interessa() {
        let mut dados = t("Press any key");
        dados.resize(32, 0);
        let resto = t("Not this one");
        let tudo = [dados.clone(), resto.clone()].concat();
        let blocos: Vec<Vec<u8>> = tudo
            .chunks(20)
            .map(|c| {
                let mut v = if c.len() < 15 { vec![(c.len() as u8) << 4] } else { vec![0xf0, (c.len() - 15) as u8] };
                v.extend(c);
                v
            })
            .collect();
        let mut i = vec![0; 16];
        i.extend((blocos.len() as u32).to_be_bytes());
        for (b, c) in blocos.iter().zip(tudo.chunks(20)) {
            i.extend((c.len() as u32).to_be_bytes());
            i.extend((b.len() as u32).to_be_bytes());
            i.extend(3u16.to_be_bytes());
        }
        i.extend(2u32.to_be_bytes());
        for (o, n, nome) in [(0u64, 32u64, "level0"), (32, resto.len() as u64, "level0.resS")] {
            i.extend(o.to_be_bytes());
            i.extend(n.to_be_bytes());
            i.extend([0; 4]);
            i.extend(nome.bytes());
            i.push(0);
        }
        let mut b = b"UnityFS\0".to_vec();
        b.extend(6u32.to_be_bytes());
        b.extend(b"5.x.x\x002019\0");
        b.extend([0; 8]);
        for n in [i.len(), i.len(), 0] {
            b.extend((n as u32).to_be_bytes());
        }
        b.extend(&i);
        for x in &blocos {
            b.extend(x);
        }
        let mut l = Leitura::default();
        assert!(pacote(&b, &mut |x| varre(x, &mut l)).is_some());
        assert_eq!(l.falas, ["Press any key"]);
        for n in 0..b.len() {
            let _ = pacote(&b[..n], &mut |_| {});
        }
    }
    #[test]
    fn lz4_de_pacote() {
        assert_eq!(lz4(&[0x35, b'a', b'b', b'c', 3, 0, 0x10, b'z'], 13).unwrap(), b"abcabcabcabcz");
        assert!(lz4(&[0x35, b'a'], 13).is_none());
    }
    #[test]
    fn lista_do_xunity_escapa() {
        let m =
            [("a=b\nc".to_string(), "x".to_string()), ("ok".into(), "ok".into()), ("r:x".into(), "y".into()), ("a//b".into(), "c".into())]
                .into();
        assert_eq!(lista(&m), "a/\\u002fb=c\r\na\\=b\\nc=x\r\n");
    }
}
