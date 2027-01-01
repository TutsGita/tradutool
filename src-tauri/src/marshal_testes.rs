use super::*;

/// Um pouco de cada coisa, com simbolo repetido, objeto ligado e texto do VX Ace.
fn amostra() -> Vec<u8> {
    let mut b = b"\x04\x08[\x10".to_vec();
    b.extend(b"\"\x07Oi"); // texto do XP (objeto 1)
    b.extend(b"I\"\x07Oi\x06:\x06ET"); // texto do VX Ace (objeto 2)
    b.extend(b"o:\x08Foo\x07:\x07@aiA:\x07@b@\x06"); // objeto 3, com ligacao para o 1
    b.extend(b"o;\x06\x06;\x07i\x02\xe8\x03"); // mesmos nomes, por numero
    b.extend(b"{\x06i\x06\"\x06x"); // tabela
    b.extend(b"}\x00i\x07"); // tabela com valor de falta
    b.extend(b"u:\x0aTable\x08abc");
    b.extend(b"f\x081.5");
    b.extend(b"l+\x07\xff\xff\xff\x7f");
    b.extend(b"i\xfa"); // -1
    b.extend(b"@\x08");
    b
}
#[test]
fn le_e_regrava_igual() {
    let b = amostra();
    let d = le(&b).unwrap();
    assert_eq!(grava(&d), b);
}
#[test]
fn inteiros_de_todos_os_tamanhos() {
    for n in [0, 1, 122, 123, 255, 256, 65535, 65536, (1 << 30) - 1, -1, -123, -124, -256, -257, -65536, -65537, -(1 << 30)] {
        let mut s = vec![];
        poe_int(&mut s, n);
        assert_eq!(Leitor { b: &s, i: 0, d: Dados::default() }.int().unwrap(), n, "{s:?}");
    }
    let mut s = vec![];
    poe_int(&mut s, 300);
    assert_eq!(s, [2, 0x2c, 1]);
}
#[test]
fn objeto_novo_no_meio_empurra_as_ligacoes() {
    let mut d = le(&amostra()).unwrap();
    let novo = d.texto("novo", None);
    let Tipo::Lista(l) = &mut d.obj[0].tipo else { panic!() };
    l.insert(0, novo);
    let r = le(&grava(&d)).unwrap();
    let Tipo::Lista(l) = &r.obj[0].tipo else { panic!() };
    let V::Obj(o) = l[3] else { panic!() };
    let Tipo::Objeto(_, _, c) = &r.obj[o].tipo else { panic!() };
    // continua ligado ao primeiro "Oi", que agora e o segundo texto
    assert_eq!(c[1].1, l[1]);
    assert_eq!(l.last(), Some(&l[3]));
}
#[test]
fn arquivo_estragado_avisa_sem_derrubar() {
    let b = amostra();
    for n in 0..b.len() {
        assert!(le(&b[..n]).is_err(), "cortado em {n}");
    }
    assert!(le(b"\x04\x08[\x04\xff\xff\xff\x3f").is_err());
    assert!(le(&[b"\x04\x08".to_vec(), b"[\x06".repeat(5000)].concat()).is_err());
    assert!(le(b"\x04\x08@\x06").is_err() && le(b"\x04\x08;\x06").is_err());
}
/// O Windows da so 1 MB de pilha para a parte principal do programa.
#[test]
fn o_mais_fundo_cabe_numa_pilha_pequena() {
    let faz = || {
        let mut b = b"\x04\x08".to_vec();
        b.extend(b"[\x06".repeat(FUNDO - 2));
        b.push(b'0');
        assert!(grava(&le(&b).unwrap()) == b);
        b.splice(2..2, b"[\x06".repeat(10));
        assert!(le(&b).is_err());
    };
    std::thread::Builder::new().stack_size(1 << 20).spawn(faz).unwrap().join().unwrap();
}
#[test]
fn objetos_demais_param_a_leitura() {
    let n = MUITOS as i32 + 10;
    let mut b = vec![4, 8, b'['];
    poe_int(&mut b, n);
    b.extend([b'"', 0].repeat(n as usize));
    assert_eq!(le(&b).err(), Some("objetos demais"));
}
