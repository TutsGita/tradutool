//! RPG Maker XP, VX e VX Ace: acha os textos do jogo e devolve os arquivos de dados ja em portugues.
//! Nunca muda script, comando de script, comentario, nome de arquivo nem nome que o script do jogo procura.
use crate::{
    letras::{self, Letra},
    marshal::{self, Dados, Tipo, V},
    pacote::Pacote,
    rpg::Leitura,
};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edicao {
    Xp,
    Vx,
    Ace,
}
use Edicao::*;
const TRANCADO: &str = "Os dados deste jogo estão trancados pelo autor; não consigo ler as falas.";

impl Edicao {
    pub fn nome(self) -> &'static str {
        match self {
            Xp => "XP",
            Vx => "VX",
            Ace => "VX Ace",
        }
    }
    fn dados(self) -> &'static str {
        match self {
            Xp => "rxdata",
            Vx => "rvdata",
            Ace => "rvdata2",
        }
    }
    fn pacote(self) -> &'static str {
        match self {
            Xp => "rgssad",
            Vx => "rgss2a",
            Ace => "rgss3a",
        }
    }
    fn numero(self) -> u8 {
        match self {
            Xp => 1,
            Vx => 2,
            Ace => 3,
        }
    }
    /// Largura util da caixa de falas e quanto o rosto de quem fala toma dela.
    fn caixa(self) -> (i32, i32) {
        match self {
            Xp => (440, 0),
            Vx => (512, 112),
            Ace => (520, 112),
        }
    }
    fn letra(self) -> (&'static [&'static str], i32) {
        match self {
            Xp => (&["Arial"], 22),
            Vx => (&["Verdana", "Arial"], 20),
            Ace => (&["VL Gothic"], 24),
        }
    }
}
fn ini(exe: &Path) -> String {
    fs::read(exe.with_extension("ini")).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}
fn opcao(ini: &str, nome: &str) -> String {
    let acha = |l: &str| l.split_once('=').filter(|(a, _)| a.trim().eq_ignore_ascii_case(nome)).map(|x| x.1.trim().to_string());
    ini.lines().find_map(acha).unwrap_or_default()
}
/// De que RPG Maker e o jogo que este executavel abre. None: nao e um destes.
pub fn edicao(exe: &Path) -> Option<Edicao> {
    let lib = opcao(&ini(exe), "Library").to_uppercase();
    let lib = lib.rsplit(['\\', '/']).next().unwrap_or("");
    let pasta = exe.parent()?;
    let tem = |e: &Edicao| exe.with_extension(e.pacote()).is_file() || pasta.join(format!("Data/System.{}", e.dados())).is_file();
    let da_dll = |e: &Edicao| lib.starts_with(&format!("RGSS{}", e.numero()));
    let todas = [Xp, Vx, Ace];
    // sem o .ini, so vale o pacote: ele tem o nome do executavel, e a pasta Data nao diz qual programa e o jogo
    todas.into_iter().find(|e| da_dll(e) && tem(e)).or_else(|| todas.into_iter().find(|e| exe.with_extension(e.pacote()).is_file()))
}
pub fn pacote(exe: &Path, e: Edicao) -> PathBuf {
    exe.with_extension(e.pacote())
}

/// Um arquivo de dados como o autor fez.
pub struct Arquivo {
    /// A partir da pasta do jogo: "Data/Map001.rxdata".
    pub nome: String,
    pub bytes: Vec<u8>,
}
impl Arquivo {
    fn e(&self, qual: &str) -> bool {
        self.radical() == qual
    }
    fn radical(&self) -> String {
        let n = self.nome.rsplit('/').next().unwrap_or("");
        n.split('.').next().unwrap_or("").to_lowercase()
    }
}
const BANCO: [&str; 11] =
    ["actors", "classes", "skills", "items", "weapons", "armors", "enemies", "states", "system", "commonevents", "troops"];
fn interessa(nome: &str, e: Edicao) -> bool {
    let n = nome.to_lowercase();
    let Some((r, x)) = n.strip_prefix("data/").and_then(|n| n.split_once('.')) else { return false };
    let mapa = r.strip_prefix("map").is_some_and(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()));
    x == e.dados() && (mapa || r == "scripts" || BANCO.contains(&r))
}
/// Le os dados do jogo. `solto` diz de onde tirar um arquivo que esta fora do pacote: o do jogo ou a copia guardada.
pub fn arquivos(exe: &Path, e: Edicao, solto: impl Fn(&str) -> PathBuf) -> Result<Vec<Arquivo>, String> {
    let falha = |x: std::io::Error| format!("Não consegui ler os arquivos do jogo. ({x})");
    let (mut v, mut tem) = (vec![], HashSet::new());
    let p = pacote(exe, e);
    if p.is_file() {
        let p = Pacote::abre(&p).map_err(|x| if x.kind() == std::io::ErrorKind::InvalidData { TRANCADO.into() } else { falha(x) })?;
        for i in p.itens.iter().filter(|i| interessa(&i.nome, e)) {
            if tem.insert(i.nome.to_lowercase()) {
                v.push(Arquivo { nome: i.nome.clone(), bytes: p.le(i).map_err(falha)? });
            }
        }
    }
    let pasta = exe.parent().unwrap_or(exe).join("Data");
    for x in fs::read_dir(pasta).into_iter().flatten().flatten() {
        let nome = format!("Data/{}", x.file_name().to_string_lossy());
        if interessa(&nome, e) && tem.insert(nome.to_lowercase()) {
            v.push(Arquivo { bytes: fs::read(solto(&nome)).map_err(falha)?, nome });
        }
    }
    v.sort_by_key(|a| a.nome.to_lowercase());
    let sistema = v.iter().find(|a| a.e("system")).ok_or(TRANCADO)?;
    marshal::le(&sistema.bytes).map_err(|_| TRANCADO)?;
    Ok(v)
}

/// O que o texto e, para saber como guardar.
#[derive(Clone, Copy, PartialEq)]
enum Uso {
    /// Nome de quem joga: quem decide se muda e a pessoa, em "Nomes".
    Pessoa,
    /// Nome de item, magia, inimigo, elemento...: fica como esta se o script do jogo procura por ele.
    Nome,
    Descricao,
    Termo,
    Escolha,
    /// Nome comparado dentro de um evento: acompanha o que foi feito com o nome.
    Comparado,
}
fn texto<'a>(d: &'a Dados, v: &V) -> Option<&'a str> {
    match d.tipo(v) {
        Some(Tipo::Texto(b)) => std::str::from_utf8(b).ok(),
        _ => None,
    }
}
fn objeto<'a>(d: &'a Dados, v: &V) -> Option<(&'a str, &'a [(usize, V)])> {
    match d.tipo(v) {
        Some(Tipo::Objeto(_, c, campos)) => Some((d.nome(*c), campos)),
        _ => None,
    }
}
fn campo<'a>(d: &Dados, campos: &'a [(usize, V)], nome: &str) -> Option<&'a V> {
    campos.iter().find(|(n, _)| d.nome(*n) == nome).map(|x| &x.1)
}
fn lista<'a>(d: &'a Dados, v: &V) -> &'a [V] {
    match d.tipo(v) {
        Some(Tipo::Lista(l)) => l,
        _ => &[],
    }
}
/// Um comando de evento: codigo e valores.
fn comando<'a>(d: &'a Dados, v: &V) -> Option<(i32, &'a [V])> {
    let (c, campos) = objeto(d, v)?;
    let (V::Int(n), p) = (campo(d, campos, "@code")?, campo(d, campos, "@parameters")?) else { return None };
    (c == "RPG::EventCommand").then(|| (*n, lista(d, p)))
}
/// Listas de comandos do arquivo, na ordem em que aparecem.
fn eventos(d: &Dados) -> Vec<usize> {
    let e = |i: &usize| matches!(&d.obj[*i].tipo, Tipo::Lista(l) if l.first().is_some_and(|x| comando(d, x).is_some()));
    (0..d.obj.len()).filter(e).collect()
}
/// Campos que aparecem na tela. O resto do banco de dados e para o jogo, nao para quem joga.
fn campos_de(classe: &str) -> &'static [(&'static str, Uso)] {
    use Uso::*;
    match classe {
        "RPG::Actor" => &[("@name", Pessoa), ("@nickname", Nome), ("@description", Descricao)],
        "RPG::Class" | "RPG::Enemy" => &[("@name", Nome)],
        "RPG::Skill" | "RPG::Item" | "RPG::Weapon" | "RPG::Armor" => {
            &[("@name", Nome), ("@description", Descricao), ("@message1", Termo), ("@message2", Termo)]
        }
        "RPG::State" => &[("@name", Nome), ("@message1", Termo), ("@message2", Termo), ("@message3", Termo), ("@message4", Termo)],
        "RPG::Map" => &[("@display_name", Termo)],
        "RPG::System" => &[("@elements", Nome), ("@skill_types", Nome), ("@weapon_types", Nome), ("@armor_types", Nome)],
        "RPG::System::Terms" | "RPG::System::Words" => &[("", Termo)],
        _ => &[],
    }
}
/// Passa por cada texto solto. Quem recebe devolve o novo, ou None para deixar como esta.
fn soltos(d: &mut Dados, f: &mut dyn FnMut(Uso, &str) -> Option<String>) {
    // (onde mora, em que posicao, texto, uso)
    let mut v: Vec<(usize, usize, V, Uso)> = vec![];
    let mut vistas = HashSet::new(); // a mesma lista pode estar ligada em muitos lugares
    for i in 0..d.obj.len() {
        let Tipo::Objeto(_, c, campos) = &d.obj[i].tipo else { continue };
        for (nome, uso) in campos_de(d.nome(*c)) {
            for (k, (n, x)) in campos.iter().enumerate() {
                let n = d.nome(*n);
                if *nome != n && !nome.is_empty() || n == "@gold" {
                    continue;
                }
                match (x, d.tipo(x)) {
                    (V::Obj(l), Some(Tipo::Lista(_))) if !vistas.insert(*l) => {}
                    (V::Obj(l), Some(Tipo::Lista(t))) => v.extend(t.iter().enumerate().map(|(q, y)| (*l, q, y.clone(), *uso))),
                    _ => v.push((i, k, x.clone(), *uso)),
                }
            }
        }
    }
    for l in eventos(d) {
        for x in lista(d, &V::Obj(l)) {
            let Some((c, p)) = comando(d, x) else { continue };
            let Some((_, campos)) = objeto(d, x) else { continue };
            let Some(V::Obj(onde)) = campo(d, campos, "@parameters") else { continue };
            match (c, p) {
                (102, [V::Obj(e), ..]) if vistas.insert(*e) => {
                    v.extend(lista(d, &p[0]).iter().enumerate().map(|(q, y)| (*e, q, y.clone(), Uso::Escolha)))
                }
                (320 | 324, [_, n, ..]) => v.push((*onde, 1, n.clone(), Uso::Nome)),
                (111, [V::Int(4), _, V::Int(1), n, ..]) => v.push((*onde, 3, n.clone(), Uso::Comparado)),
                _ => {}
            }
        }
    }
    for (onde, k, x, uso) in v {
        let Some(t) = texto(d, &x) else { continue };
        let duas = t.contains("\r\n");
        let Some(n) = f(uso, &t.replace("\r\n", "\n")) else { continue };
        let n = if duas { n.replace('\n', "\r\n") } else { n };
        let novo = outro_texto(d, &x, &n);
        match &mut d.obj[onde].tipo {
            Tipo::Objeto(_, _, c) => c[k].1 = novo,
            Tipo::Lista(l) => l[k] = novo,
            _ => {}
        }
    }
}
/// Texto novo no lugar de outro. O VX Ace diz em cada um que letras ele usa; acento precisa de UTF-8.
fn outro_texto(d: &mut Dados, x: &V, n: &str) -> V {
    let extras = match x {
        V::Obj(i) => d.obj[*i].extras.clone(),
        _ => None,
    };
    let extras = extras.map(|_| vec![(d.simbolo("E"), V::Sim(true))]);
    d.texto(n, extras)
}

/// Uma caixa de falas: de qual comando a qual, e as linhas.
struct Caixa {
    de: usize,
    ate: usize,
    linhas: Vec<String>,
    rosto: bool,
    /// Linhas que a escolha ou o numero logo depois ocupa na mesma caixa.
    embaixo: usize,
    rolando: bool,
}
fn caixas(d: &Dados, l: &[V], e: Edicao) -> Vec<Caixa> {
    let ve = |i: usize| l.get(i).and_then(|x| comando(d, x));
    let linha = |i: usize| ve(i).and_then(|(_, p)| p.first()).and_then(|x| texto(d, x)).map(String::from);
    let (mut v, mut i) = (vec![], 0);
    while let Some((c, p)) = ve(i) {
        let de = i;
        i += 1;
        let segue = match c {
            101 => 401,
            105 if e == Ace => 405,
            _ => continue,
        };
        let mut linhas = if e == Xp { vec![linha(de)] } else { vec![] };
        while ve(i).is_some_and(|x| x.0 == segue) {
            linhas.push(linha(i));
            i += 1;
        }
        let Some(linhas) = linhas.into_iter().collect::<Option<Vec<_>>>() else { continue };
        let embaixo = match ve(i) {
            Some((102, [e, ..])) => lista(d, e).len(),
            Some((103, _)) => 1,
            _ => 0,
        };
        let rosto = e != Xp && p.first().and_then(|x| texto(d, x)).is_some_and(|x| !x.is_empty());
        v.push(Caixa { de, ate: i, linhas, rosto, embaixo: if e == Ace { 0 } else { embaixo }, rolando: c == 105 });
    }
    v
}

/// Textos entre aspas dos scripts. Nome do banco de dados que aparece ali pode ser procurado pelo jogo: nao muda.
#[derive(Default)]
struct Scripts {
    tudo: String,
    citados: HashSet<String>,
}
/// Jogo nenhum tem tanto codigo: acima disto e pacote feito para travar o programa.
const SCRIPTS_MAX: usize = 64 << 20;
fn cita(s: &str, v: &mut HashSet<String>) {
    for l in s.lines() {
        for q in ['"', '\''] {
            // entre cada par de aspas e tambem entre um par e outro: apostrofo de comentario nao esconde nada
            let p: Vec<_> = l.split(q).collect();
            if p.len() > 2 {
                v.extend(p[1..p.len() - 1].iter().filter(|x| !x.is_empty()).map(|x| x.to_string()));
            }
        }
        // lista de palavras: %w[Fire Ice]
        for p in l.split("%w").skip(1) {
            let fecha = match p.chars().next() {
                Some('[') => ']',
                Some('(') => ')',
                Some('{') => '}',
                _ => continue,
            };
            v.extend(p[1..].split(fecha).next().unwrap_or("").split_whitespace().map(String::from));
        }
    }
}
impl Scripts {
    /// O jogo pode procurar por este nome. Sem conseguir ler os scripts, vale para todos.
    fn procura(&self, t: &str) -> bool {
        self.tudo.is_empty() || self.citados.contains(t)
    }
}
fn scripts(arqs: &[Arquivo], lidos: &[(usize, Dados)]) -> Scripts {
    let mut s = Scripts::default();
    for a in arqs.iter().filter(|a| a.e("scripts")) {
        let Ok(d) = marshal::le(&a.bytes) else { continue };
        for x in d.raiz.iter().flat_map(|r| lista(&d, r)) {
            let Some(Tipo::Texto(b)) = lista(&d, x).get(2).and_then(|t| d.tipo(t)) else { continue };
            if s.tudo.len() > SCRIPTS_MAX {
                break;
            }
            let mut t = vec![];
            let _ = flate2::read::ZlibDecoder::new(&b[..]).take(8 << 20).read_to_end(&mut t);
            s.tudo += &String::from_utf8_lossy(&t);
            s.tudo.push('\n');
        }
    }
    cita(&s.tudo, &mut s.citados);
    for (_, d) in lidos {
        for x in eventos(d).iter().flat_map(|l| lista(d, &V::Obj(*l))) {
            match comando(d, x) {
                Some((355 | 655, [t, ..])) | Some((111, [V::Int(12), t, ..])) => cita(texto(d, t).unwrap_or(""), &mut s.citados),
                _ => {}
            }
        }
    }
    s
}
fn abre(arqs: &[Arquivo]) -> Vec<(usize, Dados)> {
    let serve = |(i, a): (usize, &Arquivo)| {
        if a.e("scripts") {
            return None;
        }
        // arquivo que nao volta igual ao ser regravado fica de fora: melhor sem traducao que estragado
        marshal::le(&a.bytes).ok().filter(|d| marshal::grava(d) == a.bytes).map(|d| (i, d))
    };
    arqs.iter().enumerate().filter_map(serve).collect()
}

pub fn le(arqs: &[Arquivo], e: Edicao) -> Leitura {
    let mut l = Leitura::default();
    let mut lidos = abre(arqs);
    let s = scripts(arqs, &lidos);
    for (_, d) in &mut lidos {
        soltos(d, &mut |uso, t| {
            match uso {
                Uso::Pessoa => {
                    l.nome(t);
                    l.poe(t);
                }
                Uso::Nome if s.procura(t) => {}
                Uso::Comparado => {}
                _ => l.poe(t),
            }
            None
        });
        for i in eventos(d) {
            for c in caixas(d, lista(d, &V::Obj(i)), e) {
                l.poe(&c.linhas.join("\n"));
            }
        }
    }
    l
}

/// A fonte que o jogo usa, lida dos scripts dele, ou a de fabrica.
fn letra(exe: &Path, e: Edicao, s: &str) -> Letra {
    let valor = |nome: &str| {
        let certo = |l: &&str| !l.trim_start().starts_with('#');
        s.lines().filter(certo).filter_map(|l| l.split_once(nome)?.1.trim_start().strip_prefix('=')).filter(|x| !x.starts_with('=')).last()
    };
    let aspas = |t: &str| {
        let mut v = HashSet::new();
        cita(t, &mut v);
        let mut v: Vec<_> = v.into_iter().filter(|x| x.chars().any(|c| c.is_alphabetic())).collect();
        v.sort_by_key(|x| t.find(x.as_str()));
        v
    };
    let (padrao, tam) = e.letra();
    let mut nomes = vec![];
    if let Some(t) = valor("Font.default_name") {
        nomes = aspas(t);
        // o nome pode estar guardado noutro lugar: Font.default_name = FONTE
        let guarda = t.trim().split(|c: char| !c.is_alphanumeric() && !"_$@".contains(c)).next().unwrap_or("");
        if nomes.is_empty() && !guarda.is_empty() {
            nomes = valor(guarda).map(aspas).unwrap_or_default();
        }
    }
    nomes.extend(padrao.iter().map(|x| x.to_string()));
    let tam = valor("Font.default_size")
        .and_then(|t| t.trim().split(|c: char| !c.is_ascii_digit()).next()?.parse().ok())
        .filter(|t| (8..=60).contains(t))
        .unwrap_or(tam);
    let mut pastas = vec![exe.parent().unwrap_or(exe).join("Fonts")];
    let i = ini(exe);
    for n in ["RTP", "RTP1", "RTP2", "RTP3"] {
        pastas.extend(letras::rtp(e.numero(), &opcao(&i, n)).map(|p| p.join("Fonts")));
    }
    Letra::nova(&nomes, tam, &pastas)
}

/// Negrito, italico e normal, que vem colados na palavra: "\\fiOi".
fn estilo(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() > 1 && b[0].eq_ignore_ascii_case(&b'f') && b"bBiIrR".contains(&b[1])
}
/// Pedacos da fala: codigo do jogo inteiro ("\c[2]", "\name[Old Man]"), espaco ou palavra.
fn pedacos(s: &str) -> Vec<&str> {
    let (b, mut v, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() {
        let de = i;
        if b[i] == b'\\' {
            i += 1;
            let letras = b[i..].iter().take_while(|c| c.is_ascii_alphabetic()).count();
            // "\." e "\\" tem um sinal so; ele pode ser uma letra de varios bytes
            let aberto = matches!(b.get(i + letras), Some(b'[' | b'<'));
            i += match letras {
                0 => s[i..].chars().next().map_or(0, char::len_utf8),
                _ if aberto => letras,
                _ if estilo(&s[i..]) => 2,
                _ if b[i].eq_ignore_ascii_case(&b'g') => 1,
                _ => letras,
            };
            let fecha = match b.get(i) {
                Some(b'[') if letras > 0 => ']',
                Some(b'<') if letras > 0 => '>',
                _ => '\0',
            };
            i += s[i..].find(fecha).filter(|_| fecha != '\0').map_or(0, |n| n + 1);
        } else if b[i] == b' ' {
            i += 1;
        } else {
            i += s[i..].find([' ', '\\']).unwrap_or(s.len() - i);
        }
        v.push(&s[de..i]);
    }
    v
}
struct Medida<'a> {
    letra: &'a Letra,
    /// Nome de cada personagem, para "\n[1]".
    pessoas: &'a HashMap<usize, String>,
}
impl Medida<'_> {
    /// Largura do pedaco. `tam` e o tamanho da letra, que alguns codigos mudam dali em diante.
    fn pedaco(&self, p: &str, tam: &mut i32) -> i32 {
        let Some(c) = p.strip_prefix('\\') else { return self.letra.largura(*tam, p) };
        let n = || c.split(['[', ']']).nth(1).and_then(|x| x.trim().parse::<i32>().ok());
        match c.split('[').next().unwrap_or("").to_lowercase().as_str() {
            "v" => self.letra.largura(*tam, "000"),
            "n" => self.letra.largura(*tam, n().and_then(|n| self.pessoas.get(&(n as usize))).map_or("Nome", String::as_str)),
            "p" => self.letra.largura(*tam, "Nome"),
            "i" => 24,
            "\\" => self.letra.largura(*tam, "\\"),
            x => {
                match x {
                    "{" if *tam <= 64 => *tam += 8,
                    "}" if *tam >= 16 => *tam -= 8,
                    "fr" => *tam = self.letra.tamanho,
                    "fs" => *tam = n().filter(|n| (6..=96).contains(n)).unwrap_or(*tam),
                    _ => {}
                }
                0
            }
        }
    }
    fn linha(&self, s: &str, tam: &mut i32) -> i32 {
        pedacos(s).into_iter().map(|p| self.pedaco(p, tam)).sum()
    }
    fn larguras(&self, s: &str) -> Vec<i32> {
        let mut tam = self.letra.tamanho;
        s.split('\n').map(|l| self.linha(l, &mut tam)).collect()
    }
    fn maior(&self, s: &str) -> i32 {
        self.larguras(s).into_iter().max().unwrap_or(0)
    }
    /// Quebra nos espacos. A linha que ja cabe fica como esta; espaco e codigo no fim nao abrem linha nova.
    fn quebra(&self, s: &str, cabe: i32) -> Vec<String> {
        let (mut r, mut tam) = (vec![], self.letra.tamanho);
        for l in s.split('\n') {
            let mut depois = tam;
            if self.linha(l.trim_end_matches(' '), &mut depois) <= cabe {
                r.push(l.to_string());
                tam = depois;
                continue;
            }
            let (mut u, mut larg) = (String::new(), 0);
            let (mut palavra, mut lp) = (String::new(), 0);
            for p in pedacos(l).into_iter().chain([" "]) {
                if p != " " {
                    palavra += p;
                    lp += self.pedaco(p, &mut tam);
                    continue;
                }
                let espaco = self.letra.largura(tam, " ");
                if larg > 0 && lp > 0 && larg + espaco + lp > cabe {
                    r.push(std::mem::take(&mut u).trim_end_matches(' ').to_string());
                    larg = 0;
                } else if !u.is_empty() {
                    u.push(' ');
                    larg += espaco;
                }
                u += &std::mem::take(&mut palavra);
                larg += std::mem::take(&mut lp);
            }
            r.push(u.trim_end_matches(' ').to_string());
        }
        r
    }
}
/// O que estava valendo no fim de uma caixa: nome de quem fala, cor, tamanho e estilo. A caixa seguinte comeca do zero.
fn herda(s: &str) -> String {
    let (mut nome, mut cor, mut tams, mut jeito) = ("", "", String::new(), "");
    for p in pedacos(s).into_iter().filter(|p| p.starts_with('\\')) {
        let c = p[1..].to_lowercase();
        if c.starts_with("c[") {
            cor = if c == "c[0]" { "" } else { p };
        } else if c == "fr" {
            (cor, jeito) = ("", "");
            tams.clear();
        } else if c == "fb" || c == "fi" {
            jeito = p;
        } else if c == "{" || c == "}" || c.starts_with("fs[") {
            tams += p;
        } else if c.starts_with('n') && c.contains('<') || c.starts_with("name[") {
            nome = p;
        }
    }
    format!("{nome}{cor}{tams}{jeito}")
}
/// O autor centralizou a linha com espacos: a traducao tem outro tamanho e precisa de outra conta.
fn no_meio(m: &Medida, antes: &str, depois: &str) -> String {
    let espacos = |l: &str| l.len() - l.trim_start_matches(' ').len();
    let (velhas, la, ld) = (antes.split('\n').collect::<Vec<_>>(), m.larguras(antes), m.larguras(depois));
    let arruma = |(i, l): (usize, &str)| {
        let Some(n) = velhas.get(i).map(|v| espacos(v)).filter(|n| *n > 4 && espacos(l) == *n) else { return l.to_string() };
        // a sobra cresceu dos dois lados: metade dela sai dos espacos do comeco
        let a_mais = (ld[i] - la[i]) / 2 / m.letra.largura(m.letra.tamanho, " ").max(1);
        " ".repeat((n as i32 - a_mais).max(0) as usize) + l.trim_start_matches(' ')
    };
    depois.split('\n').enumerate().map(arruma).collect::<Vec<_>>().join("\n")
}
/// Quanto cabe numa linha, com e sem rosto: o padrao do RPG Maker, corrigido pelas linhas que o autor escreveu.
fn limites(lidos: &[(usize, Dados)], e: Edicao, m: &Medida) -> [i32; 2] {
    let (mut v, (caixa, rosto)) = ([vec![], vec![]], e.caixa());
    for (_, d) in lidos {
        for c in eventos(d).iter().flat_map(|i| caixas(d, lista(d, &V::Obj(*i)), e)).filter(|c| !c.rolando) {
            v[c.rosto as usize].extend(m.larguras(&c.linhas.join("\n")));
        }
    }
    let mut r = [caixa, caixa - rosto];
    for (padrao, mut v) in r.iter_mut().zip(v) {
        v.sort_unstable();
        // as 2% mais largas podem ser engano do autor
        let Some(larga) = v.get(v.len() * 98 / 100) else { continue };
        if v.len() >= 20 && *larga > *padrao {
            *padrao = (*larga).min(*padrao * 8 / 5);
        } else if v.len() >= 60 && *larga < *padrao * 17 / 20 {
            *padrao = *larga;
        }
        *padrao = *padrao * 98 / 100;
    }
    r
}
/// Divide as linhas em caixas. A ultima deixa lugar para a escolha que vem junto.
fn divide(l: Vec<String>, cabe: usize, embaixo: usize) -> Vec<Vec<String>> {
    let resto = if embaixo < cabe { cabe - embaixo } else { cabe };
    if l.len() <= resto {
        return vec![l];
    }
    let fim = if embaixo == 0 { 0 } else { resto };
    let (a, b) = l.split_at(l.len() - fim);
    let mut r: Vec<Vec<String>> = a.chunks(cabe).map(<[String]>::to_vec).collect();
    if !b.is_empty() {
        r.push(b.to_vec());
    }
    r
}

/// Arquivos que mudam com a traducao, prontos para gravar.
pub fn traduz(exe: &Path, arqs: &[Arquivo], e: Edicao, textos: &HashMap<String, String>) -> Vec<(String, Vec<u8>)> {
    let mut lidos = abre(arqs);
    let s = scripts(arqs, &lidos);
    let letra = letra(exe, e, &s.tudo);
    let (mut tinha, mut pessoas) = (HashMap::new(), HashMap::new());
    let acha = |t: &str| textos.get(t).filter(|n| *n != t).map(|n| letras::troca(n, |c| letra.tem(c)));
    for (_, d) in lidos.iter().filter(|(i, _)| arqs[*i].e("actors")) {
        for (i, x) in d.raiz.iter().flat_map(|r| lista(d, r)).enumerate() {
            let Some(n) = objeto(d, x).and_then(|(_, c)| campo(d, c, "@name")).and_then(|n| texto(d, n)) else { continue };
            tinha.insert(i, n.to_string());
            pessoas.insert(i, acha(n).unwrap_or(n.into()));
        }
    }
    let lim = limites(&lidos, e, &Medida { letra: &letra, pessoas: &tinha });
    let m = Medida { letra: &letra, pessoas: &pessoas };
    let mut r = vec![];
    for (i, d) in &mut lidos {
        soltos(d, &mut |uso, t| match uso {
            Uso::Pessoa | Uso::Nome | Uso::Comparado if s.procura(t) => None,
            Uso::Descricao if e == Ace => acha(t).map(|n| descricao(&m, t, &n)),
            _ => acha(t),
        });
        for l in eventos(d) {
            falas(d, l, e, &m, lim, &acha);
        }
        let b = marshal::grava(d);
        if b != arqs[*i].bytes {
            r.push((arqs[*i].nome.clone(), b));
        }
    }
    r
}
/// A ajuda do VX Ace mostra duas linhas e nao encolhe a letra sozinha. No XP e no VX ela encolhe.
fn descricao(m: &Medida, antes: &str, t: &str) -> String {
    let cabe = (Ace.caixa().0 * 98 / 100).max(m.maior(antes));
    let junta = |l: Vec<String>| l.join("\n");
    let inteira = |l: &[String]| l.len() <= antes.split('\n').count().max(2);
    let l = m.quebra(t, cabe);
    if inteira(&l) {
        return junta(l);
    }
    // letra um tamanho menor: 16 no lugar de 24
    junta(m.quebra(&format!("\\}}{}", t.replace('\n', " ")), cabe))
}
fn falas(d: &mut Dados, onde: usize, e: Edicao, m: &Medida, lim: [i32; 2], acha: &dyn Fn(&str) -> Option<String>) {
    let antes = lista(d, &V::Obj(onde)).to_vec();
    let (mut r, mut i) = (vec![], 0);
    for c in caixas(d, &antes, e) {
        let tinha = c.linhas.join("\n");
        let Some(n) = acha(&tinha) else { continue };
        // linha maior que a caixa: o jogo tem caixa propria ou quebra sozinho
        let cabe = lim[c.rosto as usize].max(m.maior(&tinha));
        let linhas = m.quebra(&no_meio(m, &tinha, &n), cabe);
        // a escolha so estava na mesma caixa se cabia nela
        let embaixo = if c.linhas.len() + c.embaixo <= 4 { c.embaixo } else { 0 };
        let partes = if c.rolando { vec![linhas] } else { divide(linhas, c.linhas.len().max(4), embaixo) };
        r.extend_from_slice(&antes[i..c.de]);
        i = c.ate;
        let abre = antes[c.de].clone();
        let modelo = if e == Xp { None } else { antes.get(c.de + 1).cloned() };
        let mut ja = String::new();
        for mut p in partes {
            if !ja.is_empty() {
                p[0].insert_str(0, &herda(&ja));
            }
            ja += &p.join("\n");
            ja.push('\n');
            let mut p = p.into_iter();
            if e == Xp {
                r.push(com_texto(d, &abre, 101, &p.next().unwrap_or_default()));
            } else {
                r.push(abre.clone());
            }
            for t in p {
                r.push(com_texto(d, modelo.as_ref().unwrap_or(&abre), if c.rolando { 405 } else { 401 }, &t));
            }
        }
    }
    r.extend_from_slice(&antes[i..]);
    d.obj[onde].tipo = Tipo::Lista(r);
}
/// Comando igual a `x`, com outro codigo e outro texto.
fn com_texto(d: &mut Dados, x: &V, codigo: i32, t: &str) -> V {
    let V::Obj(i) = x else { return x.clone() };
    let Tipo::Objeto(tipo, classe, mut campos) = d.obj[*i].tipo.clone() else { return x.clone() };
    let velho = comando(d, x).and_then(|(_, p)| p.first().cloned()).unwrap_or(V::Nil);
    let novo = outro_texto(d, &velho, t);
    let p = d.novo(Tipo::Lista(vec![novo]), None);
    for (n, v) in &mut campos {
        match d.nome(*n) {
            "@code" => *v = V::Int(codigo),
            "@parameters" => *v = p.clone(),
            _ => {}
        }
    }
    d.novo(Tipo::Objeto(tipo, classe, campos), None)
}

#[cfg(test)]
#[path = "rgss_testes.rs"]
pub mod testes;
