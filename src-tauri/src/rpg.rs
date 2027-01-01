//! Le as falas do RPG Maker MV e MZ direto dos arquivos do jogo, sem abri-lo.
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    path::Path,
};

#[derive(Default)]
pub struct Leitura {
    pub falas: Vec<String>,
    pub nomes: Vec<String>,
    pub idiomas: Vec<String>,
    pub marcas: Vec<String>,
    vistos: HashSet<String>,
}
impl Leitura {
    pub fn poe(&mut self, s: &str) {
        if s.chars().filter(|c| c.is_alphabetic()).take(2).count() == 2 && s.len() < 8000 && self.vistos.insert(s.into()) {
            self.falas.push(s.into());
        }
    }
    /// Tira as que nao passam no filtro e deixa que voltem a entrar por outro caminho.
    fn filtra(&mut self, f: impl Fn(&str) -> bool) {
        self.falas.retain(|t| f(t));
        self.vistos = self.falas.iter().cloned().collect();
    }
    pub fn nome(&mut self, s: &str) {
        let s = s.trim();
        if s.chars().count() > 1 && s.len() < 60 && !s.contains(['\\', '{', '<']) && !self.nomes.iter().any(|x| x == s) {
            self.nomes.push(s.into());
        }
    }
}
/// Onde ficam data e js: na raiz (MZ) ou em www (MV).
pub fn base(p: &Path) -> &'static str {
    if p.join("www/data/System.json").exists() {
        "www/"
    } else {
        ""
    }
}
fn texto(p: &Path) -> Option<String> {
    fs::read(p).ok().map(|b| String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string())
}
fn json(p: &Path) -> Option<Value> {
    serde_json::from_str(&texto(p)?).ok()
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

/// Parece coisa para o jogador ler, e nao nome de arquivo, codigo ou caminho.
pub fn legivel(s: &str) -> bool {
    let t = s.trim();
    let n = t.chars().count();
    if !(2..=4000).contains(&n) {
        return false;
    }
    let letras = t.chars().filter(|c| c.is_alphabetic()).count();
    if letras < 2 || letras * 10 < n * 5 {
        return false;
    }
    if ["://", "=>", "();", "function", "==", "&&", "||", "</", "\\u", ".png", ".ogg", ".js"].iter().any(|x| t.contains(x))
        && !t.contains("==> ")
    {
        return false;
    }
    if t.contains(char::is_whitespace) {
        return !t.starts_with(['/', '#', '$', '.']);
    }
    if t.chars().any(|c| c as u32 > 0x2e80) {
        return true;
    }
    let mut c = t.chars();
    c.next().is_some_and(|x| x.is_uppercase())
        && t.chars().all(|c| c.is_alphabetic() || "!?.,:'’…-".contains(c))
        && (c.all(|x| !x.is_uppercase()) || t.chars().all(|x| !x.is_lowercase()))
}
/// Textos entre aspas dentro de um script.
fn aspas(js: &str, l: &mut Leitura) {
    let c: Vec<char> = js.chars().collect();
    let mut i = 0;
    while i < c.len() {
        if !matches!(c[i], '"' | '\'' | '`') {
            i += 1;
            continue;
        }
        let (q, mut t) = (c[i], String::new());
        i += 1;
        while i < c.len() && c[i] != q {
            if c[i] == '\\' && i + 1 < c.len() {
                i += 1;
                match c[i] {
                    'n' => t.push('\n'),
                    '\\' => t.push('\\'),
                    x => t.push(x),
                }
            } else {
                t.push(c[i]);
            }
            i += 1;
        }
        i += 1;
        if legivel(&t) {
            l.poe(&t);
        }
    }
}
fn eventos(v: &[Value], l: &mut Leitura) {
    let cod = |i: usize| v.get(i).and_then(|x| x["code"].as_i64()).unwrap_or(-1);
    let mut i = 0;
    while i < v.len() {
        let p = &v[i]["parameters"];
        match cod(i) {
            101 => l.nome(s(&p[4])),
            c @ (401 | 405) => {
                let mut t = vec![s(&p[0])];
                while cod(i + 1) == c {
                    i += 1;
                    t.push(s(&v[i]["parameters"][0]));
                }
                l.poe(&t.join("\n"));
                if t.len() > 4 {
                    for x in t {
                        l.poe(x);
                    }
                }
            }
            102 => {
                for x in p[0].as_array().into_iter().flatten() {
                    l.poe(s(x));
                }
            }
            320 | 324 | 325 => l.poe(s(&p[1])),
            122 if p[3].as_i64() == Some(4) => aspas(s(&p[4]), l),
            355 => {
                let mut t = s(&p[0]).to_string();
                while cod(i + 1) == 655 {
                    i += 1;
                    t.push('\n');
                    t += s(&v[i]["parameters"][0]);
                }
                aspas(&t, l);
            }
            357 => parametros("", &p[3], l),
            _ => {}
        }
        i += 1;
    }
}
fn anda(v: &Value, l: &mut Leitura) {
    match v {
        Value::Array(a) => {
            if a.iter().any(|x| x["code"].is_i64() && x["parameters"].is_array()) {
                eventos(a, l);
            } else {
                for x in a {
                    anda(x, l);
                }
            }
        }
        Value::Object(o) => {
            for x in o.values() {
                anda(x, l);
            }
        }
        _ => {}
    }
}
/// Opcoes de plugin: listas dentro de texto dentro de listas. Sobrar texto aqui nao faz mal, porque so troca o que aparece igual na tela.
fn parametros(chave: &str, v: &Value, l: &mut Leitura) {
    match v {
        Value::Array(a) => {
            for x in a {
                parametros(chave, x, l);
            }
        }
        Value::Object(o) => {
            for (k, x) in o {
                parametros(k, x, l);
            }
        }
        Value::String(t) => {
            let k = chave.to_lowercase();
            if k.contains(":func") || k.ends_with("js") || k.contains(":eval") || k.starts_with("break") {
                return;
            }
            if k.starts_with("match") && t.len() < 40 {
                l.marcas.push(t.clone());
                return;
            }
            if t.starts_with(['[', '{', '"']) {
                if let Ok(x) = serde_json::from_str::<Value>(t) {
                    return parametros(chave, &x, l);
                }
            }
            let vista = ["text", "name", "label", "title", "help", "desc", "message", "vocab", "term", "caption", "command"]
                .iter()
                .any(|x| k.contains(x));
            if legivel(t) && (vista || t.split_whitespace().count() > 2) {
                l.poe(t);
            }
        }
        _ => {}
    }
}
/// Plugins ligados, na ordem do jogo.
fn plugins(p: &Path) -> Vec<Value> {
    let t = texto(&p.join("js/plugins.js")).unwrap_or_default();
    let (Some(a), Some(b)) = (t.find('['), t.split("//TRADUTOOL").next().and_then(|x| x.rfind(']'))) else { return vec![] };
    serde_json::from_str::<Vec<Value>>(t.get(a..=b).unwrap_or(""))
        .unwrap_or_default()
        .into_iter()
        .filter(|x| x["status"].as_bool() == Some(true))
        .collect()
}

pub fn csv(t: &str) -> Vec<Vec<String>> {
    let cab = t.lines().next().unwrap_or("");
    let sep = [',', ';', '\t'].into_iter().max_by_key(|c| cab.matches(*c).count()).unwrap();
    let (mut r, mut l, mut c, mut q) = (vec![], vec![], String::new(), false);
    let mut i = t.chars().peekable();
    while let Some(x) = i.next() {
        match x {
            '"' if q && i.peek() == Some(&'"') => {
                c.push('"');
                i.next();
            }
            '"' => q = !q,
            x if x == sep && !q => l.push(std::mem::take(&mut c)),
            '\r' if !q => {}
            '\n' if !q => {
                l.push(std::mem::take(&mut c));
                r.push(std::mem::take(&mut l));
            }
            x => c.push(x),
        }
    }
    if !c.is_empty() || !l.is_empty() {
        l.push(c);
        r.push(l);
    }
    r
}
fn textos_de(v: &Value, pre: &str, m: &mut BTreeMap<String, String>) {
    match v {
        Value::String(t) => {
            m.entry(pre.into()).or_insert(t.clone());
        }
        Value::Object(o) => {
            for (k, x) in o {
                textos_de(x, &if pre.is_empty() { k.clone() } else { format!("{pre}.{k}") }, m);
            }
        }
        Value::Array(a) => {
            for (k, x) in a.iter().enumerate() {
                textos_de(x, &format!("{pre}.{k}"), m);
            }
        }
        _ => {}
    }
}
/// Qual idioma do jogo ler: ingles se estiver quase completo; senao o mais completo que o tradutor entende.
fn escolhe(t: &[(String, usize)]) -> Option<usize> {
    let teto = t.iter().map(|x| x.1).max()?;
    let sabe = |x: &str, l: &str| {
        let x = x.to_lowercase();
        x == l || x.starts_with(&format!("{l}-")) || x.starts_with(&format!("{l}_"))
    };
    let bom = |l: &str| {
        t.iter().position(|x| {
            (sabe(&x.0, l)
                || x.0.eq_ignore_ascii_case(match l {
                    "en" => "english",
                    "es" => "spanish",
                    _ => "japanese",
                }))
                && x.1 * 10 >= teto * 7
        })
    };
    bom("en").or_else(|| bom("es")).or_else(|| bom("ja")).or_else(|| t.iter().position(|x| x.1 == teto))
}
fn completos(t: &[(String, usize)]) -> Vec<String> {
    let teto = t.iter().map(|x| x.1).max().unwrap_or(0);
    t.iter().filter(|x| x.1 * 2 >= teto && x.1 > 0).map(|x| x.0.clone()).collect()
}
/// Arquivos de idioma do plugin DKTools: chave -> fala.
fn dktools(p: &Path, pl: &[Value]) -> Option<(BTreeMap<String, String>, Vec<String>)> {
    let q = pl.iter().find(|x| x["name"] == "DKTools_Localization")?;
    let onde = q["parameters"]["Localization Folder"].as_str().unwrap_or("locales/");
    let onde = onde.trim_start_matches("./");
    // caminho de rede ou de fora do jogo faria o Windows ir aonde o autor do jogo mandar
    if !crate::encaixe::dentro(onde) {
        return None;
    }
    let d = p.join(onde);
    let mut v: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for e in fs::read_dir(d).ok()?.flatten().map(|e| e.path()) {
        let n = e.file_stem()?.to_string_lossy().into_owned();
        let l: Vec<_> = if e.is_dir() { fs::read_dir(&e).ok()?.flatten().map(|x| x.path()).collect() } else { vec![e] };
        for f in l.iter().filter(|f| f.extension().is_some_and(|x| x == "json")) {
            if let Some(j) = json(f) {
                textos_de(&j, "", v.entry(n.clone()).or_default());
            }
        }
    }
    let t: Vec<_> = v.iter().map(|(k, x)| (k.clone(), x.len())).collect();
    let i = escolhe(&t)?;
    Some((v.remove(&t[i].0)?, completos(&t)))
}
/// Tabela do plugin Hendrix: fala original -> fala no idioma escolhido.
fn hendrix(p: &Path, pl: &[Value]) -> Option<(HashMap<String, String>, Vec<String>)> {
    pl.iter().find(|x| x["name"] == "Hendrix_Localization")?;
    let t = csv(&texto(&p.join("game_messages.csv")).or_else(|| texto(&p.join("../game_messages.csv")))?);
    let cab = t.first()?;
    let o = cab.iter().position(|x| x == "Original")?;
    let cols: Vec<usize> = (o + 1..cab.len()).collect();
    let n: Vec<_> = cols
        .iter()
        .map(|c| (cab[*c].trim().to_string(), t[1..].iter().filter(|l| l.get(*c).is_some_and(|x| !x.trim().is_empty())).count()))
        .collect();
    let c = cols[escolhe(&n)?];
    Some((
        t[1..]
            .iter()
            .filter_map(|l| Some((l.get(o)?.clone(), l.get(c)?.clone())))
            .filter(|(a, b)| !a.is_empty() && !b.trim().is_empty())
            .collect(),
        completos(&n),
    ))
}
pub fn apelidos(pasta: &Path) -> HashMap<String, String> {
    let p = pasta.join(base(pasta));
    hendrix(&p, &plugins(&p)).map(|x| x.0).unwrap_or_default().into_iter().filter(|(a, b)| a != b).collect()
}

pub fn le(pasta: &Path) -> Result<Leitura, String> {
    let p = pasta.join(base(pasta));
    let mut l = Leitura::default();
    let pl = plugins(&p);
    let d = |n: &str| json(&p.join("data").join(n)).unwrap_or(Value::Null);
    let mut arq: Vec<_> = fs::read_dir(p.join("data"))
        .map_err(|e| format!("Não consegui ler as falas do jogo. ({e})"))?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".json"))
        .collect();
    arq.sort();
    let sis = d("System.json");
    if sis.is_null() {
        return Err("Os dados deste jogo estão trancados pelo autor; não consigo ler as falas.".into());
    }
    for (n, campos) in [
        ("Actors", &["name", "nickname", "profile"][..]),
        ("Classes", &["name"]),
        ("Skills", &["name", "description", "message1", "message2"]),
        ("Items", &["name", "description"]),
        ("Weapons", &["name", "description"]),
        ("Armors", &["name", "description"]),
        ("Enemies", &["name"]),
        ("States", &["name", "message1", "message2", "message3", "message4"]),
    ] {
        for x in d(&format!("{n}.json")).as_array().into_iter().flatten() {
            for c in campos {
                let t = s(&x[*c]);
                if n == "Actors" && *c == "name" {
                    l.nome(t);
                }
                l.poe(t);
            }
        }
    }
    for k in ["elements", "skillTypes", "weaponTypes", "armorTypes", "equipTypes"] {
        for x in sis[k].as_array().into_iter().flatten() {
            l.poe(s(x));
        }
    }
    let mut m = BTreeMap::new();
    textos_de(&sis["terms"], "", &mut m);
    for x in m.values() {
        l.poe(x);
    }
    for n in arq.iter().filter(|n| *n == "CommonEvents.json" || *n == "Troops.json" || n.starts_with("Map") && *n != "MapInfos.json") {
        let v = d(n);
        l.poe(s(&v["displayName"]));
        anda(&v, &mut l);
    }
    for x in &pl {
        if x["name"] != "TraduTool" {
            parametros("", &x["parameters"], &mut l);
        }
    }
    l.marcas.sort();
    l.marcas.dedup();

    if let Some((m, ids)) = dktools(&p, &pl) {
        // aqui os dados so tem a chave ("{fala_10}"); a fala esta no arquivo do idioma
        let acha = |t: &str| -> Option<String> { m.get(t.trim().strip_prefix('{')?.strip_suffix('}')?).cloned() };
        for x in d("Actors.json").as_array().into_iter().flatten() {
            if let Some(n) = acha(s(&x["name"])) {
                l.nome(&n);
            }
        }
        let chave = |t: &str| t.split('{').skip(1).any(|x| x.split('}').next().is_some_and(|k| m.contains_key(k)));
        l.filtra(|t| !chave(t));
        for t in m.values() {
            l.poe(t);
        }
        l.idiomas = ids;
    }
    if let Some((m, ids)) = hendrix(&p, &pl) {
        l.filtra(|t| !m.contains_key(t));
        for t in m.values() {
            l.poe(t);
        }
        l.idiomas = ids;
    }
    Ok(l)
}

#[cfg(test)]
mod testes {
    use super::*;
    fn jogo(n: &str, js: &str, arqs: &[(&str, &str)]) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("tradutool-rpg-{n}"));
        let _ = fs::remove_dir_all(&p);
        let base = [
            ("data/System.json", r#"{"terms":{"basic":["Level",null],"messages":{"emerge":"%1 emerged!"}},"elements":["","Fire"]}"#),
            ("js/plugins.js", js),
        ];
        for (a, t) in base.iter().chain(arqs) {
            let f = p.join("www").join(a);
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, t).unwrap();
        }
        p
    }
    #[test]
    fn junta_as_linhas_e_pega_escolhas_nomes_e_scripts() {
        let p = jogo(
            "mv",
            "var $plugins =\n[];",
            &[(
                "data/Map001.json",
                r#"{"displayName":"Old Town","events":[null,{"pages":[{"list":[{"code":101,"parameters":["",0,0,2,"Ann"]},{"code":401,"parameters":["Hello,"]},{"code":401,"parameters":["friend."]},{"code":102,"parameters":[["Yes","No"],1]},{"code":355,"parameters":["$gameMessage.add('A cold wind.');"]},{"code":655,"parameters":["play('Wind_01.ogg')"]},{"code":0,"parameters":[]}]}]}]}"#,
            )],
        );
        let l = le(&p).unwrap();
        for x in ["Hello,\nfriend.", "Yes", "No", "A cold wind.", "Old Town", "Level", "%1 emerged!", "Fire"] {
            assert!(l.falas.iter().any(|y| y == x), "{x} {:?}", l.falas);
        }
        assert_eq!(l.nomes, ["Ann"]);
        assert!(!l.falas.iter().any(|x| x.contains("ogg")));
    }
    #[test]
    fn idioma_fora_da_pasta_do_jogo_nao_e_lido() {
        let fora = std::env::temp_dir().join("tradutool-rpg-longe");
        fs::create_dir_all(fora.join("en")).unwrap();
        fs::write(fora.join("en/a.json"), r#"{"k":"Outside text"}"#).unwrap();
        let cheio = fora.to_string_lossy().replace('\\', "/");
        for (onde, acha) in [("../../tradutool-rpg-longe", false), (cheio.as_str(), false), ("./locales/", true)] {
            let js = format!(r#"[{{"name":"DKTools_Localization","status":true,"parameters":{{"Localization Folder":"{onde}"}}}}]"#);
            let pl: Vec<Value> = serde_json::from_str(&js).unwrap();
            let p = jogo("fora", "", &[("locales/en/a.json", r#"{"k":"Inside text"}"#)]);
            assert_eq!(dktools(&p.join("www"), &pl).is_some(), acha, "{onde}");
        }
    }
    #[test]
    fn arquivo_de_idioma_dktools() {
        let p = jogo(
            "dk",
            r#"var $plugins = [{"name":"DKTools_Localization","status":true,"parameters":{"Localization Folder":"locales/"}},{"name":"VisuMZ","status":true,"parameters":{"TextMacros:arraystruct":"[\"{\\\"Match:str\\\":\\\"cor1\\\",\\\"TextStr:str\\\":\\\"x\\\"}\"]"}}];"#,
            &[
                ("data/Actors.json", r#"[null,{"name":"{n1}"}]"#),
                ("data/Map001.json", r#"{"events":[{"pages":[{"list":[{"code":401,"parameters":["\\SE[1]{f1}"]}]}]}]}"#),
                ("locales/en/main.json", r#"{"f1":"Hi"}"#),
                ("locales/es/main.json", r#"{"f1":"Hola a todos","n1":"Ana","g":{"a":"Vete ya"}}"#),
            ],
        );
        let l = le(&p).unwrap();
        assert!(l.falas.contains(&"Hola a todos".into()) && l.falas.contains(&"Vete ya".into()));
        assert!(!l.falas.iter().any(|x| x.contains("{f1}")));
        assert_eq!((l.nomes, l.marcas, l.idiomas), (vec!["Ana".into()], vec!["cor1".into()], vec!["es".to_string()]));
    }
    #[test]
    fn tabela_hendrix_le_o_ingles_e_liga_ao_original() {
        let p = jogo(
            "hx",
            r#"var $plugins = [{"name":"Hendrix_Localization","status":true,"parameters":{}}];"#,
            &[
                ("data/Map001.json", r#"{"events":[{"pages":[{"list":[{"code":401,"parameters":["뭐라고?"]}]}]}]}"#),
                ("game_messages.csv", "\u{feff}Change,Excluded,Original,ko,en,ptbr\n,,뭐라고?,뭐라고?,\"What, now?\",\"O quê, agora?\"\n"),
            ],
        );
        let l = le(&p).unwrap();
        assert!(l.falas.contains(&"What, now?".into()) && !l.falas.contains(&"뭐라고?".into()));
        assert!(l.idiomas.contains(&"ptbr".into()));
        assert_eq!(apelidos(&p)["뭐라고?"], "What, now?");
    }
    #[test]
    fn traducao_igual_ao_original_nao_some() {
        let p = jogo(
            "ig",
            r#"var $plugins = [{"name":"Hendrix_Localization","status":true,"parameters":{}}];"#,
            &[
                ("data/Map001.json", r#"{"events":[{"pages":[{"list":[{"code":401,"parameters":["Hello there."]}]}]}]}"#),
                ("game_messages.csv", "Excluded,Original,en\n,Hello there.,Hello there.\n"),
            ],
        );
        assert!(le(&p).unwrap().falas.contains(&"Hello there.".into()));
    }
    #[test]
    fn lista_de_plugins_cortada_nao_derruba() {
        let p = jogo("ct", "// ] antigo\nvar $plugins = [\n", &[]);
        assert!(le(&p).is_ok());
    }
    #[test]
    fn dados_trancados_avisam() {
        let p = jogo("tr", "", &[]);
        fs::write(p.join("www/data/System.json"), "xxx").unwrap();
        assert!(le(&p).is_err());
    }
}
