//! Poe e tira a traducao do jogo. Tudo que entra fica anotado, para voltar ao original.
use crate::{
    jogo::{x64, Jogo},
    pacote::Pacote,
    rgss,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Notas {
    novos: Vec<String>,
    trocados: Vec<String>,
    pastas: Vec<String>,
    /// Marca do que escrevemos em cada arquivo de dados: se o que esta no disco for outra coisa, o autor atualizou o jogo.
    feitos: BTreeMap<String, Vec<u64>>,
    /// Pacotes em que trocamos uma letra dos nomes.
    pacotes: Vec<String>,
}
pub struct Encaixe<'a> {
    jogo: &'a Jogo,
    dados: PathBuf,
    guarda: PathBuf,
    notas: Notas,
}
type R<T> = Result<T, String>;
/// Copias dos originais e anotacoes moram dentro do jogo: continuam valendo se ele mudar de pasta ou se o programa for trocado.
const COFRE: &str = "_tradutool";
const MARCA: &str = "//TRADUTOOL";
/// O mod URM nao vem com o programa: a pessoa baixa na pagina do autor e mostra o arquivo uma vez.
const URM: &str = "0x52_URM.rpa";
const SEM_URM: &str =
    "O mod URM não vem com o programa. Baixe em 0x52.dev/mods/Universal-Ren-Py-Mod-1000 e mostre aqui o arquivo que termina em .rpa.";
/// Explica o que falta, ou nada se o arquivo do mod ja foi guardado.
pub fn urm_falta(dados: &Path) -> Option<&'static str> {
    (!dados.join(URM).is_file()).then_some(SEM_URM)
}
/// O nome tambem conta: todo jogo de Ren'Py tem arquivos .rpa, e um deles no lugar do mod estragaria os outros jogos.
pub fn urm_guarda(dados: &Path, nome: &str, b: &[u8]) -> R<()> {
    if !b.starts_with(b"RPA-") || !nome.to_lowercase().contains("urm") {
        return Err("Esse arquivo não é o mod URM. O nome dele costuma ser 0x52_URM.rpa.".into());
    }
    fs::create_dir_all(dados).and_then(|_| seguro(&dados.join(URM), b)).map_err(erro("Não consegui guardar o arquivo do mod."))
}
/// O que o BepInEx e o XUnity criam sozinhos ao rodar.
const GERADOS: [&str; 7] = [
    "BepInEx/config/gravydevsupreme.xunity.resourceredirector.cfg",
    "BepInEx/cache",
    "BepInEx/Translation/pt",
    "BepInEx/LogOutput.log",
    "BepInEx/ErrorLog.log",
    "BepInEx/config/BepInEx.cfg",
    "BepInEx/patchers",
];

/// Grava ao lado e troca, para queda de luz nao estragar o que ja existia.
pub fn seguro(p: &Path, b: &[u8]) -> std::io::Result<()> {
    let t = p.with_extension("novo");
    let troca = || fs::write(&t, b).and_then(|_| fs::rename(&t, p));
    let mut r = troca();
    // o antivirus as vezes segura o arquivo por um instante
    for _ in 0..20 {
        if r.is_ok() {
            return r;
        }
        std::thread::sleep(Duration::from_millis(25));
        r = troca();
    }
    if r.is_err() {
        let _ = fs::remove_file(&t);
    }
    r
}
/// Caminho que fica dentro da pasta do jogo. As anotacoes vem junto com o jogo, entao podem ter sido escritas por outro.
pub fn dentro(rel: &str) -> bool {
    Path::new(rel).components().all(|c| matches!(c, std::path::Component::Normal(_)))
}
/// E nenhum pedaco dele e um atalho: por um atalho, gravar ou apagar cairia fora da pasta do jogo.
pub fn direto(pasta: &Path, rel: &str) -> bool {
    let mut p = pasta.to_path_buf();
    dentro(rel)
        && Path::new(rel).components().all(|c| {
            p.push(c);
            !fs::symlink_metadata(&p).is_ok_and(|m| m.is_symlink())
        })
}
pub const DESVIO: &str =
    "Uma pasta deste jogo é um atalho para outro lugar, e o TraduTool só mexe dentro do jogo. Troque o atalho pela pasta e tente de novo.";
/// Numero que identifica um conteudo.
fn marca(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf29ce484222325, |h: u64, x| (h ^ *x as u64).wrapping_mul(0x100000001b3))
}
/// Apaga so as pastas que ficaram vazias, sem entrar em atalho.
fn vazias(p: &Path) {
    if let Ok(d) = fs::read_dir(p) {
        for e in d.flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                vazias(&e.path());
            }
        }
        let _ = fs::remove_dir(p);
    }
}
fn erro<E: std::fmt::Display>(m: &str) -> impl Fn(E) -> String + '_ {
    move |e| format!("{m} ({e})")
}

impl<'a> Encaixe<'a> {
    pub fn abre(jogo: &'a Jogo, dados: &Path) -> R<Self> {
        if !jogo.pasta.is_dir() {
            return Err(
                "Não achei a pasta deste jogo. Se ela está em outro disco, conecte o disco; se mudou de lugar, solte a pasta nova aqui."
                    .into(),
            );
        }
        if !direto(&jogo.pasta, COFRE) {
            return Err(DESVIO.into());
        }
        let guarda = jogo.pasta.join(COFRE);
        let dados = dados.join(&jogo.id);
        fs::create_dir_all(&dados)
            .map_err(erro("Não consigo gravar na pasta do programa. Mova a pasta inteira para Documentos e abra de novo."))?;
        let mut notas = match fs::read(guarda.join("notas.json")) {
            Ok(b) => serde_json::from_slice(&b).map_err(erro("As anotações deste jogo estão estragadas."))?,
            Err(_) => Notas::default(),
        };
        for l in [&mut notas.novos, &mut notas.trocados, &mut notas.pacotes] {
            l.retain(|x| dentro(x));
        }
        notas.feitos.retain(|x, _| dentro(x));
        // parar aqui, sem esquecer a anotacao: as copias dos originais continuam guardadas ate o atalho sair
        let mut todos = notas.novos.iter().chain(&notas.trocados).chain(&notas.pacotes).chain(notas.feitos.keys());
        if !todos.all(|x| direto(&jogo.pasta, x)) {
            return Err(DESVIO.into());
        }
        Ok(Self { jogo, dados, guarda, notas })
    }
    fn anota(&self) -> R<()> {
        fs::create_dir_all(&self.guarda)
            .and_then(|_| seguro(&self.guarda.join("notas.json"), &serde_json::to_vec(&self.notas).unwrap()))
            .map_err(erro("Não consegui anotar as mudanças."))
    }
    /// O arquivo do jogo e a copia dele ficam os dois dentro da pasta do jogo?
    fn livre(&self, rel: &str) -> R<()> {
        let ok = direto(&self.jogo.pasta, rel) && direto(&self.guarda, &format!("original/{rel}"));
        ok.then_some(()).ok_or_else(|| DESVIO.into())
    }
    fn grava(&mut self, rel: &str, b: &[u8]) -> R<()> {
        self.livre(rel)?;
        let alvo = self.jogo.pasta.join(rel);
        let r = rel.to_string();
        if !self.notas.novos.contains(&r) && !self.notas.trocados.contains(&r) {
            if alvo.exists() {
                let c = self.guarda.join("original").join(rel);
                fs::create_dir_all(c.parent().unwrap())
                    .and_then(|_| fs::copy(&alvo, &c))
                    .map_err(erro("Não consegui guardar a cópia do original."))?;
                self.notas.trocados.push(r);
            } else {
                self.notas.novos.push(r);
            }
            self.anota()?;
        }
        if let Some(p) = alvo.parent() {
            fs::create_dir_all(p).map_err(erro("Não consegui gravar no jogo."))?;
        }
        fs::write(&alvo, b).map_err(erro("Não consegui gravar no jogo. Feche o jogo e tente de novo."))
    }
    fn apaga(&mut self, rel: &str) {
        if let Some(i) = self.notas.novos.iter().position(|x| x == rel) {
            if fs::remove_file(self.jogo.pasta.join(rel)).is_ok() || !self.jogo.pasta.join(rel).exists() {
                self.notas.novos.remove(i);
                let _ = self.anota();
            }
        }
    }
    fn zip(&mut self, zip: &Path, quer: impl Fn(&str) -> bool) -> R<()> {
        let b = fs::read(zip).map_err(erro("Falta um arquivo na pasta \"recursos\" do programa."))?;
        let mut z = zip::ZipArchive::new(Cursor::new(b)).map_err(erro("Pacote estragado na pasta \"recursos\"."))?;
        for i in 0..z.len() {
            let mut f = z.by_index(i).map_err(erro("Pacote estragado."))?;
            let Some(n) = f.enclosed_name().map(|x| x.to_string_lossy().replace('\\', "/")) else { continue };
            if f.is_dir() || !quer(&n) {
                continue;
            }
            let mut v = vec![];
            f.read_to_end(&mut v).map_err(erro("Pacote estragado."))?;
            self.grava(&n, &v)?;
        }
        Ok(())
    }

    pub fn poe(&mut self, rec: &Path, porta: u16, textos: &HashMap<String, String>, nomes: &HashMap<String, String>) -> R<()> {
        let j = self.jogo;
        if porta == 0 && !["renpy", "rpgmaker", "rgss"].contains(&j.motor.as_str()) {
            return Err("Outro programa está ocupando o caminho que liga o jogo ao TraduTool. Reinicie o PC e tente de novo.".into());
        }
        let url = format!("http://127.0.0.1:{porta}/{}", j.id);
        match j.motor.as_str() {
            "renpy" => {
                self.grava("game/zz_tradutool.rpy", &fs::read(rec.join("renpy.rpy")).map_err(erro("Falta um arquivo do programa."))?)?;
                self.nota_novo("game/zz_tradutool.rpyc")?;
                self.grava(
                    "game/tradutool.json",
                    &serde_json::to_vec(&serde_json::json!({"textos": textos, "nomes": nomes, "original": j.original, "fonte": j.fonte}))
                        .unwrap(),
                )?;
                if j.urm {
                    let urm = fs::read(self.dados.with_file_name(URM)).map_err(|_| SEM_URM.to_string())?;
                    self.grava("game/0x52_URM.rpa", &urm)?;
                } else {
                    self.apaga("game/0x52_URM.rpa");
                }
            }
            "unity" => {
                if !j.pasta.join("BepInEx/core/BepInEx.dll").exists() && self.notas.pastas.is_empty() {
                    self.notas.pastas.push("BepInEx".into());
                    self.anota()?;
                }
                let nosso = self.notas.pastas.iter().any(|p| p == "BepInEx");
                if nosso {
                    self.zip(&rec.join(if x64(&j.exe) { "bepinex-x64.zip" } else { "bepinex-x86.zip" }), |n| {
                        !n.ends_with(".xml") && n != "changelog.txt"
                    })?;
                }
                // o XUnity guarda o que ja traduziu; sem isto, a correcao de uma fala nunca chegaria ao jogo
                if nosso {
                    let velho = "BepInEx/Translation/pt/Text/_AutoGeneratedTranslations.txt";
                    if direto(&j.pasta, velho) {
                        let _ = fs::remove_file(j.pasta.join(velho));
                    }
                }
                // so o encaixe e o caminho local: nenhum tradutor da internet entra no jogo
                self.zip(&rec.join("xunity.zip"), |n| {
                    n.ends_with(".dll") && (!n.contains("/Translators/") || n.ends_with("/CustomTranslate.dll"))
                })?;
                // o que ja foi traduzido vai pronto, para aparecer sem passar pelo ingles
                self.grava("BepInEx/Translation/pt/Text/TraduTool.txt", crate::unity::lista(textos).as_bytes())?;
                let s = |b: bool| if b { "True" } else { "False" };
                let config = [
                    "[Service]",
                    "Endpoint=CustomTranslate",
                    "FallbackEndpoint=",
                    "[General]",
                    "Language=pt",
                    "FromLanguage=en",
                    "[Files]",
                    "Directory=Translation\\{Lang}\\Text",
                    "OutputFile=Translation\\{Lang}\\Text\\_AutoGeneratedTranslations.txt",
                    "[Behaviour]",
                    "MaxCharactersPerTranslation=2000",
                    "IgnoreWhitespaceInDialogue=False",
                    "UseStaticTranslations=False",
                    "EnableUIResizing=True",
                    &format!("ForceUIResizing={}", s(j.encolher)),
                    if j.fonte { "OverrideFont=Arial" } else { "OverrideFont=" },
                    "OutputUntranslatableText=False",
                    "[Custom]",
                    &format!("Url={url}"),
                ];
                let config = config.join("\r\n") + "\r\n";
                self.grava("BepInEx/config/AutoTranslatorConfig.ini", config.as_bytes())?;
            }
            "godot3" | "godot4" => {
                let g = fs::read_to_string(rec.join(format!("{}.gd", j.motor))).map_err(erro("Falta um arquivo do programa."))?;
                self.grava("tradutool.gd", g.replace("__URL__", &url).as_bytes())?;
                let nosso = self.notas.novos.iter().any(|x| x == "override.cfg");
                let antes = if nosso {
                    String::new()
                } else {
                    fs::read_to_string(self.guarda.join("original/override.cfg"))
                        .or_else(|_| fs::read_to_string(j.pasta.join("override.cfg")))
                        .unwrap_or_default()
                };
                let cam = j.pasta.join("tradutool.gd").to_string_lossy().replace('\\', "/");
                self.grava("override.cfg", format!("{antes}\n[autoload]\n\nTraduTool=\"*{cam}\"\n").as_bytes())?;
            }
            "rpgmaker" => {
                let b = crate::rpg::base(&j.pasta);
                let lista = format!("{b}js/plugins.js");
                let agora = fs::read_to_string(j.pasta.join(&lista)).map_err(erro("Não consegui ler a lista de plugins do jogo."))?;
                // sem a nossa marca, o jogo foi atualizado: a copia guardada ficou velha
                if !agora.contains(MARCA) {
                    self.notas.trocados.retain(|x| *x != lista);
                }
                let de = |m: &HashMap<String, String>| {
                    serde_json::to_string(&m.iter().filter(|(a, b)| a != b).collect::<HashMap<_, _>>())
                        .unwrap()
                        .replace('\u{2028}', "\\u2028")
                        .replace('\u{2029}', "\\u2029")
                };
                let mut t = textos.clone();
                t.extend(nomes.iter().map(|(a, b)| (a.clone(), b.clone())));
                let mut entra = String::new();
                let mut lista_de = |n: &str| {
                    entra.push_str(&format!(
                        "$plugins.push({{\"name\":\"{n}\",\"status\":true,\"description\":\"\",\"parameters\":{{}}}});\n"
                    ))
                };
                if j.aplicado || !j.editor {
                    lista_de("TraduTool");
                    let falta = || "Falta um arquivo do programa.".to_string();
                    let js = fs::read_to_string(rec.join("rpgmaker.js")).map_err(|_| falta())?;
                    let (a, r) = js.split_once("__TEXTOS__").ok_or_else(falta)?;
                    let (m, z) = r.split_once("__APELIDOS__").ok_or_else(falta)?;
                    self.grava(
                        &format!("{b}js/plugins/TraduTool.js"),
                        [a, &de(&t), m, &de(&crate::rpg::apelidos(&j.pasta)), z].concat().as_bytes(),
                    )?;
                }
                if j.editor {
                    lista_de("TraduToolEditor");
                    let js = fs::read(rec.join("rpgmaker-editor.js")).map_err(erro("Falta um arquivo do programa."))?;
                    self.grava(&format!("{b}js/plugins/TraduToolEditor.js"), &js)?;
                }
                self.grava(&lista, format!("{}\n{MARCA}\n{entra}", agora.split(MARCA).next().unwrap().trim_end()).as_bytes())?;
            }
            "rgss" => {
                let mut t = textos.clone();
                t.extend(nomes.iter().map(|(a, b)| (a.clone(), b.clone())));
                let primeira = self.notas.feitos.is_empty();
                if let Err(e) = self.poe_rgss(&t) {
                    if primeira {
                        let _ = self.tira(); // nada pela metade: o jogo fica como estava
                    }
                    return Err(e);
                }
            }
            _ => return Err(j.motivo.clone().unwrap_or("Este jogo ainda não funciona aqui.".into())),
        }
        Ok(())
    }
    /// RPG Maker XP, VX e VX Ace: le os dados como o autor fez, mesmo com a traducao ja no lugar.
    fn dados_rgss(&self) -> R<(rgss::Edicao, Vec<rgss::Arquivo>)> {
        let e = rgss::edicao(&self.jogo.exe).ok_or("Não achei os arquivos deste jogo.")?;
        let solto = |rel: &str| {
            let p = self.jogo.pasta.join(rel);
            let nosso = self.notas.trocados.iter().any(|x| x == rel) && fs::read(&p).is_ok_and(|b| self.nosso(rel, &b));
            if nosso {
                self.guarda.join("original").join(rel)
            } else {
                p
            }
        };
        Ok((e, rgss::arquivos(&self.jogo.exe, e, solto)?))
    }
    pub fn le_rgss(&self) -> R<crate::rpg::Leitura> {
        let (e, arqs) = self.dados_rgss()?;
        Ok(rgss::le(&arqs, e))
    }
    fn nosso(&self, rel: &str, b: &[u8]) -> bool {
        self.notas.feitos.get(rel).is_some_and(|m| m.contains(&marca(b)))
    }
    fn poe_rgss(&mut self, textos: &HashMap<String, String>) -> R<()> {
        let (e, arqs) = self.dados_rgss()?;
        let mut novos = rgss::traduz(&self.jogo.exe, &arqs, e, textos);
        // o que ja foi trocado e agora nao muda mais (correcao desfeita) recebe o original
        for a in arqs.into_iter().filter(|a| self.notas.feitos.contains_key(&a.nome)) {
            if !novos.iter().any(|(n, _)| *n == a.nome) {
                novos.push((a.nome, a.bytes));
            }
        }
        let mut grava = vec![];
        for (rel, b) in &novos {
            self.livre(rel)?;
            let alvo = self.jogo.pasta.join(rel);
            let disco = fs::read(&alvo).ok();
            let nosso = disco.as_ref().is_some_and(|d| self.nosso(rel, d));
            if nosso && disco.as_ref() == Some(b) {
                continue;
            }
            if let Some(d) = disco.as_ref().filter(|_| !nosso) {
                // arquivo do autor: guarda a copia, mesmo que ja houvesse uma de versao anterior
                let c = self.guarda.join("original").join(rel);
                fs::create_dir_all(c.parent().unwrap())
                    .and_then(|_| seguro(&c, d))
                    .map_err(erro("Não consegui guardar a cópia do original."))?;
                self.notas.novos.retain(|x| x != rel);
                self.notas.trocados.retain(|x| x != rel);
                self.notas.trocados.push(rel.clone());
            } else if !nosso && !self.notas.novos.contains(rel) {
                self.notas.novos.push(rel.clone());
            }
            // as duas marcas valem enquanto a troca nao termina
            let antes = disco.filter(|_| nosso).map(|d| marca(&d));
            self.notas.feitos.insert(rel.clone(), antes.into_iter().chain([marca(b)]).collect());
            grava.push((alvo, b));
        }
        let pacote = rgss::pacote(&self.jogo.exe, e);
        let nome = pacote.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if pacote.is_file() && !novos.is_empty() && !self.notas.pacotes.contains(&nome) {
            self.notas.pacotes.push(nome);
        }
        if !novos.is_empty() && !self.jogo.pasta.join("Data").exists() {
            self.notas.pastas.push("Data".into());
        }
        self.anota()?;
        let falha = erro("Não consegui gravar no jogo. Feche o jogo e tente de novo.");
        for (alvo, b) in grava {
            fs::create_dir_all(alvo.parent().unwrap()).and_then(|_| seguro(&alvo, b)).map_err(&falha)?;
        }
        if pacote.is_file() {
            // por ultimo: ate aqui o jogo ainda usa so o que esta no pacote
            let quer = |n: &str| novos.iter().any(|(x, _)| x == n);
            Pacote::abre(&pacote).and_then(|mut p| p.troca(quer)).map_err(&falha)?;
        }
        Ok(())
    }
    fn tira_rgss(&mut self) -> R<()> {
        let falha = erro("Não consegui devolver um arquivo do jogo. Feche o jogo e tente de novo.");
        for p in self.notas.pacotes.iter().map(|p| self.jogo.pasta.join(p)).filter(|p| p.is_file()) {
            match Pacote::abre(&p).and_then(|mut p| p.devolve()) {
                // pacote de outro tipo: o autor trocou, e nele nao mexemos
                Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {}
                r => r.map_err(&falha)?,
            }
        }
        // arquivo que o autor atualizou depois fica como ele deixou
        let feitos = std::mem::take(&mut self.notas.feitos);
        for (rel, marcas) in &feitos {
            let alvo = self.jogo.pasta.join(rel);
            let Ok(b) = fs::read(&alvo) else { continue };
            if !marcas.contains(&marca(&b)) {
                continue;
            }
            if self.notas.novos.contains(rel) {
                fs::remove_file(&alvo).map_err(&falha)?;
            } else {
                let b = fs::read(self.guarda.join("original").join(rel)).map_err(&falha)?;
                seguro(&alvo, &b).map_err(&falha)?;
            }
        }
        let pastas = self.notas.pastas.len();
        self.notas.pastas.retain(|x| x != "Data");
        if self.notas.pastas.len() < pastas {
            let _ = fs::remove_dir(self.jogo.pasta.join("Data")); // so sai se ficou vazia
        }
        self.notas.novos.retain(|x| !feitos.contains_key(x));
        self.notas.trocados.retain(|x| !feitos.contains_key(x));
        Ok(())
    }
    fn nota_novo(&mut self, rel: &str) -> R<()> {
        if !self.jogo.pasta.join(rel).exists() && !self.notas.novos.iter().any(|x| x == rel) {
            self.notas.novos.push(rel.into());
            self.anota()?;
        }
        Ok(())
    }

    pub fn tira(&mut self) -> R<()> {
        self.tira_rgss()?;
        for r in &self.notas.trocados {
            if r.ends_with("js/plugins.js") && fs::read_to_string(self.jogo.pasta.join(r)).is_ok_and(|x| !x.contains(MARCA)) {
                continue;
            }
            fs::copy(self.guarda.join("original").join(r), self.jogo.pasta.join(r))
                .map_err(erro("Não consegui devolver um arquivo do jogo. Feche o jogo e tente de novo."))?;
        }
        for r in &self.notas.novos {
            let p = self.jogo.pasta.join(r);
            if p.exists() {
                fs::remove_file(&p).map_err(erro("Não consegui tirar a tradução. Feche o jogo e tente de novo."))?;
            }
        }
        if !self.notas.pastas.is_empty() {
            // a pasta e nossa, mas o que a pessoa pos nela depois fica
            for g in GERADOS.into_iter().filter(|g| direto(&self.jogo.pasta, g)) {
                let p = self.jogo.pasta.join(g);
                if p.is_file() {
                    let _ = fs::remove_file(p);
                } else if g != "BepInEx/patchers" {
                    let _ = fs::remove_dir_all(p);
                }
            }
            if direto(&self.jogo.pasta, "BepInEx") {
                vazias(&self.jogo.pasta.join("BepInEx"));
            }
        } else {
            // o BepInEx ja era do jogo, mas o tradutor dentro dele e nosso: some tambem o que ele escreveu
            let texto = "BepInEx/Translation/pt/Text";
            let nosso = self.notas.novos.iter().any(|x| x.ends_with("XUnity.AutoTranslator.Plugin.Core.dll"));
            if nosso && direto(&self.jogo.pasta, texto) && direto(&self.jogo.pasta, GERADOS[0]) {
                for e in fs::read_dir(self.jogo.pasta.join(texto)).into_iter().flatten().flatten() {
                    if e.file_name().to_string_lossy().starts_with('_') {
                        let _ = fs::remove_file(e.path());
                    }
                }
                let _ = fs::remove_file(self.jogo.pasta.join(GERADOS[0]));
            }
            for d in ["plugins/XUnity.AutoTranslator", "plugins/XUnity.ResourceRedirector", "core", "Translation"] {
                let d = format!("BepInEx/{d}");
                if direto(&self.jogo.pasta, &d) {
                    vazias(&self.jogo.pasta.join(d));
                }
            }
        }
        self.notas = Notas::default();
        let _ = fs::remove_dir_all(&self.guarda);
        Ok(())
    }

    /// Abre o jogo so para ele mesmo listar as falas; ele fecha antes de mostrar janela.
    pub fn le_renpy(&mut self, rec: &Path) -> R<serde_json::Value> {
        self.grava("game/zz_tradutool.rpy", &fs::read(rec.join("renpy.rpy")).map_err(erro("Falta um arquivo do programa."))?)?;
        self.nota_novo("game/zz_tradutool.rpyc")?;
        let saida = self.dados.join("textos.json");
        let falha = self.dados.join("textos.json.erro");
        let _ = fs::remove_file(&saida);
        let _ = fs::remove_file(&falha);
        let mut p = Command::new(&self.jogo.exe)
            .current_dir(&self.jogo.pasta)
            .env("TRADUTOOL_EXTRAIR", &saida)
            .spawn()
            .map_err(erro("Não consegui abrir o jogo para ler as falas."))?;
        let t = Instant::now();
        while !saida.exists() && !falha.exists() && t.elapsed() < Duration::from_secs(90) {
            if t.elapsed().as_secs() > 3 && matches!(p.try_wait(), Ok(Some(_))) && !saida.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = p.kill();
        let _ = p.wait();
        if !self.jogo.aplicado {
            self.apaga("game/zz_tradutool.rpy");
            self.apaga("game/zz_tradutool.rpyc");
        }
        if let Ok(e) = fs::read_to_string(&falha) {
            return Err(format!("O jogo não deixou ler as falas ({}).", e.trim()));
        }
        serde_json::from_slice(&fs::read(&saida).map_err(|_| "O jogo não deixou ler as falas.".to_string())?)
            .map_err(erro("Não entendi as falas do jogo."))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn jogo(nome: &str, motor: &str) -> (Jogo, PathBuf) {
        let b = std::env::temp_dir().join(format!("tradutool-{nome}"));
        let _ = fs::remove_dir_all(&b);
        let p = b.join("jogo");
        fs::create_dir_all(p.join("game")).unwrap();
        fs::write(p.join("jogo.exe"), b"MZ").unwrap();
        (Jogo { id: "t".into(), pasta: p.clone(), exe: p.join("jogo.exe"), motor: motor.into(), ..Default::default() }, b)
    }
    fn retrato(p: &Path) -> Vec<(String, Vec<u8>)> {
        fn a(b: &Path, p: &Path, v: &mut Vec<(String, Vec<u8>)>) {
            for e in fs::read_dir(p).unwrap().flatten() {
                let e = e.path();
                if e.is_dir() {
                    v.push((e.strip_prefix(b).unwrap().display().to_string(), vec![]));
                    a(b, &e, v)
                } else {
                    v.push((e.strip_prefix(b).unwrap().display().to_string(), fs::read(&e).unwrap()))
                }
            }
        }
        let mut v = vec![];
        a(p, p, &mut v);
        v.sort();
        v
    }
    fn rec() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../recursos")
    }
    fn poe(j: &Jogo, b: &Path) {
        Encaixe::abre(j, &b.join("dados")).unwrap().poe(&rec(), 51733, &HashMap::new(), &HashMap::new()).unwrap()
    }
    fn tira(j: &Jogo, b: &Path) {
        Encaixe::abre(j, &b.join("dados")).unwrap().tira().unwrap()
    }

    fn atalho(de: &Path, para: &Path) {
        let c = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(de).arg(para).stdout(std::process::Stdio::null()).status().unwrap();
        assert!(c.success());
    }
    #[test]
    fn atalho_dentro_do_jogo_nao_leva_para_fora() {
        let (j, b) = jogo("desvio", "unity");
        let fora = b.join("fora");
        fs::create_dir_all(fora.join("vazia")).unwrap();
        fs::write(fora.join("meu.txt"), "meu").unwrap();
        atalho(&j.pasta.join("x"), &fora);
        atalho(&j.pasta.join("BepInEx"), &fora);
        let copia = j.pasta.join(COFRE).join("original/x/meu.txt");
        fs::create_dir_all(copia.parent().unwrap()).unwrap();
        fs::write(&copia, "original").unwrap();
        let notas = |n: &str| fs::write(j.pasta.join(COFRE).join("notas.json"), n).unwrap();
        // quem muda parte do jogo para outro disco e deixa um atalho nao pode perder as copias
        for n in [r#"{"novos":["x/meu.txt"]}"#, r#"{"trocados":["x/meu.txt"]}"#, r#"{"feitos":{"x/meu.txt":[1]}}"#] {
            notas(n);
            assert!(Encaixe::abre(&j, &b.join("dados")).is_err(), "{n}");
            assert_eq!(fs::read_to_string(&copia).unwrap(), "original");
        }
        notas(r#"{"pastas":["BepInEx"]}"#);
        tira(&j, &b);
        assert_eq!(fs::read_to_string(fora.join("meu.txt")).unwrap(), "meu");
        assert!(fora.join("vazia").is_dir());
        let dados = b.join("dados");
        assert!(Encaixe::abre(&j, &dados).unwrap().grava("x/novo.txt", b"n").is_err());
        assert!(!fora.join("novo.txt").exists());
        atalho(&j.pasta.join(COFRE), &fora);
        assert!(Encaixe::abre(&j, &dados).is_err());
    }
    #[test]
    fn godot_devolve_o_override_do_jogo() {
        let (j, b) = jogo("godot", "godot3");
        fs::write(j.pasta.join("override.cfg"), "[display]\nx=1\n").unwrap();
        let antes = retrato(&j.pasta);
        poe(&j, &b);
        poe(&j, &b);
        let c = fs::read_to_string(j.pasta.join("override.cfg")).unwrap();
        assert!(c.contains("x=1") && c.matches("[autoload]").count() == 1, "{c}");
        tira(&j, &b);
        assert_eq!(antes, retrato(&j.pasta));
    }
    #[test]
    fn jogo_que_mudou_de_pasta_ainda_volta_ao_original() {
        let (j, b) = jogo("mudou", "renpy");
        let antes = retrato(&j.pasta);
        poe(&j, &b);
        let nova = b.join("outra");
        fs::rename(&j.pasta, &nova).unwrap();
        let _ = fs::remove_dir_all(b.join("dados"));
        let k = Jogo { id: "u".into(), pasta: nova.clone(), exe: nova.join("jogo.exe"), ..j.clone() };
        poe(&k, &b);
        tira(&k, &b);
        assert_eq!(antes, retrato(&nova));
    }
    #[test]
    fn sem_a_pasta_nao_finge_que_desfez() {
        let (j, b) = jogo("sumiu", "renpy");
        poe(&j, &b);
        fs::rename(&j.pasta, b.join("x")).unwrap();
        assert!(Encaixe::abre(&j, &b.join("dados")).is_err());
        assert!(b.join("x/_tradutool/notas.json").exists());
    }
    #[test]
    fn unity_volta_igual_e_guarda_o_que_veio_depois() {
        let (j, b) = jogo("unity", "unity");
        let antes = retrato(&j.pasta);
        poe(&j, &b);
        assert!(j.pasta.join("winhttp.dll").exists());
        assert!(
            fs::read_dir(j.pasta.join("BepInEx/plugins/XUnity.AutoTranslator/Translators")).unwrap().count() == 1,
            "tradutor online entrou"
        );
        fs::create_dir_all(j.pasta.join("BepInEx/cache")).unwrap();
        fs::write(j.pasta.join("BepInEx/LogOutput.log"), "x").unwrap();
        tira(&j, &b);
        assert_eq!(antes, retrato(&j.pasta));
        poe(&j, &b);
        fs::write(j.pasta.join("BepInEx/plugins/outro.dll"), "d").unwrap();
        tira(&j, &b);
        assert!(j.pasta.join("BepInEx/plugins/outro.dll").exists());
        assert!(!j.pasta.join("winhttp.dll").exists());
    }
    #[test]
    fn unity_que_ja_tinha_bepinex_fica_como_era() {
        let (j, b) = jogo("mod", "unity");
        fs::create_dir_all(j.pasta.join("BepInEx/plugins")).unwrap();
        fs::write(j.pasta.join("BepInEx/plugins/m.dll"), "m").unwrap();
        fs::write(j.pasta.join("winhttp.dll"), "deles").unwrap();
        fs::create_dir_all(j.pasta.join("BepInEx/core")).unwrap();
        fs::write(j.pasta.join("BepInEx/core/BepInEx.dll"), "deles").unwrap();
        fs::create_dir_all(j.pasta.join("BepInEx/config")).unwrap();
        let antes = retrato(&j.pasta);
        poe(&j, &b);
        fs::write(j.pasta.join("BepInEx/Translation/pt/Text/_AutoGeneratedTranslations.txt"), "a=b").unwrap();
        tira(&j, &b);
        assert_eq!(antes, retrato(&j.pasta));
    }
    #[test]
    fn pasta_bepinex_sem_programa_dentro_nao_engana() {
        let (j, b) = jogo("resto", "unity");
        fs::create_dir_all(j.pasta.join("BepInEx/config")).unwrap();
        fs::write(j.pasta.join("BepInEx/config/x.cfg"), "x").unwrap();
        let antes = retrato(&j.pasta);
        poe(&j, &b);
        poe(&j, &b);
        assert!(j.pasta.join("winhttp.dll").exists());
        tira(&j, &b);
        assert_eq!(antes, retrato(&j.pasta));
    }
    #[test]
    fn rpgmaker_entra_no_fim_e_volta_igual() {
        let (j, b) = jogo("rpg", "rpgmaker");
        fs::create_dir_all(j.pasta.join("www/js/plugins")).unwrap();
        fs::create_dir_all(j.pasta.join("www/data")).unwrap();
        fs::write(j.pasta.join("www/data/System.json"), "{}").unwrap();
        let l = j.pasta.join("www/js/plugins.js");
        fs::write(&l, "var $plugins =\n[];\n").unwrap();
        let antes = retrato(&j.pasta);
        poe(&j, &b);
        poe(&j, &b);
        let c = fs::read_to_string(&l).unwrap();
        assert!(c.starts_with("var $plugins =\n[];") && c.matches("$plugins.push").count() == 1, "{c}");
        assert!(!fs::read_to_string(j.pasta.join("www/js/plugins/TraduTool.js")).unwrap().contains("__TEXTOS__"));
        tira(&j, &b);
        assert_eq!(antes, retrato(&j.pasta));
        poe(&j, &b);
        fs::write(&l, "var $plugins = [1];").unwrap();
        poe(&j, &b);
        assert!(fs::read_to_string(&l).unwrap().contains("[1]"));
        tira(&j, &b);
        assert_eq!(fs::read_to_string(&l).unwrap(), "var $plugins = [1];");
        poe(&j, &b);
        fs::write(&l, "var $plugins = [2];").unwrap();
        tira(&j, &b);
        assert_eq!(fs::read_to_string(&l).unwrap(), "var $plugins = [2];");
    }
    #[test]
    fn editor_entra_sem_traducao_e_junto_com_ela_e_volta_igual() {
        let (mut j, b) = jogo("rpg-editor", "rpgmaker");
        fs::create_dir_all(j.pasta.join("js/plugins")).unwrap();
        fs::create_dir_all(j.pasta.join("save")).unwrap();
        fs::write(j.pasta.join("save/file1.rmmzsave"), "save").unwrap();
        let l = j.pasta.join("js/plugins.js");
        fs::write(&l, "var $plugins =\n[];\n").unwrap();
        let antes = retrato(&j.pasta);
        let nomes = |l: &Path| fs::read_to_string(l).unwrap().matches("$plugins.push").count();
        j.editor = true;
        poe(&j, &b);
        assert!(!j.pasta.join("js/plugins/TraduTool.js").exists(), "jogo sem traducao recebe so o editor");
        assert_eq!(nomes(&l), 1);
        crate::editor::Ponte::default().liga(&j, 51733).unwrap();
        j.aplicado = true;
        poe(&j, &b);
        assert!(j.pasta.join("js/plugins/TraduTool.js").exists() && j.pasta.join("js/plugins/TraduToolEditor.js").exists());
        assert_eq!(nomes(&l), 2);
        tira(&j, &b);
        assert_eq!(antes, retrato(&j.pasta));
    }
    /// Jogo de RPG Maker XP ou VX Ace, com os dados no pacote ou soltos.
    fn antigo(nome: &str, e: rgss::Edicao, no_pacote: bool) -> (Jogo, PathBuf) {
        let (j, b) = jogo(nome, "rgss");
        let (n, v) = if e == rgss::Edicao::Ace { (3, 3) } else { (1, 1) };
        fs::write(j.pasta.join("jogo.ini"), format!("[Game]\r\nLibrary=RGSS{n}01.dll\r\n")).unwrap();
        let arqs = rgss::testes::jogo(e, vec![]);
        if no_pacote {
            let nomes: Vec<_> = arqs.iter().map(|a| a.nome.replace('/', "\\")).collect();
            let l: Vec<_> = nomes.iter().zip(&arqs).map(|(n, a)| (n.as_str(), &a.bytes[..])).collect();
            fs::write(rgss::pacote(&j.exe, e), crate::pacote::testes::monta(v, &l)).unwrap();
        } else {
            fs::create_dir_all(j.pasta.join("Data")).unwrap();
            arqs.iter().for_each(|a| fs::write(j.pasta.join(&a.nome), &a.bytes).unwrap());
        }
        (j, b)
    }
    fn poe_textos(j: &Jogo, b: &Path, t: &[(&str, &str)]) {
        let t = t.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        Encaixe::abre(j, &b.join("dados")).unwrap().poe(&rec(), 0, &t, &HashMap::new()).unwrap();
    }
    fn falas(j: &Jogo, b: &Path) -> Vec<String> {
        Encaixe::abre(j, &b.join("dados")).unwrap().le_rgss().unwrap().falas
    }
    #[test]
    fn rpgmaker_antigo_entra_e_volta_igual() {
        for (n, e, no_pacote) in [
            ("xp-p", rgss::Edicao::Xp, true),
            ("xp-s", rgss::Edicao::Xp, false),
            ("ace-p", rgss::Edicao::Ace, true),
            ("ace-s", rgss::Edicao::Ace, false),
        ] {
            let (j, b) = antigo(n, e, no_pacote);
            let (antes, lidas) = (retrato(&j.pasta), falas(&j, &b));
            assert!(lidas.iter().any(|x| x == "Small Potion"));
            poe_textos(&j, &b, &[("Small Potion", "Poção"), ("Fire", "Fogo")]);
            let primeira = retrato(&j.pasta);
            poe_textos(&j, &b, &[("Small Potion", "Poção"), ("Fire", "Fogo")]);
            assert!(primeira == retrato(&j.pasta), "{n}: aplicar de novo nao muda nada");
            let item = format!("Data/Items.{}", if e == rgss::Edicao::Ace { "rvdata2" } else { "rxdata" });
            assert!(String::from_utf8_lossy(&fs::read(j.pasta.join(&item)).unwrap()).contains("Poção"));
            assert_eq!(falas(&j, &b), lidas, "{n}: le sempre o original");
            // correcao desfeita: o arquivo que nao muda mais volta ao que era
            poe_textos(&j, &b, &[("Fire", "Fogo")]);
            assert!(!String::from_utf8_lossy(&fs::read(j.pasta.join(&item)).unwrap()).contains("Poção"));
            tira(&j, &b);
            assert!(antes == retrato(&j.pasta), "{n}: voltou diferente");
        }
    }
    #[test]
    fn rpgmaker_antigo_atualizado_pelo_autor_nao_recebe_o_velho() {
        let (j, b) = antigo("xp-novo", rgss::Edicao::Xp, false);
        let novo = rgss::testes::dados(rgss::testes::N::L(vec![]), rgss::Edicao::Xp);
        poe_textos(&j, &b, &[("Small Potion", "Poção")]);
        let item = j.pasta.join("Data/Items.rxdata");
        fs::write(&item, &novo).unwrap();
        poe_textos(&j, &b, &[("Small Potion", "Poção"), ("Fire", "Fogo")]);
        tira(&j, &b);
        assert!(fs::read(&item).unwrap() == novo);
        let (j, b) = antigo("xp-pnovo", rgss::Edicao::Xp, true);
        poe_textos(&j, &b, &[("Small Potion", "Poção")]);
        // o pacote novo chega inteiro, sem a nossa troca
        let p = rgss::pacote(&j.exe, rgss::Edicao::Xp);
        let (k, _) = antigo("xp-pnovo2", rgss::Edicao::Xp, true);
        fs::copy(rgss::pacote(&k.exe, rgss::Edicao::Xp), &p).unwrap();
        let limpo = fs::read(&p).unwrap();
        poe_textos(&j, &b, &[("Small Potion", "Poção")]);
        assert!(fs::read(&p).unwrap() != limpo);
        tira(&j, &b);
        assert!(fs::read(&p).unwrap() == limpo && !j.pasta.join("Data").exists());
    }
    #[test]
    fn jogo_aberto_segurando_o_pacote_avisa() {
        use std::os::windows::fs::OpenOptionsExt;
        let (j, b) = antigo("xp-preso", rgss::Edicao::Xp, true);
        let antes = retrato(&j.pasta);
        let preso = fs::OpenOptions::new().read(true).share_mode(1).open(rgss::pacote(&j.exe, rgss::Edicao::Xp)).unwrap();
        let t = HashMap::from([("Fire".to_string(), "Fogo".to_string())]);
        assert!(Encaixe::abre(&j, &b.join("dados"))
            .unwrap()
            .poe(&rec(), 0, &t, &HashMap::new())
            .is_err_and(|e| e.contains("Feche o jogo")));
        assert!(antes == retrato(&j.pasta), "falhou na primeira vez: nada pode ficar pela metade");
        drop(preso);
        tira(&j, &b);
        assert!(antes == retrato(&j.pasta));
    }
    #[test]
    fn falha_ao_gravar_nao_deixa_resto() {
        let (j, _) = jogo("resto-novo", "rgss");
        let p = j.pasta.join("fixo.txt");
        fs::create_dir_all(&p).unwrap(); // uma pasta com esse nome: a troca sempre falha
        let antes = retrato(&j.pasta);
        assert!(seguro(&p, b"x").is_err());
        assert!(antes == retrato(&j.pasta));
    }
    #[test]
    fn pasta_data_vazia_do_autor_continua_la() {
        let (j, b) = antigo("xp-vazia", rgss::Edicao::Xp, true);
        fs::create_dir_all(j.pasta.join("Data")).unwrap();
        let antes = retrato(&j.pasta);
        poe_textos(&j, &b, &[("Fire", "Fogo")]);
        poe_textos(&j, &b, &[("Fire", "Chama")]);
        tira(&j, &b);
        assert!(antes == retrato(&j.pasta));
    }
    #[test]
    fn anotacao_que_aponta_para_fora_do_jogo_e_ignorada() {
        let (j, b) = jogo("fora", "rgss");
        let fora = b.join("de-fora.txt");
        fs::write(&fora, "meu").unwrap();
        let cofre = j.pasta.join(COFRE);
        fs::create_dir_all(cofre.join("original")).unwrap();
        let m = marca(b"meu");
        let ruins = [fora.to_string_lossy().replace('\\', "/"), "../de-fora.txt".to_string(), "game/../../de-fora.txt".to_string()];
        for r in ruins {
            let n = serde_json::json!({"novos": [r], "trocados": [], "pastas": [], "feitos": {r.clone(): [m]}, "pacotes": [r]});
            fs::create_dir_all(&cofre).unwrap();
            fs::write(cofre.join("notas.json"), n.to_string()).unwrap();
            tira(&j, &b);
            assert!(fora.exists(), "apagou {r}");
        }
    }
    #[test]
    fn anotacao_de_versao_antiga_ainda_abre() {
        let n: Notas = serde_json::from_str(r#"{"novos":["a"],"trocados":[],"pastas":[]}"#).unwrap();
        assert!(n.novos == ["a"] && n.feitos.is_empty());
    }
    #[test]
    fn urm_que_ja_estava_la_nao_e_apagado() {
        let (mut j, b) = jogo("urm", "renpy");
        urm_guarda(&b.join("dados"), "0x52_URM.rpa", b"RPA-3.0 baixado").unwrap();
        fs::write(j.pasta.join("game/0x52_URM.rpa"), "deles").unwrap();
        let antes = retrato(&j.pasta);
        j.urm = true;
        poe(&j, &b);
        assert_eq!(fs::read(j.pasta.join("game/0x52_URM.rpa")).unwrap(), b"RPA-3.0 baixado");
        j.urm = false;
        poe(&j, &b);
        tira(&j, &b);
        assert_eq!(antes, retrato(&j.pasta));
    }
    #[test]
    fn urm_sem_o_arquivo_explica_em_vez_de_quebrar() {
        let (mut j, b) = jogo("urm-falta", "renpy");
        j.urm = true;
        let e = Encaixe::abre(&j, &b.join("dados")).unwrap().poe(&rec(), 51733, &HashMap::new(), &HashMap::new());
        assert!(e.unwrap_err().contains("0x52.dev"));
        assert!(urm_guarda(&b.join("dados"), "0x52_URM.rpa", b"<html>pagina de erro</html>").is_err());
        assert!(urm_guarda(&b.join("dados"), "archive.rpa", b"RPA-3.0 de um jogo").is_err());
        assert!(!b.join("dados/0x52_URM.rpa").exists());
    }
}
