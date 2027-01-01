use super::*;
use crate::pacote::testes::monta as empacota;
use std::io::Write;

/// Jeito curto de escrever os dados de um jogo de teste.
pub enum N {
    Nil,
    I(i32),
    T(&'static str),
    L(Vec<N>),
    O(&'static str, Vec<(&'static str, N)>),
    /// Script guardado como o RPG Maker guarda.
    Zip(&'static str),
}
use N::*;
pub fn dados(n: N, e: Edicao) -> Vec<u8> {
    fn poe(d: &mut Dados, n: N, e: Edicao) -> V {
        match n {
            Nil => V::Nil,
            I(x) => V::Int(x),
            T(t) => {
                let x = (e == Ace).then(|| vec![(d.simbolo("E"), V::Sim(true))]);
                d.texto(t, x)
            }
            L(l) => {
                let l = l.into_iter().map(|x| poe(d, x, e)).collect();
                d.novo(Tipo::Lista(l), None)
            }
            O(c, campos) => {
                let c = d.simbolo(c);
                let campos = campos.into_iter().map(|(n, x)| (d.simbolo(n), poe(d, x, e))).collect();
                d.novo(Tipo::Objeto(b'o', c, campos), None)
            }
            Zip(t) => {
                let mut z = flate2::write::ZlibEncoder::new(vec![], Default::default());
                z.write_all(t.as_bytes()).unwrap();
                d.novo(Tipo::Texto(z.finish().unwrap()), None)
            }
        }
    }
    let mut d = Dados::default();
    d.raiz = Some(poe(&mut d, n, e));
    // o que o teste monta fica na ordem de quem le
    marshal::grava(&marshal::le(&marshal::grava(&d)).unwrap())
}
fn c(codigo: i32, p: Vec<N>) -> N {
    O("RPG::EventCommand", vec![("@parameters", L(p)), ("@indent", I(0)), ("@code", I(codigo))])
}
fn mapa(l: Vec<N>, e: Edicao) -> Vec<u8> {
    dados(
        O(
            "RPG::Map",
            vec![
                ("@display_name", T("Old Town")),
                ("@events", L(vec![O("RPG::Event", vec![("@name", T("EV001 door")), ("@list", L(l))])])),
            ],
        ),
        e,
    )
}
pub fn jogo(e: Edicao, comandos: Vec<N>) -> Vec<Arquivo> {
    let item = |n, x| {
        O(
            "RPG::Item",
            vec![("@name", T(n)), ("@icon_name", T("034-Item03 big")), ("@description", T(x)), ("@note", T("<shop: rare thing>"))],
        )
    };
    let palavras = match e {
        Ace => ("@terms", O("RPG::System::Terms", vec![("@basic", L(vec![T("Level"), T("HP")]))])),
        _ => ("@words", O("RPG::System::Words", vec![("@item", T("Items")), ("@gold", T("Gold coins"))])),
    };
    let a = |n: &str, b| Arquivo { nome: format!("Data/{n}.{}", e.dados()), bytes: b };
    vec![
        a("Actors", dados(L(vec![Nil, O("RPG::Actor", vec![("@name", T("Ann")), ("@character_name", T("Ann walk"))])]), e)),
        a("Items", dados(L(vec![Nil, item("Small Potion", "Heals a\r\nlittle."), item("Magic Key", "Opens a door.")]), e)),
        a("Map001", mapa(comandos, e)),
        a("Scripts", dados(L(vec![L(vec![I(1), T("Main"), Zip("# it's a test\nif item.name == \"Magic Key\"\n  p 'Hello there'\nend\n$data_system.elements.index('Ice')\nTIPOS = %w[Wind Dark]\n")])]), e)),
        a("System", dados(O("RPG::System", vec![("@elements", L(vec![Nil, T("Fire"), T("Ice"), T("Wind")])), ("@switches", L(vec![T("Boss is dead")])), palavras, ("@title_name", T("My title"))]), e)),
    ]
}
fn mapa_textos(p: &[(&str, &str)]) -> HashMap<String, String> {
    p.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}
fn exe() -> PathBuf {
    std::env::temp_dir().join("tradutool-rgss-nada/Game.exe")
}
/// Comandos do mapa depois da traducao: codigo e textos.
fn comandos(r: &[(String, Vec<u8>)]) -> Vec<(i32, Vec<String>)> {
    let d = marshal::le(&r.iter().find(|x| x.0.contains("Map001")).unwrap().1).unwrap();
    let l = eventos(&d)[0];
    lista(&d, &V::Obj(l))
        .iter()
        .map(|x| comando(&d, x).unwrap())
        .map(|(c, p)| (c, p.iter().filter_map(|x| texto(&d, x)).map(String::from).collect()))
        .collect()
}
fn todos(b: &[u8]) -> Vec<String> {
    let d = marshal::le(b).unwrap();
    (0..d.obj.len()).filter_map(|i| texto(&d, &V::Obj(i)).map(String::from)).collect()
}

#[test]
fn le_so_o_que_aparece_na_tela() {
    let xp = vec![
        c(101, vec![T("Hello,")]),
        c(401, vec![T("friend.")]),
        c(102, vec![L(vec![T("Yes please"), T("No way")]), I(1)]),
        c(402, vec![I(0), T("Yes please")]),
        c(108, vec![T("secret comment")]),
        c(355, vec![T("call(\"Fire Storm\")")]),
        c(231, vec![I(1), T("picture name")]),
        c(0, vec![]),
    ];
    let l = le(&jogo(Xp, xp), Xp);
    assert_eq!(l.nomes, ["Ann"]);
    assert_eq!(
        l.falas,
        [
            "Ann",
            "Small Potion",
            "Heals a\nlittle.",
            "Opens a door.",
            "Old Town",
            "Yes please",
            "No way",
            "Hello,\nfriend.",
            "Fire",
            "Items"
        ]
    );
    let ace = vec![
        c(101, vec![T("face file"), I(0), I(0), I(2)]),
        c(401, vec![T("Hi there.")]),
        c(105, vec![I(2), T("")]),
        c(405, vec![T("The end.")]),
        c(0, vec![]),
    ];
    let l = le(&jogo(Ace, ace), Ace);
    assert!(["Hi there.", "The end.", "Level"].iter().all(|x| l.falas.iter().any(|y| y == x)), "{:?}", l.falas);
    assert!(!l.falas.iter().any(|x| x.contains("face")));
}
#[test]
fn troca_o_texto_e_deixa_o_resto_como_estava() {
    let t = mapa_textos(&[
        ("Hello,\nfriend.", "Olá,\namigo."),
        ("No way", "De jeito nenhum"),
        ("Magic Key", "Chave"),
        ("Heals a\nlittle.", "Cura um\npouco."),
        ("Fire", "Fogo"),
        ("secret comment", "RUIM"),
        ("My title", "RUIM"),
        ("Yes please", "Sim"),
    ]);
    for e in [Xp, Vx, Ace] {
        let fala = match e {
            Xp => vec![c(101, vec![T("Hello,")]), c(401, vec![T("friend.")])],
            _ => vec![c(101, vec![T("rosto"), I(0), I(0), I(2)]), c(401, vec![T("Hello,")]), c(401, vec![T("friend.")])],
        };
        let resto = vec![
            c(102, vec![L(vec![T("Yes please"), T("No way")]), I(1)]),
            c(402, vec![I(0), T("Yes please")]),
            c(108, vec![T("secret comment")]),
            c(0, vec![]),
        ];
        let arqs = jogo(e, fala.into_iter().chain(resto).collect());
        let r = traduz(&exe(), &arqs, e, &t);
        assert_eq!(
            r.iter().map(|x| x.0.rsplit('/').next().unwrap().split('.').next().unwrap()).collect::<Vec<_>>(),
            ["Items", "Map001", "System"]
        );
        let troca = |x: &String| match x.as_str() {
            "Hello," => "Olá,".into(),
            "friend." => "amigo.".into(),
            "No way" => "De jeito nenhum".into(),
            "Heals a\r\nlittle." => "Cura um\r\npouco.".into(),
            "Fire" => "Fogo".into(),
            _ => x.clone(),
        };
        for (n, b) in &r {
            let mut quer: Vec<_> = todos(&arqs.iter().find(|a| a.nome == *n).unwrap().bytes).iter().map(troca).collect();
            let mut veio = todos(b);
            // "Yes please" aparece na escolha, que muda, e no desvio, que fica
            if let Some(x) = quer.iter_mut().find(|x| *x == "Yes please") {
                *x = "Sim".into();
            }
            quer.sort();
            veio.sort();
            assert_eq!(veio, quer, "{e:?} {n}");
        }
    }
}
#[test]
fn texto_do_ace_continua_marcado_como_utf8() {
    let arqs = jogo(Ace, vec![c(101, vec![T(""), I(0), I(0), I(2)]), c(401, vec![T("Hi there.")]), c(0, vec![])]);
    let r = traduz(&exe(), &arqs, Ace, &mapa_textos(&[("Hi there.", "Olá.")]));
    let d = marshal::le(&r[0].1).unwrap();
    let o = d.obj.iter().find(|o| o.tipo == Tipo::Texto("Olá.".into())).unwrap();
    assert!(matches!(o.extras.as_deref(), Some([(n, V::Sim(true))]) if d.nome(*n) == "E"));
}
#[test]
fn frase_longa_quebra_e_vira_outra_caixa() {
    let longa = "palavra comprida ".repeat(24);
    let t = mapa_textos(&[("Short one.", longa.trim()), ("Really?", "Uma pergunta que ficou bem mais comprida do que era antes no jogo")]);
    let fim = |n| vec![c(102, vec![L((0..n).map(|_| T("Ok then")).collect()), I(1)]), c(0, vec![])];
    let falas = vec![c(101, vec![T("Short one.")]), c(101, vec![T("Really?")])];
    let arqs = jogo(Xp, falas.into_iter().chain(fim(3)).collect());
    let r = comandos(&traduz(&exe(), &arqs, Xp, &t));
    let letra = Letra::nova(&["Arial".into()], 22, &[]);
    let falas: Vec<_> = r.iter().filter(|x| x.0 == 101 || x.0 == 401).collect();
    assert!(falas.iter().all(|x| letra.largura(22, &x.1[0]) <= 440), "{falas:?}");
    let mut caixas: Vec<Vec<&str>> = vec![];
    for (c, t) in &falas {
        if *c == 101 {
            caixas.push(vec![]);
        }
        caixas.last_mut().unwrap().push(&t[0]);
    }
    assert!(caixas.iter().all(|c| c.len() <= 4) && caixas.len() > 3, "{caixas:?}");
    let n = caixas.len();
    assert_eq!(caixas[..n - 2].concat().join(" "), longa.trim());
    // a escolha de tres linhas continua na mesma caixa da ultima linha da pergunta
    assert_eq!(caixas[n - 1].len(), 1, "{caixas:?}");
    assert_eq!(r[falas.len()].0, 102);
}
#[test]
fn codigo_do_jogo_nao_conta_nem_se_parte() {
    let letra = Letra::nova(&["Arial".into()], 22, &[]);
    let m = Medida { letra: &letra, pessoas: &HashMap::from([(1, "Bento".to_string())]) };
    assert_eq!(pedacos("\\c[2]Oi \\name[Old Man]é\\."), ["\\c[2]", "Oi", " ", "\\name[Old Man]", "é", "\\."]);
    assert_eq!(pedacos("\\fiOi\\fr\\}"), ["\\fi", "Oi", "\\fr", "\\}"]);
    assert_eq!(m.larguras("\\c[2]Oi\\c[0] \\N[1]\\!"), [letra.largura(22, "Oi Bento")]);
    let q = m.quebra("um dois \\name[Old Man]tres quatro", letra.largura(22, "um dois tres") + 2);
    assert_eq!(q, ["um dois \\name[Old Man]tres", "quatro"]);
    assert_eq!(pedacos("fim\\"), ["fim", "\\"]);
}
#[test]
fn letra_menor_cabe_mais_e_o_tamanho_segue_na_outra_linha() {
    let letra = Letra::nova(&["Courier New".into()], 24, &[]);
    let m = Medida { letra: &letra, pessoas: &HashMap::new() };
    let (g, p) = (letra.largura(24, "aaaa"), letra.largura(16, "aaaa"));
    assert!(p < g);
    assert_eq!(m.larguras("aaaa\\}aaaa\naaaa\n\\{aaaa"), [g + p, p, g]);
    assert_eq!(m.larguras("\\}aaaa\\fraaaa\n\\fs[16]aaaa"), [p + g, p]);
    assert_eq!(m.quebra("\\}aaaa aaaa aaaa", p * 2 + 20), ["\\}aaaa aaaa", "aaaa"]);
}
#[test]
fn caixa_nova_comeca_com_a_cor_o_tamanho_e_o_nome_da_anterior() {
    assert_eq!(herda("\\n<Ann>\\}\\c[3]Oi\n\\fitudo"), "\\n<Ann>\\c[3]\\}\\fi");
    assert_eq!(herda("\\c[3]Oi\\c[0] tudo \\}bem\\fr \\V[1]\\."), "");
    let longa = "\\}".to_string() + "palavra comprida ".repeat(40).trim();
    let arqs = jogo(Ace, vec![c(101, vec![T("rosto"), I(0), I(0), I(2)]), c(401, vec![T("\\}Hi there.")]), c(0, vec![])]);
    let r = comandos(&traduz(&exe(), &arqs, Ace, &mapa_textos(&[("\\}Hi there.", &longa)])));
    let depois: Vec<_> = r.windows(2).filter(|x| x[0].0 == 101).map(|x| x[1].1[0].clone()).collect();
    assert!(depois.len() > 1 && depois.iter().all(|x| x.starts_with("\\}")), "{r:?}");
}
#[test]
fn elemento_que_o_script_procura_fica_como_esta() {
    let arqs = jogo(Xp, vec![c(0, vec![])]);
    let l = le(&arqs, Xp);
    assert!(l.falas.iter().any(|x| x == "Fire"));
    assert!(!l.falas.iter().any(|x| x == "Ice" || x == "Wind"), "{:?}", l.falas);
    let r = traduz(&exe(), &arqs, Xp, &mapa_textos(&[("Fire", "Fogo"), ("Ice", "Gelo"), ("Wind", "Vento")]));
    let t = todos(&r.iter().find(|x| x.0.contains("System")).unwrap().1);
    assert!(["Fogo", "Ice", "Wind"].iter().all(|x| t.iter().any(|y| y == x)), "{t:?}");
}
#[test]
fn sem_ler_os_scripts_nao_mexe_em_nome_do_banco() {
    let arqs: Vec<_> = jogo(Xp, vec![c(0, vec![])]).into_iter().filter(|a| !a.e("scripts")).collect();
    let l = le(&arqs, Xp);
    assert!(!l.falas.iter().any(|x| x == "Small Potion" || x == "Fire"), "{:?}", l.falas);
    assert!(l.falas.iter().any(|x| x == "Opens a door."));
}
#[test]
fn codigo_antes_de_palavra_enorme_nao_cria_linha_vazia() {
    let letra = Letra::nova(&["Arial".into()], 22, &[]);
    let m = Medida { letra: &letra, pessoas: &HashMap::new() };
    assert_eq!(m.quebra("\\c[2] aaaaaaaaaaaaaaaa bb", letra.largura(22, "aaaa")), ["\\c[2] aaaaaaaaaaaaaaaa", "bb"]);
}
#[test]
fn scripts_inchados_param_no_limite() {
    let linha: &'static str = Box::leak("x = 1 # nada\n".repeat(600_000).into_boxed_str());
    let l = (0..12).map(|i| L(vec![I(i), T("a"), Zip(linha)])).collect();
    let a = Arquivo { nome: "Data/Scripts.rxdata".into(), bytes: dados(L(l), Xp) };
    assert!(scripts(&[a], &[]).tudo.len() <= SCRIPTS_MAX + (8 << 20));
}
#[test]
fn espaco_no_fim_nao_cria_linha_vazia() {
    let letra = Letra::nova(&["Arial".into()], 22, &[]);
    let m = Medida { letra: &letra, pessoas: &HashMap::new() };
    assert_eq!(m.quebra("aaaa  bbbb \\c[0] ", letra.largura(22, "aaaa b")), ["aaaa", "bbbb \\c[0]"]);
    assert_eq!(m.quebra("aaaa bbbb \\c[0]", letra.largura(22, "bbbb")), ["aaaa", "bbbb \\c[0]"]);
    assert_eq!(m.quebra("aaaa   ", letra.largura(22, "aaaa")), ["aaaa   "]);
}
#[test]
fn fala_que_ja_passava_da_caixa_passa_a_caber() {
    const PASSA: &str = "This line the author wrote is just a bit too long here";
    const SOZINHO: &str =
        "This one is so long that the game must be breaking the line by itself, because no window in the whole engine is that wide at all";
    let linhas = |t: &'static str| {
        let arqs = jogo(Xp, vec![c(101, vec![T(t)]), c(0, vec![])]);
        let pt = format!("{t} mesmo");
        comandos(&traduz(&exe(), &arqs, Xp, &mapa_textos(&[(t, &pt)]))).len() - 1
    };
    assert_eq!(linhas(PASSA), 2);
    assert_eq!(linhas(SOZINHO), 2, "sai so o que passou do tamanho que o autor usou");
}
#[test]
fn linha_centralizada_com_espacos_continua_no_meio() {
    let arqs = jogo(Xp, vec![c(101, vec![T("")]), c(401, vec![T("                    Rest now")]), c(0, vec![])]);
    let r = comandos(&traduz(
        &exe(),
        &arqs,
        Xp,
        &mapa_textos(&[("\n                    Rest now", "\n                    Descanse um pouco agora")]),
    ));
    let t = &r[1].1[0];
    let sobra = t.len() - t.trim_start().len();
    assert!(sobra > 4 && sobra < 20 && t.ends_with("Descanse um pouco agora"), "{r:?}");
}
#[test]
fn nome_comparado_acompanha_o_personagem() {
    let arqs = jogo(Vx, vec![c(111, vec![I(4), I(1), I(1), T("Ann")]), c(320, vec![I(1), T("Dark Ann")]), c(0, vec![])]);
    let r = comandos(&traduz(&exe(), &arqs, Vx, &mapa_textos(&[("Ann", "Ana"), ("Dark Ann", "Ana Sombria")])));
    assert_eq!((r[0].1[0].as_str(), r[1].1[0].as_str()), ("Ana", "Ana Sombria"));
}
#[test]
fn pacote_vale_mais_que_arquivo_solto() {
    for (e, v) in [(Xp, 1), (Ace, 3)] {
        let p = std::env::temp_dir().join(format!("tradutool-rgss-{v}"));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(p.join("Data")).unwrap();
        fs::write(p.join("Game.ini"), format!("[Game]\r\nLibrary=System\\RGSS{}01.dll\r\n", e.numero())).unwrap();
        assert_eq!(edicao(&p.join("Game.exe")), None, "sem dados nao e jogo");
        let arqs = jogo(e, vec![c(0, vec![])]);
        for a in &arqs {
            fs::write(p.join(&a.nome), &a.bytes).unwrap();
        }
        let exe = p.join("Game.exe");
        assert_eq!(edicao(&exe), Some(e));
        assert_eq!(arquivos(&exe, e, |n| p.join(n)).unwrap().len(), 5);
        let nome = format!("Data\\System.{}", e.dados());
        fs::write(pacote(&exe, e), empacota(v, &[(&nome, &arqs[4].bytes)])).unwrap();
        fs::write(p.join(&arqs[4].nome), "estragado").unwrap();
        let l = arquivos(&exe, e, |n| p.join(n)).unwrap();
        assert!(l.len() == 5 && l[4].bytes == arqs[4].bytes);
        fs::write(pacote(&exe, e), "trancado de outro jeito").unwrap();
        assert!(arquivos(&exe, e, |n| p.join(n)).is_err_and(|x| x.contains("trancados")));
    }
}
#[test]
fn fonte_do_script_vem_antes_da_padrao() {
    let n = |s: &str| {
        let l = letra(&exe(), Xp, s);
        (l.nome.clone(), l.tamanho)
    };
    assert_eq!(n(""), ("Arial".into(), 22));
    assert_eq!(n("# Font.default_name = \"Verdana\"\nFont.default_size = 18"), ("Arial".into(), 18));
    assert_eq!(n("$a = Font.default_name = [\"Nao Existe\", \"Courier New\"]"), ("Courier New".into(), 22));
    assert_eq!(n("FONTE = 'Verdana'\nFont.default_name = FONTE\n"), ("Verdana".into(), 22));
}
