//! Pacotes do RPG Maker antigo: Game.rgssad (XP), .rgss2a (VX) e .rgss3a (VX Ace).
//! Enquanto o pacote tem um arquivo, o jogo nem olha para o que esta solto na pasta. Para valer o arquivo traduzido,
//! uma letra do nome muda dentro do pacote ("Data" vira "Eata"). O conteudo fica intacto e a troca se desfaz sozinha.
use std::{
    fs,
    io::{self, BufReader, ErrorKind, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

pub struct Item {
    /// Com barra normal e o nome de antes da troca: "Data/Map001.rxdata".
    pub nome: String,
    pub trocado: bool,
    pos_nome: u64,
    pos: u64,
    tam: u32,
    chave: u32,
}
pub struct Pacote {
    arq: PathBuf,
    pub itens: Vec<Item>,
}
const TROCA: u8 = 1;
/// Nenhum jogo passa disto num arquivo de dados; imagem e musica nao sao lidas aqui.
const MAIOR: u32 = 256 << 20;

fn gira(c: &mut u32) -> u32 {
    let antes = *c;
    *c = c.wrapping_mul(7).wrapping_add(3);
    antes
}
fn estranho(m: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, m.to_string())
}
fn num(f: &mut impl Read) -> io::Result<u32> {
    let mut b = [0; 4];
    f.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}
fn pasta_de_dados(n: &[u8], d: u8) -> bool {
    n.len() > 5 && (n[0] ^ d).eq_ignore_ascii_case(&b'd') && n[1..4].eq_ignore_ascii_case(b"ata") && n[4] == b'\\'
}
fn item(mut nome: Vec<u8>, pos_nome: u64, pos: u64, tam: u32, chave: u32) -> Item {
    let trocado = pasta_de_dados(&nome, TROCA);
    if trocado {
        nome[0] ^= TROCA;
    }
    Item { nome: String::from_utf8_lossy(&nome).replace('\\', "/"), trocado, pos_nome, pos, tam, chave }
}

impl Pacote {
    pub fn abre(arq: &Path) -> io::Result<Self> {
        let f = fs::File::open(arq)?;
        let total = f.metadata()?.len();
        let mut f = BufReader::new(f);
        let mut cab = [0; 8];
        f.read_exact(&mut cab)?;
        if &cab[..7] != b"RGSSAD\0" {
            return Err(estranho("pacote de outro tipo"));
        }
        let itens = match cab[7] {
            1 | 2 => antigo(&mut f, total)?,
            3 => novo(&mut f, total)?,
            _ => return Err(estranho("pacote de outra versao")),
        };
        Ok(Self { arq: arq.into(), itens })
    }
    pub fn le(&self, i: &Item) -> io::Result<Vec<u8>> {
        if i.tam > MAIOR {
            return Err(estranho("arquivo grande demais"));
        }
        let mut f = fs::File::open(&self.arq)?;
        f.seek(SeekFrom::Start(i.pos))?;
        let mut b = vec![0; i.tam as usize];
        f.read_exact(&mut b)?;
        let mut c = i.chave;
        for x in b.chunks_mut(4) {
            let k = gira(&mut c).to_le_bytes();
            x.iter_mut().zip(k).for_each(|(a, k)| *a ^= k);
        }
        Ok(b)
    }
    /// Faz o jogo procurar na pasta os arquivos pedidos. Os outros continuam valendo de dentro do pacote.
    pub fn troca(&mut self, quer: impl Fn(&str) -> bool) -> io::Result<()> {
        self.vira(|i| !i.trocado && i.nome.to_lowercase().starts_with("data/") && quer(&i.nome))
    }
    pub fn devolve(&mut self) -> io::Result<()> {
        self.vira(|i| i.trocado)
    }
    fn vira(&mut self, quais: impl Fn(&Item) -> bool) -> io::Result<()> {
        if !self.itens.iter().any(&quais) {
            return Ok(());
        }
        let mut f = fs::OpenOptions::new().read(true).write(true).open(&self.arq)?;
        for i in self.itens.iter_mut().filter(|i| quais(i)) {
            let mut b = [0];
            f.seek(SeekFrom::Start(i.pos_nome))?;
            f.read_exact(&mut b)?;
            f.seek(SeekFrom::Start(i.pos_nome))?;
            f.write_all(&[b[0] ^ TROCA])?;
            i.trocado = !i.trocado;
        }
        f.sync_all()
    }
}
/// XP e VX: cada arquivo vem logo depois do proprio nome, e a chave anda a cada leitura.
fn antigo(f: &mut (impl Read + Seek), total: u64) -> io::Result<Vec<Item>> {
    let (mut v, mut c, mut i) = (vec![], 0xDEADCAFE_u32, 8);
    while i < total {
        let n = num(f)? ^ gira(&mut c);
        if n == 0 || n > 1024 {
            return Err(estranho("nome estranho no pacote"));
        }
        let mut nome = vec![0; n as usize];
        f.read_exact(&mut nome)?;
        nome.iter_mut().for_each(|x| *x ^= gira(&mut c) as u8);
        let tam = num(f)? ^ gira(&mut c);
        let pos = i + 8 + n as u64;
        v.push(item(nome, i + 4, pos, tam, c));
        i = pos + tam as u64;
        if i > total {
            return Err(estranho("pacote cortado"));
        }
        f.seek(SeekFrom::Start(i))?;
    }
    Ok(v)
}
/// VX Ace: a lista inteira vem no comeco.
fn novo(f: &mut impl Read, total: u64) -> io::Result<Vec<Item>> {
    let (mut v, mut i, mut soma) = (vec![], 12, 0);
    let c = num(f)?.wrapping_mul(9).wrapping_add(3);
    loop {
        let pos = num(f)? ^ c;
        if pos == 0 {
            return Ok(v);
        }
        let (tam, chave, n) = (num(f)? ^ c, num(f)? ^ c, num(f)? ^ c);
        // juntos eles nao passam do pacote: nomes que repetem o mesmo pedaco encheriam a memoria
        soma += tam as u64;
        if n == 0 || n > 1024 || pos as u64 + tam as u64 > total || soma > total {
            return Err(estranho("lista estranha no pacote"));
        }
        let mut nome = vec![0; n as usize];
        f.read_exact(&mut nome)?;
        nome.iter_mut().zip(c.to_le_bytes().into_iter().cycle()).for_each(|(x, k)| *x ^= k);
        v.push(item(nome, i + 16, pos as u64, tam, chave));
        i += 16 + n as u64;
    }
}

#[cfg(test)]
pub mod testes {
    use super::*;
    fn cifra(b: &[u8], mut c: u32) -> Vec<u8> {
        b.chunks(4)
            .flat_map(|x| {
                let k = gira(&mut c).to_le_bytes();
                x.iter().zip(k).map(|(a, k)| a ^ k).collect::<Vec<_>>()
            })
            .collect()
    }
    /// Monta um pacote como o RPG Maker faz.
    pub fn monta(versao: u8, arqs: &[(&str, &[u8])]) -> Vec<u8> {
        let mut s = [b"RGSSAD\0".as_slice(), &[versao]].concat();
        if versao == 3 {
            let c = 7_u32.wrapping_mul(9).wrapping_add(3);
            s.extend(7_u32.to_le_bytes());
            let mut pos = 12 + 4 + arqs.iter().map(|(n, _)| 16 + n.len()).sum::<usize>();
            for (k, (n, b)) in arqs.iter().enumerate() {
                [pos as u32, b.len() as u32, 99 + k as u32, n.len() as u32].iter().for_each(|x| s.extend((x ^ c).to_le_bytes()));
                s.extend(n.bytes().zip(c.to_le_bytes().into_iter().cycle()).map(|(a, k)| a ^ k));
                pos += b.len();
            }
            s.extend(c.to_le_bytes());
            arqs.iter().enumerate().for_each(|(k, (_, b))| s.extend(cifra(b, 99 + k as u32)));
        } else {
            let mut c = 0xDEADCAFE;
            for (n, b) in arqs {
                s.extend((n.len() as u32 ^ gira(&mut c)).to_le_bytes());
                s.extend(n.bytes().map(|x| x ^ gira(&mut c) as u8).collect::<Vec<_>>());
                s.extend((b.len() as u32 ^ gira(&mut c)).to_le_bytes());
                s.extend(cifra(b, c));
            }
        }
        s
    }
    #[test]
    fn le_troca_e_devolve_igual() {
        for v in [1, 3] {
            let p = std::env::temp_dir().join(format!("tradutool-pacote-{v}"));
            let antes =
                monta(v, &[("Data\\Map001.rxdata", b"um mapa"), ("Graphics\\a.png", b"figura"), ("data\\System.rxdata", b"sistema!!")]);
            fs::write(&p, &antes).unwrap();
            let mut a = Pacote::abre(&p).unwrap();
            let nomes: Vec<_> = a.itens.iter().map(|i| i.nome.clone()).collect();
            assert_eq!(nomes, ["Data/Map001.rxdata", "Graphics/a.png", "data/System.rxdata"]);
            assert_eq!(a.le(&a.itens[1]).unwrap(), b"figura");
            a.troca(|_| true).unwrap();
            a.troca(|_| true).unwrap();
            let agora = fs::read(&p).unwrap();
            assert_eq!(agora.iter().zip(&antes).filter(|(a, b)| a != b).count(), 2, "so uma letra de cada arquivo de dados");
            let mut a = Pacote::abre(&p).unwrap();
            assert_eq!(a.itens.iter().map(|i| i.trocado).collect::<Vec<_>>(), [true, false, true]);
            assert_eq!(a.itens.iter().map(|i| i.nome.clone()).collect::<Vec<_>>(), nomes);
            assert_eq!(a.le(&a.itens[2]).unwrap(), b"sistema!!");
            a.devolve().unwrap();
            assert!(fs::read(&p).unwrap() == antes);
        }
    }
    #[test]
    fn varios_nomes_no_mesmo_pedaco_sao_recusados() {
        let p = std::env::temp_dir().join("tradutool-pacote-repetido");
        let m = [1_u8; 1000];
        let mut b = monta(3, &[("Data\\Map001.rvdata2", &m), ("Data\\Map002.rvdata2", &m), ("Data\\Map003.rvdata2", &m)]);
        let c = 7_u32.wrapping_mul(9).wrapping_add(3);
        let comeco = (b.len() - 3000) as u32;
        for k in 0..3 {
            let i = 12 + k * (16 + 19);
            b[i..i + 4].copy_from_slice(&(comeco ^ c).to_le_bytes());
            b[i + 4..i + 8].copy_from_slice(&(3000 ^ c).to_le_bytes());
        }
        fs::write(&p, &b).unwrap();
        assert!(Pacote::abre(&p).is_err());
    }
    #[test]
    fn pacote_estragado_avisa() {
        let p = std::env::temp_dir().join("tradutool-pacote-ruim");
        for v in [1, 3] {
            let b = monta(v, &[("Data\\Map001.rxdata", b"um mapa")]);
            for n in 0..b.len() {
                fs::write(&p, &b[..n]).unwrap();
                let vazio = n == 8 && v == 1;
                assert!(vazio || Pacote::abre(&p).is_err(), "versao {v} cortada em {n}");
            }
        }
    }
}
