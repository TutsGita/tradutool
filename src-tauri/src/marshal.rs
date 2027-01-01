//! Le e regrava o formato Marshal do Ruby, em que o RPG Maker XP, VX e VX Ace guardam os dados.
//! Regravar sem mudar nada tem de dar os mesmos bytes; quem usa confere isso antes de mexer num arquivo.

/// Valor solto ou caminho para um objeto em `Dados::obj`. O numero e o mesmo que o Ruby usa nas ligacoes.
#[derive(Clone, Debug, PartialEq)]
pub enum V {
    Nil,
    Sim(bool),
    Int(i32),
    Simb(usize),
    Obj(usize),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Tipo {
    Texto(Vec<u8>),
    Lista(Vec<V>),
    /// Pares e valor de quando a chave falta.
    Tabela(Vec<(V, V)>, Option<V>),
    /// 'o' (objeto) ou 'S' (estrutura): classe e campos.
    Objeto(u8, usize, Vec<(usize, V)>),
    /// 'u': o que a propria classe gravou (Table, Color, Tone).
    Bruto(usize, Vec<u8>),
    /// 'U': idem, com um valor do Ruby dentro.
    Feito(usize, V),
    /// Numero com virgula, nome de classe ou de modulo: o sinal do tipo e os bytes como estavam.
    Cru(u8, Vec<u8>),
    /// Inteiro grande: sinal e bytes.
    Grande(u8, Vec<u8>),
    Regra(Vec<u8>, u8),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Objeto {
    pub tipo: Tipo,
    /// Campos presos a um texto ("E" = UTF-8 no VX Ace). O XP e o VX nao tem.
    pub extras: Option<Vec<(usize, V)>>,
    /// Marcas 'C' e 'e' que vem antes do objeto.
    marcas: Vec<(u8, usize)>,
}
#[derive(Default)]
pub struct Dados {
    pub obj: Vec<Objeto>,
    pub simb: Vec<Vec<u8>>,
    pub raiz: Option<V>,
    /// Quantos valores apontam para um objeto que ja apareceu.
    pub ligacoes: usize,
}

impl Dados {
    pub fn simbolo(&mut self, s: &str) -> usize {
        if let Some(i) = self.simb.iter().position(|x| x == s.as_bytes()) {
            return i;
        }
        self.simb.push(s.as_bytes().to_vec());
        self.simb.len() - 1
    }
    pub fn nome(&self, i: usize) -> &str {
        std::str::from_utf8(&self.simb[i]).unwrap_or("")
    }
    /// Poe um objeto novo e devolve o caminho para ele.
    pub fn novo(&mut self, tipo: Tipo, extras: Option<Vec<(usize, V)>>) -> V {
        self.obj.push(Objeto { tipo, extras, marcas: vec![] });
        V::Obj(self.obj.len() - 1)
    }
    pub fn texto(&mut self, s: &str, extras: Option<Vec<(usize, V)>>) -> V {
        self.novo(Tipo::Texto(s.as_bytes().to_vec()), extras)
    }
    pub fn tipo(&self, v: &V) -> Option<&Tipo> {
        match v {
            V::Obj(i) => self.obj.get(*i).map(|o| &o.tipo),
            _ => None,
        }
    }
}

type R<T> = Result<T, &'static str>;
const CORTADO: &str = "arquivo cortado";
/// Passa longe do que um jogo usa e para antes de faltar memoria na pilha.
const FUNDO: usize = 100;
/// Um mapa de verdade tem alguns milhares de objetos.
const MUITOS: usize = if cfg!(test) { 20_000 } else { 5_000_000 };
struct Leitor<'a> {
    b: &'a [u8],
    i: usize,
    d: Dados,
}
impl Leitor<'_> {
    fn byte(&mut self) -> R<u8> {
        let x = *self.b.get(self.i).ok_or(CORTADO)?;
        self.i += 1;
        Ok(x)
    }
    fn int(&mut self) -> R<i32> {
        let c = self.byte()? as i8 as i32;
        Ok(match c {
            0 => 0,
            5.. => c - 5,
            ..=-5 => c + 5,
            _ => {
                let n = c.unsigned_abs() as usize;
                let mut x: u32 = if c > 0 { 0 } else { u32::MAX };
                for k in 0..n {
                    x = x & !(0xff << (8 * k)) | (self.byte()? as u32) << (8 * k);
                }
                x as i32
            }
        })
    }
    /// Quantidade de itens: nunca maior que o que resta do arquivo.
    fn quantos(&mut self) -> R<usize> {
        let n = usize::try_from(self.int()?).map_err(|_| CORTADO)?;
        if n > self.b.len() - self.i {
            return Err(CORTADO);
        }
        Ok(n)
    }
    fn bytes(&mut self) -> R<Vec<u8>> {
        let n = self.quantos()?;
        self.i += n;
        Ok(self.b[self.i - n..self.i].to_vec())
    }
    fn simbolo(&mut self) -> R<usize> {
        match self.byte()? {
            b':' => {
                let s = self.bytes()?;
                self.d.simb.push(s);
                Ok(self.d.simb.len() - 1)
            }
            b';' => {
                let i = self.int()? as usize;
                if i >= self.d.simb.len() {
                    return Err("nome que nao existe");
                }
                Ok(i)
            }
            _ => Err("nome esperado"),
        }
    }
    fn campos(&mut self, fundo: usize) -> R<Vec<(usize, V)>> {
        let n = self.quantos()?;
        (0..n).map(|_| Ok((self.simbolo()?, self.valor(fundo)?))).collect()
    }
    fn valor(&mut self, fundo: usize) -> R<V> {
        if fundo == 0 {
            return Err("fundo demais");
        }
        let (f, mut marcas, mut extras) = (fundo - 1, vec![], false);
        let t = loop {
            match self.byte()? {
                m @ (b'C' | b'e') => {
                    let s = self.simbolo()?;
                    marcas.push((m, s));
                }
                b'I' if !extras => extras = true,
                t => break t,
            }
        };
        let simples = match t {
            b'0' => Some(V::Nil),
            b'T' => Some(V::Sim(true)),
            b'F' => Some(V::Sim(false)),
            b'i' => Some(V::Int(self.int()?)),
            b':' | b';' => {
                self.i -= 1;
                Some(V::Simb(self.simbolo()?))
            }
            b'@' => {
                let i = self.int()? as usize;
                if i >= self.d.obj.len() {
                    return Err("ligacao que nao existe");
                }
                self.d.ligacoes += 1;
                Some(V::Obj(i))
            }
            _ => None,
        };
        if let Some(v) = simples {
            return if extras || !marcas.is_empty() { Err("valor com enfeite") } else { Ok(v) };
        }
        // o numero do objeto vale desde o comeco dele, antes do que tem dentro
        let eu = self.d.obj.len();
        if eu >= MUITOS {
            return Err("objetos demais");
        }
        self.d.obj.push(Objeto { tipo: Tipo::Lista(vec![]), extras: None, marcas });
        let tipo = match t {
            b'"' => Tipo::Texto(self.bytes()?),
            b'[' => {
                let n = self.quantos()?;
                Tipo::Lista((0..n).map(|_| self.valor(f)).collect::<R<_>>()?)
            }
            b'{' | b'}' => {
                let n = self.quantos()?;
                let p = (0..n).map(|_| Ok((self.valor(f)?, self.valor(f)?))).collect::<R<_>>()?;
                Tipo::Tabela(p, if t == b'}' { Some(self.valor(f)?) } else { None })
            }
            b'o' | b'S' => {
                let c = self.simbolo()?;
                Tipo::Objeto(t, c, self.campos(f)?)
            }
            b'u' => Tipo::Bruto(self.simbolo()?, self.bytes()?),
            b'U' => Tipo::Feito(self.simbolo()?, self.valor(f)?),
            b'f' | b'c' | b'm' | b'M' => Tipo::Cru(t, self.bytes()?),
            b'l' => {
                let sinal = self.byte()?;
                let n = self.quantos()? * 2;
                let b = self.b.get(self.i..self.i + n).ok_or(CORTADO)?.to_vec();
                self.i += n;
                Tipo::Grande(sinal, b)
            }
            b'/' => Tipo::Regra(self.bytes()?, self.byte()?),
            _ => return Err("tipo que nao conheco"),
        };
        self.d.obj[eu].tipo = tipo;
        if extras {
            self.d.obj[eu].extras = Some(self.campos(f)?);
        }
        Ok(V::Obj(eu))
    }
}
pub fn le(b: &[u8]) -> R<Dados> {
    if !b.starts_with(&[4, 8]) {
        return Err("nao e Marshal");
    }
    let mut l = Leitor { b, i: 2, d: Dados::default() };
    l.d.raiz = Some(l.valor(FUNDO)?);
    if l.i != b.len() {
        return Err("sobrou arquivo");
    }
    Ok(l.d)
}

fn poe_int(s: &mut Vec<u8>, n: i32) {
    match n {
        0 => s.push(0),
        1..=122 => s.push((n + 5) as u8),
        -123..=-1 => s.push((n - 5) as u8),
        _ => {
            let (fim, b) = (if n > 0 { 0 } else { 0xff }, n.to_le_bytes());
            let tam = (1..4).find(|t| b[*t..].iter().all(|x| *x == fim)).unwrap_or(4);
            s.push(if n > 0 { tam as u8 } else { (tam as u8).wrapping_neg() });
            s.extend(&b[..tam]);
        }
    }
}
struct Escritor<'a> {
    d: &'a Dados,
    s: Vec<u8>,
    obj: Vec<Option<usize>>,
    simb: Vec<Option<usize>>,
    n: (usize, usize),
}
impl Escritor<'_> {
    fn bytes(&mut self, b: &[u8]) {
        poe_int(&mut self.s, b.len() as i32);
        self.s.extend(b);
    }
    fn simbolo(&mut self, i: usize) {
        let d = self.d;
        if let Some(n) = self.simb[i] {
            self.s.push(b';');
            return poe_int(&mut self.s, n as i32);
        }
        self.simb[i] = Some(self.n.0);
        self.n.0 += 1;
        self.s.push(b':');
        self.bytes(&d.simb[i]);
    }
    fn campos(&mut self, c: &[(usize, V)]) {
        poe_int(&mut self.s, c.len() as i32);
        for (n, v) in c {
            self.simbolo(*n);
            self.valor(v);
        }
    }
    fn valor(&mut self, v: &V) {
        let d = self.d;
        let i = match v {
            V::Nil => return self.s.push(b'0'),
            V::Sim(x) => return self.s.push(if *x { b'T' } else { b'F' }),
            V::Int(n) => {
                self.s.push(b'i');
                return poe_int(&mut self.s, *n);
            }
            V::Simb(i) => return self.simbolo(*i),
            V::Obj(i) => *i,
        };
        if let Some(n) = self.obj[i] {
            self.s.push(b'@');
            return poe_int(&mut self.s, n as i32);
        }
        self.obj[i] = Some(self.n.1);
        self.n.1 += 1;
        let o = &d.obj[i];
        if o.extras.is_some() {
            self.s.push(b'I');
        }
        for (m, c) in &o.marcas {
            self.s.push(*m);
            self.simbolo(*c);
        }
        match &o.tipo {
            Tipo::Texto(b) => {
                self.s.push(b'"');
                self.bytes(b);
            }
            Tipo::Lista(l) => {
                self.s.push(b'[');
                poe_int(&mut self.s, l.len() as i32);
                l.iter().for_each(|x| self.valor(x));
            }
            Tipo::Tabela(p, falta) => {
                self.s.push(if falta.is_some() { b'}' } else { b'{' });
                poe_int(&mut self.s, p.len() as i32);
                for (a, b) in p {
                    self.valor(a);
                    self.valor(b);
                }
                falta.iter().for_each(|x| self.valor(x));
            }
            Tipo::Objeto(t, c, campos) => {
                self.s.push(*t);
                self.simbolo(*c);
                self.campos(campos);
            }
            Tipo::Bruto(c, b) => {
                self.s.push(b'u');
                self.simbolo(*c);
                self.bytes(b);
            }
            Tipo::Feito(c, x) => {
                self.s.push(b'U');
                self.simbolo(*c);
                self.valor(x);
            }
            Tipo::Cru(t, b) => {
                self.s.push(*t);
                self.bytes(b);
            }
            Tipo::Grande(sinal, b) => {
                self.s.extend([b'l', *sinal]);
                poe_int(&mut self.s, b.len() as i32 / 2);
                self.s.extend(b);
            }
            Tipo::Regra(b, op) => {
                self.s.push(b'/');
                self.bytes(b);
                self.s.push(*op);
            }
        }
        if let Some(c) = &o.extras {
            self.campos(c);
        }
    }
}
pub fn grava(d: &Dados) -> Vec<u8> {
    let mut e = Escritor { d, s: vec![4, 8], obj: vec![None; d.obj.len()], simb: vec![None; d.simb.len()], n: (0, 0) };
    if let Some(r) = &d.raiz {
        e.valor(r);
    }
    e.s
}

#[cfg(test)]
#[path = "marshal_testes.rs"]
mod testes;
