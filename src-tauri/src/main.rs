#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! TraduTool: tudo acontece neste PC. O unico endereco aberto e 127.0.0.1, para o jogo falar com o programa.
mod busca;
mod camada;
mod capa;
mod editor;
mod encaixe;
mod jogo;
mod letras;
mod marshal;
mod pacote;
mod rgss;
mod rpg;
mod tela;
mod unity;
use encaixe::Encaixe;
use jogo::Jogo;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Mutex,
    },
    time::Duration,
};
use tauri::{ipc::Response, AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct Textos {
    t: HashMap<String, String>,
    manuais: Vec<String>,
    nomes: HashMap<String, String>,
    fontes: Vec<String>,
    marcas: Option<Vec<String>>,
}
struct App {
    dados: PathBuf,
    rec: PathBuf,
    porta: u16,
    jogos: Mutex<Vec<Jogo>>,
    textos: Mutex<HashMap<String, Textos>>,
    espera: Mutex<HashMap<u64, mpsc::Sender<String>>>,
    n: AtomicU64,
    ponte: editor::Ponte,
    busca: Mutex<Option<busca::Busca>>,
    busca_vez: AtomicU64,
    leitura: tela::Leitura,
}
type R<T> = Result<T, String>;

fn grava(p: &Path, v: &impl Serialize) -> R<()> {
    encaixe::seguro(p, &serde_json::to_vec(v).map_err(|e| e.to_string())?)
        .map_err(|e| format!("Não consigo gravar na pasta do programa. Mova a pasta inteira para Documentos e abra de novo. ({e})"))
}
impl App {
    fn jogo(&self, id: &str) -> R<Jogo> {
        self.jogos.lock().unwrap().iter().find(|j| j.id == id).cloned().ok_or("Esse jogo não está mais na lista.".into())
    }
    fn muda(&self, j: Jogo) -> R<Jogo> {
        let mut l = self.jogos.lock().unwrap();
        match l.iter_mut().find(|x| x.id == j.id) {
            Some(x) => *x = j.clone(),
            None => l.insert(0, j.clone()),
        }
        grava(&self.dados.join("jogos.json"), &*l)?;
        Ok(j)
    }
    fn com<T>(&self, id: &str, f: impl FnOnce(&mut Textos) -> T) -> T {
        let mut m = self.textos.lock().unwrap();
        f(m.entry(id.into()).or_insert_with(|| {
            let p = self.dados.join(format!("{id}.json"));
            match fs::read(&p) {
                Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|_| {
                    let _ = fs::rename(&p, p.with_extension("estragado"));
                    Textos::default()
                }),
                Err(_) => Textos::default(),
            }
        }))
    }
    fn salva(&self, id: &str) -> R<()> {
        if self.jogo(id).is_err() {
            return Ok(());
        }
        let t = self.com(id, |t| t.clone());
        grava(&self.dados.join(format!("{id}.json")), &t)
    }
    fn encaixa(&self, j: &Jogo) -> R<()> {
        let t = self.com(&j.id, |t| t.clone());
        Encaixe::abre(j, &self.dados)?.poe(&self.rec, self.porta, &t.t, &t.nomes)
    }
}

/// Apaga tudo o que o programa guardou de um jogo: traducoes, nomes, correcoes, capa e listas.
fn limpa(dados: &Path, quais: impl Fn(&str) -> bool) {
    for e in fs::read_dir(dados).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        let id = n.split('.').next().unwrap_or("");
        if id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit()) && quais(id) {
            let _ = if e.path().is_dir() { fs::remove_dir_all(e.path()) } else { fs::remove_file(e.path()) };
        }
    }
}

/// A lista de jogos. Se o arquivo estiver estragado, guarda uma copia antes de comecar outra;
/// se estiver preso, avisa em vez de abrir vazia.
fn lista(dados: &Path) -> R<Vec<Jogo>> {
    let p = dados.join("jogos.json");
    let mut n = 0;
    loop {
        match fs::read(&p) {
            Ok(b) => {
                return Ok(serde_json::from_slice(&b).unwrap_or_else(|_| {
                    let _ = fs::copy(&p, dados.join("jogos.estragado"));
                    vec![]
                }))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
            Err(_) if n < 40 => {
                n += 1;
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return Err(format!("Não consegui ler a sua lista de jogos. Espere um pouco e abra de novo. ({e})")),
        }
    }
}
/// Termina de apagar o que ficou preso quando um jogo foi tirado. So mexe no que a pessoa mandou tirar.
fn pendentes(dados: &Path, jogos: &[Jogo]) {
    let p = dados.join("apagar.json");
    let Some(l) = fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Vec<String>>(&b).ok()) else { return };
    limpa(dados, |id| l.iter().any(|x| x == id) && !jogos.iter().any(|j| j.id == id));
    let resta: Vec<_> = l
        .into_iter()
        .filter(|id| !jogos.iter().any(|j| j.id == *id) && (dados.join(id).exists() || dados.join(format!("{id}.json")).exists()))
        .collect();
    let _ = if resta.is_empty() { fs::remove_file(&p) } else { fs::write(&p, serde_json::to_vec(&resta).unwrap()) };
}

/// "10.0.26100". O Windows 11 tambem comeca com 10.0; o que muda e o ultimo numero, de 22000 para cima.
fn windows_versao() -> String {
    #[repr(C)]
    struct V {
        tam: u32,
        n: [u32; 4],
        pacote: [u16; 128],
    }
    #[link(name = "ntdll")]
    extern "system" {
        fn RtlGetVersion(v: *mut V) -> i32;
    }
    let mut v = V { tam: std::mem::size_of::<V>() as u32, n: [0; 4], pacote: [0; 128] };
    unsafe { RtlGetVersion(&mut v) };
    format!("{}.{}.{}", v.n[0], v.n[1], v.n[2])
}

/// Memoria do PC em GB.
fn memoria() -> f64 {
    #[repr(C)]
    struct M {
        tam: u32,
        carga: u32,
        n: [u64; 7],
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(m: *mut M) -> i32;
    }
    let mut m = M { tam: std::mem::size_of::<M>() as u32, carga: 0, n: [0; 7] };
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        8.0
    } else {
        m.n[0] as f64 / 1073741824.0
    }
}
#[derive(Serialize)]
struct Inicio {
    jogos: Vec<Jogo>,
    memoria: f64,
    nucleos: usize,
    processos: usize,
}
#[tauri::command]
fn comeco(a: State<App>) -> Inicio {
    let c: serde_json::Value = fs::read(a.dados.join("opcoes.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    Inicio {
        jogos: a.jogos.lock().unwrap().clone(),
        memoria: memoria(),
        nucleos: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2),
        processos: c["processos"].as_u64().unwrap_or(0) as usize,
    }
}
#[tauri::command]
fn opcoes(a: State<App>, processos: usize) -> R<()> {
    grava(&a.dados.join("opcoes.json"), &serde_json::json!({ "processos": processos }))
}
#[tauri::command]
fn adicionar(a: State<App>, caminho: PathBuf) -> R<Jogo> {
    let j = jogo::reconhece(&caminho)?;
    if let Ok(v) = a.jogo(&j.id) {
        return Ok(v);
    }
    let igual = a.jogos.lock().unwrap().iter().find(|x| jogo::mesmo(x, &j)).cloned();
    match igual {
        Some(v) => Ok(v),
        None => a.muda(j),
    }
}
#[tauri::command]
async fn escolher(app: AppHandle) -> R<Option<Jogo>> {
    match rfd::AsyncFileDialog::new().set_title("Escolha a pasta do jogo").pick_folder().await {
        Some(p) => adicionar(app.state(), p.path().into()).map(Some),
        None => Ok(None),
    }
}
#[derive(Serialize)]
struct Varios {
    jogos: Vec<Jogo>,
    novos: usize,
    fora: usize,
}
/// Adiciona de uma vez os jogos de dentro de uma pasta.
#[tauri::command]
async fn escolher_varios(app: AppHandle) -> R<Option<Varios>> {
    let Some(p) = rfd::AsyncFileDialog::new().set_title("Escolha a pasta onde ficam os seus jogos").pick_folder().await else {
        return Ok(None);
    };
    demora(app, move |a| {
        let (achados, fora) = jogo::reconhece_varios(p.path());
        let mut novos = 0;
        for j in achados {
            let ja = a.jogos.lock().unwrap().iter().any(|x| x.id == j.id || jogo::mesmo(x, &j));
            if !ja {
                a.muda(j)?;
                novos += 1;
            }
        }
        let jogos = a.jogos.lock().unwrap().clone();
        Ok(Some(Varios { jogos, novos, fora }))
    })
    .await
}
/// O que falta para usar o mod URM, ou nada.
#[tauri::command]
fn urm_falta(a: State<App>) -> Option<&'static str> {
    encaixe::urm_falta(&a.dados)
}
#[tauri::command]
async fn urm_escolhe(app: AppHandle) -> R<bool> {
    let dialogo = rfd::AsyncFileDialog::new().set_title("Mostre o arquivo do mod URM").add_filter("Mod do Ren'Py", &["rpa"]);
    let Some(p) = dialogo.pick_file().await else { return Ok(false) };
    encaixe::urm_guarda(&app.state::<App>().dados, &p.file_name(), &p.read().await).map(|_| true)
}

/// Le as falas do jogo. No Godot nao precisa: traduz enquanto se joga.
#[tauri::command]
async fn ler(app: AppHandle, id: String) -> R<Vec<String>> {
    let a = app.state::<App>();
    let mut j = a.jogo(&id)?;
    if j.motor == "unity" {
        let f = unity::le(&j.exe).falas;
        a.com(&id, |t| t.fontes = f.clone());
        return Ok(f);
    }
    if j.motor == "rpgmaker" || j.motor == "rgss" {
        let l = if j.motor == "rgss" { Encaixe::abre(&j, &a.dados)?.le_rgss()? } else { rpg::le(&j.pasta)? };
        if l.falas.is_empty() {
            return Err("Não achei falas para traduzir nesse jogo.".into());
        }
        a.com(&id, |t| {
            for n in l.nomes {
                t.nomes.entry(n.clone()).or_insert(n);
            }
            t.fontes = l.falas.clone();
            t.marcas = Some(l.marcas);
        });
        j = a.jogo(&id)?;
        j.idiomas = l.idiomas;
        a.muda(j)?;
        return Ok(l.falas);
    }
    if j.motor != "renpy" {
        return Ok(vec![]);
    }
    let v = Encaixe::abre(&j, &a.dados)?.le_renpy(&a.rec)?;
    let lista = |k: &str| -> Vec<String> {
        v[k].as_array().map(|x| x.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default()
    };
    let mut vistos = std::collections::HashSet::new();
    let f: Vec<String> = lista("falas").into_iter().chain(lista("telas")).filter(|s| vistos.insert(s.clone())).collect();
    if f.is_empty() {
        return Err("Não achei falas para traduzir nesse jogo.".into());
    }
    a.com(&id, |t| {
        for n in lista("nomes") {
            t.nomes.entry(n.clone()).or_insert(n);
        }
        t.fontes = f.clone();
    });
    j = a.jogo(&id)?;
    j.idiomas = lista("idiomas");
    a.muda(j)?;
    Ok(f)
}
#[tauri::command]
fn textos(a: State<App>, id: String) -> Textos {
    a.com(&id, |t| t.clone())
}
#[tauri::command]
fn guardar(a: State<App>, id: String, pares: Vec<(String, String)>, salvar: bool) -> R<()> {
    a.jogo(&id)?;
    a.com(&id, |t| {
        for (o, p) in pares {
            if !t.manuais.contains(&o) {
                t.t.insert(o, p);
            }
        }
    });
    if salvar {
        a.salva(&id)?;
    }
    Ok(())
}
#[tauri::command]
fn aplicar(a: State<App>, id: String, total: usize) -> R<Jogo> {
    let mut j = a.jogo(&id)?;
    a.salva(&id)?;
    j.aplicado = true;
    a.encaixa(&j)?;
    j.feitas = a.com(&id, |t| t.t.len());
    j.total = total.max(j.feitas);
    a.muda(j)
}
#[tauri::command]
fn opcao(a: State<App>, id: String, chave: String, valor: serde_json::Value) -> R<Jogo> {
    let mut j = a.jogo(&id)?;
    let b = valor.as_bool().unwrap_or(false);
    match chave.as_str() {
        "original" => j.original = b,
        "fonte" => j.fonte = b,
        "encolher" => j.encolher = b,
        "urm" => j.urm = b,
        "tela" => j.tela = b,
        "de" => j.de = valor.as_str().unwrap_or("auto").into(),
        _ => return Err("Opção desconhecida.".into()),
    }
    if chave == "de" {
        a.leitura.lingua(&j.de);
    }
    if j.aplicado && chave != "tela" || chave == "urm" {
        a.encaixa(&j)?;
    }
    a.muda(j)
}
#[tauri::command]
fn corrigir(a: State<App>, id: String, original: String, nova: String) -> R<()> {
    a.com(&id, |t| {
        t.t.insert(original.clone(), nova);
        if !t.manuais.contains(&original) {
            t.manuais.push(original);
        }
    });
    a.salva(&id)?;
    let j = a.jogo(&id)?;
    if j.aplicado {
        a.encaixa(&j)?;
    }
    Ok(())
}
/// Troca os nomes e devolve as falas que precisam ser refeitas.
#[tauri::command]
fn nomes(a: State<App>, id: String, nomes: HashMap<String, String>) -> R<Vec<String>> {
    let r = a.com(&id, |t| {
        let m: Vec<String> = nomes.iter().filter(|(k, v)| t.nomes.get(*k) != Some(v)).map(|(k, _)| k.clone()).collect();
        t.nomes = nomes;
        let f: Vec<String> = t.t.keys().filter(|o| m.iter().any(|n| o.contains(n.as_str())) && !t.manuais.contains(o)).cloned().collect();
        for o in &f {
            t.t.remove(o);
        }
        f
    });
    a.salva(&id)?;
    let j = a.jogo(&id)?;
    if j.aplicado {
        a.encaixa(&j)?;
    }
    Ok(r)
}
#[tauri::command]
fn jogar(a: State<App>, id: String) -> R<Jogo> {
    let mut j = a.jogo(&id)?;
    if j.aplicado || j.editor {
        a.encaixa(&j)?;
    }
    if j.editor {
        a.ponte.liga(&j, a.porta)?;
    }
    Command::new(&j.exe).current_dir(&j.pasta).spawn().map_err(|e| format!("Não consegui abrir o jogo. ({e})"))?;
    let agora = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    j.ultimo = agora.map(|d| d.as_millis() as u64).unwrap_or_default();
    a.muda(j)
}
#[tauri::command]
fn favorito(a: State<App>, id: String, valor: bool) -> R<Jogo> {
    let mut j = a.jogo(&id)?;
    j.favorito = valor;
    a.muda(j)
}
#[tauri::command]
fn restaurar(a: State<App>, id: String) -> R<Jogo> {
    let mut j = a.jogo(&id)?;
    Encaixe::abre(&j, &a.dados)?.tira()?;
    a.ponte.desliga(&id);
    j.aplicado = false;
    j.urm = false;
    j.editor = false;
    a.muda(j)
}
/// Devolve true se a pasta do jogo nao foi achada, e por isso nada foi desfeito dentro dela.
#[tauri::command]
fn tirar(a: State<App>, id: String) -> R<bool> {
    let j = a.jogo(&id)?;
    let sumiu = (j.aplicado || j.urm || j.editor) && !j.pasta.exists();
    if j.pasta.exists() {
        Encaixe::abre(&j, &a.dados)?.tira()?;
    }
    a.ponte.desliga(&id);
    let mut l = a.jogos.lock().unwrap();
    l.retain(|x| x.id != id);
    grava(&a.dados.join("jogos.json"), &*l)?;
    a.textos.lock().unwrap().remove(&id);
    let p = a.dados.join("apagar.json");
    let mut v: Vec<String> = fs::read(&p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    v.push(id);
    let _ = grava(&p, &v);
    pendentes(&a.dados, &l);
    Ok(sumiu)
}

/// Poe o editor no jogo. Vale a partir da proxima vez que o jogo abrir.
#[tauri::command]
fn editor_abre(a: State<App>, id: String) -> R<Jogo> {
    let mut j = a.jogo(&id)?;
    if j.motor != "rpgmaker" || j.motivo.is_some() {
        return Err("Ainda não dá para editar este jogo.".into());
    }
    if a.porta == 0 {
        return Err("Outro programa está ocupando o caminho que liga o jogo ao TraduTool. Reinicie o PC e tente de novo.".into());
    }
    j.editor = true;
    a.encaixa(&j)?;
    a.ponte.liga(&j, a.porta)?;
    a.muda(j)
}
/// O que o jogo tem agora na aba pedida. `aberto` diz se ele respondeu.
#[tauri::command]
async fn editor_ve(app: AppHandle, id: String, aba: String) -> R<serde_json::Value> {
    let a = app.state::<App>();
    let r = a.ponte.pede(&id, serde_json::json!({ "op": "ver", "aba": aba }), Duration::from_secs(4));
    let copia = editor::copia_feita(&a.dados, &id);
    let aberto = r.is_some();
    // aberto sem responder: carregando, ou aberto antes de o editor entrar nele
    let rodando = aberto || busca::aberto(&a.jogo(&id)?);
    Ok(serde_json::json!({ "aberto": aberto, "rodando": rodando, "copia": copia, "jogo": r }))
}
/// Muda um valor. Antes da primeira mudanca, copia os saves; se a copia falhar, nada muda.
#[tauri::command]
async fn editor_muda(app: AppHandle, id: String, mut pedido: serde_json::Value, sem_copia: bool) -> R<serde_json::Value> {
    let a = app.state::<App>();
    let j = a.jogo(&id)?;
    let pede = |p| a.ponte.pede(&id, p, Duration::from_secs(4));
    let ve = pede(serde_json::json!({ "op": "estado" })).ok_or("O jogo não respondeu. Nada foi mudado.")?;
    if ve["fase"] != "jogo" {
        return Err("Comece ou carregue um jogo primeiro.".into());
    }
    editor::copia_saves(&j, &a.dados, ve["saves"].as_str().unwrap_or(""), sem_copia)?;
    pedido["op"] = "muda".into();
    let r = pede(pedido).ok_or("O jogo não confirmou a mudança. Confira o valor quando ele voltar a responder.")?;
    match r["erro"].as_str() {
        Some(e) => Err(e.into()),
        None => Ok(r["valor"].clone()),
    }
}
#[tauri::command]
fn editor_volta(a: State<App>, id: String) -> R<()> {
    let j = a.jogo(&id)?;
    if a.ponte.aberto(&id) || busca::aberto(&j) {
        return Err("Feche o jogo antes de voltar aos saves guardados.".into());
    }
    editor::volta_saves(&j, &a.dados)
}
#[tauri::command]
fn editor_trocados(a: State<App>, id: String) -> bool {
    editor::tem_trocados(&a.dados, &id)
}

/// Se o jogo esta aberto e em quantos lugares a busca parou. Durante uma procura, nao espera por ela.
#[tauri::command]
async fn busca_estado(app: AppHandle, id: String) -> R<serde_json::Value> {
    let a = app.state::<App>();
    let aberto = busca::aberto(&a.jogo(&id)?);
    let quantos = match a.busca.try_lock() {
        Ok(b) => b.as_ref().filter(|b| b.e_de(&id)).map(|b| b.quantos()),
        Err(_) => None,
    };
    Ok(serde_json::json!({ "aberto": aberto, "quantos": quantos }))
}
/// Primeira procura, ou estreita a que ja existe. Devolve em quantos lugares o valor esta.
#[tauri::command]
async fn busca_procura(app: AppHandle, id: String, valor: String) -> R<usize> {
    let a = app.state::<App>();
    let j = a.jogo(&id)?;
    if !["unity", "rgss", "godot3", "godot4"].contains(&j.motor.as_str()) {
        return Err("Ainda não dá para editar este jogo.".into());
    }
    let minha = a.busca_vez.load(Ordering::SeqCst);
    demora(app.clone(), move |a| {
        let mut b = a.busca.lock().unwrap();
        if b.as_ref().is_some_and(|b| b.e_de(&id) && b.quantos() > 0) {
            b.as_mut().unwrap().estreita(&valor)?;
        } else {
            *b = None; // solta a memoria da busca velha antes da nova
            *b = Some(busca::Busca::comeca(&j, &valor, &|| a.busca_vez.load(Ordering::SeqCst) == minha)?);
        }
        Ok(b.as_ref().unwrap().quantos())
    })
    .await
}
/// Roda fora das linhas que atendem a tela, para uma procura longa nao parar os outros botoes.
async fn demora<T: Send + 'static>(app: AppHandle, f: impl FnOnce(&App) -> R<T> + Send + 'static) -> R<T> {
    tauri::async_runtime::spawn_blocking(move || f(&app.state::<App>())).await.map_err(|e| e.to_string())?
}
#[tauri::command]
async fn busca_muda(app: AppHandle, id: String, valor: String) -> R<usize> {
    demora(app, move |a| {
        let mut b = a.busca.lock().unwrap();
        b.as_mut().filter(|b| b.e_de(&id)).ok_or("Procure o valor primeiro.")?.muda(&valor)
    })
    .await
}
#[tauri::command]
async fn busca_zera(app: AppHandle) -> R<()> {
    app.state::<App>().busca_vez.fetch_add(1, Ordering::SeqCst); // para a procura que estiver rodando
    demora(app, |a| {
        *a.busca.lock().unwrap() = None;
        Ok(())
    })
    .await
}
/// Comeca a ler a janela do jogo. O que ele le chega na tela principal pelo evento "tela".
#[tauri::command]
async fn tela_liga(app: AppHandle, id: String) -> R<()> {
    let a = app.state::<App>();
    let j = a.jogo(&id)?;
    let h = app.clone();
    a.leitura.liga(&j, move |aviso| {
        let _ = h.emit("tela", aviso);
    })
}
/// Poe o portugues por cima do jogo. `vez` e a da leitura: resposta atrasada de outra leitura nao aparece.
#[tauri::command]
fn tela_mostra(a: State<App>, vez: u64, blocos: Vec<camada::Bloco>) {
    a.leitura.mostra(vez, blocos);
}
#[tauri::command]
fn tela_para(a: State<App>) {
    a.leitura.para();
}
#[tauri::command]
fn capa(a: State<App>, id: String) -> Response {
    Response::new(fs::read(a.dados.join(&id).join("capa.jpg")).unwrap_or_default())
}
/// De onde tirar a capa: "arte" (arquivos do jogo), "icone" ou "foto" (a janela do jogo aberto).
#[tauri::command]
async fn imagem(app: AppHandle, id: String, tipo: String) -> R<Response> {
    let j = app.state::<App>().jogo(&id)?;
    Ok(Response::new(
        match tipo.as_str() {
            "arte" => capa::arte(&j),
            "desenho" => capa::desenho(&j),
            "icone" => capa::icone(&j.exe),
            _ => capa::foto(&j),
        }
        .unwrap_or_default(),
    ))
}
#[tauri::command]
async fn escolher_capa() -> R<Response> {
    Ok(Response::new(
        match rfd::AsyncFileDialog::new()
            .set_title("Escolha a imagem da capa")
            .add_filter("Imagens", &["png", "jpg", "jpeg", "webp", "gif", "bmp"])
            .pick_file()
            .await
        {
            Some(p) => p.read().await,
            None => vec![],
        },
    ))
}
#[tauri::command]
fn guardar_capa(a: State<App>, id: String, tipo: String, dados: Vec<u8>) -> R<Jogo> {
    let mut j = a.jogo(&id)?;
    let p = a.dados.join(&id);
    fs::create_dir_all(&p)
        .and_then(|_| encaixe::seguro(&p.join("capa.jpg"), &dados))
        .map_err(|e| format!("Não consegui guardar a capa. ({e})"))?;
    j.capa = tipo;
    a.muda(j)
}
#[tauri::command]
fn pasta(a: State<App>, id: String) -> R<()> {
    Command::new("explorer.exe").arg(a.jogo(&id)?.pasta).spawn().map(|_| ()).map_err(|e| e.to_string())
}
#[tauri::command]
fn licencas(a: State<App>) -> R<()> {
    let p = a.rec.with_file_name("licencas");
    if !p.is_dir() {
        return Err("A pasta \"licencas\" não está ao lado do programa.".into());
    }
    Command::new("explorer.exe").arg(p).spawn().map(|_| ()).map_err(|e| e.to_string())
}
/// Dados do PC para o relatorio de erro. O nome do usuario vai so para ser apagado do texto.
#[tauri::command]
fn pc() -> serde_json::Value {
    serde_json::json!({
        "versao": env!("CARGO_PKG_VERSION"),
        "windows": windows_versao(),
        "navegador": tauri::webview_version().unwrap_or_default(),
        "usuario": std::env::var("USERNAME").unwrap_or_default(),
    })
}
#[tauri::command]
fn modelo(a: State<App>, par: String, peca: String) -> R<Response> {
    if !["enpt", "jaen", "esen"].contains(&par.as_str()) || !["model", "lex", "vocab"].contains(&peca.as_str()) {
        return Err("Modelo desconhecido.".into());
    }
    let falta = || "Faltam os arquivos do tradutor na pasta \"recursos\".".to_string();
    let p = fs::read_dir(a.rec.join("modelos").join(par))
        .map_err(|_| falta())?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&peca)))
        .ok_or_else(falta)?;
    fs::read(p).map(Response::new).map_err(|_| falta())
}
#[tauri::command]
fn responder(a: State<App>, n: u64, texto: String) {
    if let Some(s) = a.espera.lock().unwrap().remove(&n) {
        let _ = s.send(texto);
    }
}

fn decodifica(s: &str) -> String {
    let b = s.as_bytes();
    let (mut v, mut i) = (vec![], 0);
    while i < b.len() {
        match b[i] {
            b'+' => v.push(b' '),
            b'%' if i + 2 < b.len() => match u8::from_str_radix(&s[i + 1..i + 3], 16) {
                Ok(x) => {
                    v.push(x);
                    i += 2;
                }
                _ => v.push(b'%'),
            },
            c => v.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&v).into_owned()
}
/// O jogo aberto pergunta o que fazer. Fica numa linha propria: ele espera alguns segundos por resposta.
fn atende_editor(app: &AppHandle, mut q: tiny_http::Request, chave: Option<String>) {
    let id = q.url().trim_start_matches('/').trim_end_matches("/editor").to_string();
    let Some(k) = chave.filter(|k| app.state::<App>().ponte.confere(&id, k)) else {
        let _ = q.respond(tiny_http::Response::empty(403));
        return;
    };
    let app = app.clone();
    std::thread::spawn(move || {
        let mut corpo = String::new();
        let lido = std::io::Read::take(q.as_reader(), 16 << 20).read_to_string(&mut corpo).is_ok();
        let r = if lido { app.state::<App>().ponte.atende(&id, &k, &corpo) } else { None };
        let _ = match r {
            Some(t) => q.respond(tiny_http::Response::from_string(t)),
            None => q.respond(tiny_http::Response::empty(403)),
        };
    });
}
/// O endereco pedido e o deste PC? Um site pode apontar o nome dele para ca ("127.0.0.1.exemplo.com").
fn daqui(host: &str) -> bool {
    let (nome, porta) = host.split_once(':').unwrap_or((host, "0"));
    nome == "127.0.0.1" && porta.parse::<u16>().is_ok()
}
/// So o jogo fala aqui: pagina aberta no navegador se entrega por um destes cabecalhos.
fn recusa(cab: impl Fn(&'static str) -> Option<String>) -> bool {
    cab("Origin").is_some() || cab("Sec-Fetch-Site").is_some() || !daqui(&cab("Host").unwrap_or_default())
}
fn atende(app: &AppHandle, q: tiny_http::Request) {
    let cab = |n: &'static str| q.headers().iter().find(|h| h.field.equiv(n)).map(|h| h.value.as_str().to_string());
    if recusa(cab) {
        let _ = q.respond(tiny_http::Response::empty(403));
        return;
    }
    if q.url().ends_with("/editor") {
        let k = cab("X-TraduTool-Chave");
        return atende_editor(app, q, k);
    }
    let u = q.url().to_string();
    let (c, p) = u.split_once('?').unwrap_or((&u, ""));
    let id = c.trim_matches('/').to_string();
    let texto = p.split('&').find_map(|x| x.strip_prefix("text=")).map(decodifica).unwrap_or_default();
    let a = app.state::<App>();
    let nega = |q: tiny_http::Request, c: u16| {
        let _ = q.respond(tiny_http::Response::empty(c));
    };
    if texto.is_empty() || texto.len() > 20000 || a.jogo(&id).is_err() {
        return nega(q, 404);
    }
    let r = match a.com(&id, |t| t.t.get(&texto).cloned()) {
        Some(r) => {
            let _ = app.emit("visto", serde_json::json!({ "id": id, "o": texto, "p": r }));
            r
        }
        None => {
            let n = a.n.fetch_add(1, Ordering::Relaxed);
            let (tx, rx) = mpsc::channel();
            a.espera.lock().unwrap().insert(n, tx);
            let _ = app.emit("pedido", serde_json::json!({ "n": n, "id": id, "texto": texto }));
            let r = rx.recv_timeout(Duration::from_secs(30));
            a.espera.lock().unwrap().remove(&n);
            match r {
                Ok(r) if !r.is_empty() && a.jogo(&id).is_ok() => {
                    a.com(&id, |t| t.t.insert(texto.clone(), r.clone()));
                    r
                }
                _ => return nega(q, 503),
            }
        }
    };
    let h = tiny_http::Header::from_bytes("Content-Type", "text/plain; charset=utf-8").unwrap();
    let _ = q.respond(tiny_http::Response::from_string(r).with_header(h));
}

/// Navegador embutido: sem rede propria, e sem dormir quando o jogo cobre a janela.
const NAVEGADOR: [&str; 9] = [
    "--disable-background-networking",
    "--disable-component-update",
    "--disable-domain-reliability",
    "--disable-sync",
    "--no-pings",
    "--disable-background-timer-throttling",
    "--disable-renderer-backgrounding",
    "--disable-backgrounding-occluded-windows",
    "--disable-features=msSmartScreenProtection,msWebOOUI,msPdfOOUI,CalculateNativeWinOcclusion",
];

fn main() {
    let base = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
    let dados = base.join("dados");
    let _ = fs::create_dir_all(&dados);
    // uma janela so: duas gravariam por cima uma da outra
    use std::os::windows::fs::OpenOptionsExt;
    let trava = fs::OpenOptions::new().write(true).create(true).truncate(false).share_mode(0).open(dados.join("aberto"));
    if trava.as_ref().is_err_and(|e| e.raw_os_error() == Some(32)) {
        rfd::MessageDialog::new().set_title("TraduTool").set_description("O TraduTool já está aberto.").show();
        return;
    }
    let srv = (51733..51753).find_map(|p| tiny_http::Server::http(("127.0.0.1", p)).ok().map(|s| (p, s)));
    let lidos = match lista(&dados) {
        Ok(l) => l,
        Err(e) => {
            rfd::MessageDialog::new().set_title("TraduTool").set_description(e).show();
            return;
        }
    };
    let mut jogos = lidos;
    pendentes(&dados, &jogos);
    // o que nao funcionava numa versao pode funcionar nesta
    jogos.iter_mut().for_each(jogo::atualiza);
    let app = App {
        rec: base.join("recursos"),
        porta: srv.as_ref().map(|s| s.0).unwrap_or(0),
        jogos: Mutex::new(jogos),
        textos: Default::default(),
        espera: Default::default(),
        n: AtomicU64::new(1),
        ponte: Default::default(),
        busca: Default::default(),
        busca_vez: Default::default(),
        leitura: Default::default(),
        dados: dados.clone(),
    };
    tauri::Builder::default()
        .manage(app)
        .invoke_handler(tauri::generate_handler![
            comeco,
            pc,
            licencas,
            opcoes,
            adicionar,
            escolher,
            escolher_varios,
            urm_falta,
            urm_escolhe,
            ler,
            textos,
            guardar,
            aplicar,
            opcao,
            corrigir,
            nomes,
            jogar,
            favorito,
            restaurar,
            tirar,
            capa,
            imagem,
            escolher_capa,
            guardar_capa,
            pasta,
            modelo,
            responder,
            editor_abre,
            editor_ve,
            editor_muda,
            editor_volta,
            editor_trocados,
            busca_estado,
            busca_procura,
            busca_muda,
            busca_zera,
            tela_liga,
            tela_mostra,
            tela_para
        ])
        .setup(move |app| {
            // sem servicos de fundo do navegador, e sem dormir quando o jogo cobre a janela
            // tela pequena ou com letra aumentada: a janela nasce cabendo
            let (lw, la) = match app.primary_monitor() {
                Ok(Some(m)) => {
                    let (area, escala) = (m.work_area().size, m.scale_factor());
                    (area.width as f64 / escala, area.height as f64 / escala)
                }
                _ => (1200.0, 720.0),
            };
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("TraduTool")
                .inner_size(lw.min(1200.0), la.min(720.0))
                .min_inner_size(lw.min(960.0), la.min(600.0))
                .background_color(tauri::window::Color(14, 15, 20, 255))
                .decorations(false)
                .center()
                .data_directory(dados.join("janela"))
                .additional_browser_args(&NAVEGADOR.join(" "))
                .build()?;
            if let Some((_, s)) = srv {
                let s = std::sync::Arc::new(s);
                for _ in 0..4 {
                    let (s, h) = (s.clone(), app.handle().clone());
                    std::thread::spawn(move || {
                        while let Ok(q) = s.recv() {
                            atende(&h, q)
                        }
                    });
                }
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::Destroyed = e {
                let a = w.state::<App>();
                let ids: Vec<String> = a.textos.lock().unwrap().keys().cloned().collect();
                for id in ids {
                    if a.jogo(&id).is_ok() {
                        let _ = a.salva(&id);
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("o TraduTool não abriu");
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn so_atende_o_endereco_deste_pc() {
        for h in ["127.0.0.1", "127.0.0.1:51733"] {
            assert!(daqui(h), "{h}");
        }
        for h in ["", "127.0.0.1.exemplo.com", "127.0.0.1.exemplo.com:51733", "127.0.0.10", "localhost:51733", "127.0.0.1:", "127.0.0.1:x"]
        {
            assert!(!daqui(h), "{h}");
        }
    }
    #[test]
    fn pagina_aberta_no_navegador_e_recusada() {
        let pede = |h: &[(&'static str, &str)]| recusa(|n| h.iter().find(|x| x.0 == n).map(|x| x.1.to_string()));
        let casa = ("Host", "127.0.0.1:51733");
        assert!(!pede(&[casa]));
        assert!(pede(&[]));
        assert!(pede(&[casa, ("Origin", "https://exemplo.com")]));
        assert!(pede(&[casa, ("Sec-Fetch-Site", "cross-site")]), "imagem numa pagina nao manda Origin");
    }
    #[test]
    fn tirar_apaga_so_o_que_e_do_jogo() {
        let d = std::env::temp_dir().join("tradutool-limpa");
        let _ = fs::remove_dir_all(&d);
        let (a, b) = ("0123456789abcdef", "fedcba9876543210");
        for i in [a, b] {
            fs::create_dir_all(d.join(i)).unwrap();
            fs::write(d.join(i).join("capa.jpg"), "x").unwrap();
            for e in ["json", "estragado", "novo"] {
                fs::write(d.join(format!("{i}.{e}")), "x").unwrap();
            }
        }
        for f in ["jogos.json", "opcoes.json", "aberto"] {
            fs::write(d.join(f), "x").unwrap();
        }
        fs::create_dir_all(d.join("janela")).unwrap();
        limpa(&d, |x| x == a);
        let mut v: Vec<String> = fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        assert_eq!(
            v,
            ["aberto", b, &format!("{b}.estragado"), &format!("{b}.json"), &format!("{b}.novo"), "janela", "jogos.json", "opcoes.json"]
        );
    }
    #[test]
    fn le_a_versao_do_windows() {
        let v: Vec<u32> = windows_versao().split('.').map(|x| x.parse().unwrap()).collect();
        assert!(v[0] >= 10 && v[2] > 10000, "{v:?}");
    }
    #[test]
    fn lista_estragada_nao_apaga_traducoes() {
        let d = std::env::temp_dir().join("tradutool-lista");
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let (a, b) = ("0123456789abcdef", "fedcba9876543210");
        for i in [a, b] {
            fs::write(d.join(format!("{i}.json")), "x").unwrap();
        }
        assert!(lista(&d).unwrap().is_empty());
        fs::write(d.join("jogos.json"), "{estragado").unwrap();
        let l = lista(&d).unwrap();
        assert!(l.is_empty());
        assert_eq!(fs::read_to_string(d.join("jogos.estragado")).unwrap(), "{estragado");
        pendentes(&d, &l);
        assert!(d.join(format!("{a}.json")).exists() && d.join(format!("{b}.json")).exists());
        fs::write(d.join("apagar.json"), format!("[\"{a}\"]")).unwrap();
        pendentes(&d, &l);
        assert!(!d.join(format!("{a}.json")).exists() && d.join(format!("{b}.json")).exists() && !d.join("apagar.json").exists());
        fs::write(d.join("apagar.json"), format!("[\"{b}\"]")).unwrap();
        pendentes(&d, &[Jogo { id: b.into(), ..Default::default() }]);
        assert!(d.join(format!("{b}.json")).exists());
    }
}
