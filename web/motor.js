// Distribui os textos entre processos do tradutor. Fala do jogo aberto passa na frente da fila.
import { separa, junta, serve, idioma, fixo, repetido, umIdioma, quebra, poucoJapones, lingua, emenda } from './texto.js';
import { br } from './br.js';
const chama = (c, a) => window.__TAURI__.core.invoke(c, a);
const pecas = {}, modelo = par => pecas[par] ??= Promise.all(
  ['model', 'lex', 'vocab'].map(peca => chama('modelo', { par, peca }))
).then(([model, shortlist, v]) => ({ model, shortlist, vocabs: [v] })).catch(e => {
  delete pecas[par];
  throw e;
});
export const recursos = { maximo: 2 };
let ops = [], fila = [], sono;
class Operario {
  constructor() {
    this.n = 0;
    this.espera = new Map();
    this.tem = {};
    this.livre = true;
    this.w = new Worker('motor/translator-worker.js');
    this.w.onmessage = ({ data: { id, result, error } }) => {
      const e = this.espera.get(id);
      this.espera.delete(id);
      error ? e[1](Error(error.message || 'Falha no tradutor.')) : e[0](result);
    };
    this.w.onerror = e => {
      this.morto = true;
      for (const x of this.espera.values()) x[1](Error('O tradutor parou. Escolha menos núcleos em Opções. ' + (e.message ?? '')));
      this.espera.clear();
    };
  }
  pede(name, ...args) {
    return new Promise((s, n) => {
      const id = ++this.n;
      this.espera.set(id, [s, n]);
      this.w.postMessage({ id, name, args });
    });
  }
  carrega(par) {
    return this.tem[par] ??= modelo(par).then(m => this.pede('loadTranslationModel', { from: par.slice(0, 2), to: par.slice(2) }, m));
  }
  async faz({ de, html, textos }) {
    await (this.ini ??= this.pede('initialize', { cacheSize: 0 }));
    if (de !== 'en') await this.carrega(de + 'en');
    await this.carrega('enpt');
    const en = { from: 'en', to: 'pt' };
    return (await this.pede(
      'translate',
      { models: de !== 'en' ? [{ from: de, to: 'en' }, en] : [en], texts: textos.map(text => ({ text, html })) }
    )).map(r => r.target.text);
  }
}
function anda() {
  clearTimeout(sono);
  ops = ops.filter(o => !o.morto);
  while (ops.length > recursos.maximo) {
    const i = ops.findIndex(o => o.livre);
    if (i < 0) break;
    ops.splice(i, 1)[0].w.terminate();
  }
  while (fila.length) {
    // com o jogo aberto basta um processo
    let o = ops.find(x => x.livre);
    if (!o) {
      if (ops.length >= (fila[0].urgente ? 1 : recursos.maximo)) return;
      ops.push(o = new Operario());
    }
    const l = fila.shift();
    o.livre = false;
    o.faz(l).then(l.ok, e => {
      o.morto = true;
      o.w.terminate();
      l.nao(e);
    }).finally(() => {
      o.livre = true;
      anda();
    });
  }
  if (ops.every(o => o.livre)) sono = setTimeout(descansa, 180000); // devolve a memoria depois de 3 minutos parado
}
export const ajusta = () => anda();
/** Devolve a memoria (cada processo chega a 0,55 GB), se ninguem estiver traduzindo. */
export function descansa() {
  if (fila.length || !ops.every(o => o.livre)) return;
  ops.forEach(o => o.w.terminate());
  ops = [];
  for (const k in pecas) delete pecas[k];
}
const lote = (l, urgente) => new Promise((ok, nao) => {
  const x = { ...l, urgente, ok, nao };
  urgente ? fila.unshift(x) : fila.push(x);
  anda();
});

/** Lingua de origem do lote. Com poucos textos nao da para adivinhar espanhol: "Press Y" pareceria um. */
export const origem = (l, op) => op.de && op.de !== 'auto' ? op.de : l.length > 5 && lingua(l) === 'es' ? 'es' : 'auto';
/** RPG Maker: numa caixa com varias frases, cada linha vai sozinha; senao os sinais trocam de linha. */
export async function porLinha(textos, op, cada, faz) {
  const varias = new Map(), dona = new Map(), simples = new Set(), saida = new Map(), feito = new Map();
  for (const o of new Set(textos)) {
    const l = emenda(umIdioma(o)).split('\n');
    if (l.length > 1) {
      varias.set(o, { l, falta: new Set(l) });
      for (const x of new Set(l)) (dona.get(x) ?? dona.set(x, []).get(x)).push(o);
    } else simples.add(o);
  }
  // em blocos de caixas, para "Parar" ou uma queda nao perder caixa meio pronta
  const todas = [...new Set(textos)],
    jeito = { ...op, linhas: true, de: origem(todas, op), solto: !op.urgente && op.de !== 'ja' && poucoJapones(todas) };
  for (let i = 0; i < todas.length && !op.parou?.(); i += 500) await faz([...new Set([
    ...todas.slice(i, i + 500).filter(o => simples.has(o)),
    ...todas.slice(i, i + 500).flatMap(o => varias.get(o)?.l ?? [])
  ])].filter(x => !feito.has(x)), jeito, p => {
    const pronto = p.filter(([o]) => simples.has(o));
    for (const [o, t] of p) feito.set(o, t);
    for (const [o] of p) for (const d of dona.get(o) ?? []) {
      const v = varias.get(d);
      v.falta.delete(o);
      if (!v.falta.size) pronto.push([d, v.l.map(x => feito.get(x)).join('\n')]);
    }
    pronto.forEach(([o, t]) => saida.set(o, t));
    if (pronto.length) cada(pronto);
  });
  return saida;
}
/**
 * Traduz uma lista; `cada(pares)` recebe os prontos. op = {de, nomes, marcas, urgente, parou};
 * `marcas` so existe em RPG Maker, que quebra as linhas sozinho */
export async function traduz(textos, op = {}, cada = () => {}) {
  if (op.marcas && !op.linhas) return porLinha(textos, op, cada, traduz);
  const nomes = Object
    .entries(op.nomes ?? {})
    .filter(([a]) => a.length > 1)
    .map(([a, b]) => [a, b, new RegExp(`(?<![A-Za-z])${a.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(?![A-Za-z])`)]),
    marcas = op.marcas && new Set(op.marcas),
    G = {},
    prontos = [],
    saida = new Map();
  const entrega = p => {
    p.forEach(([o, t]) => saida.set(o, t));
    if (p.length) cada(p);
  };
  const fala = origem([...textos], op), arruma = o => marcas ? emenda(umIdioma(o)) : umIdioma(o);
  const solto = op.solto ?? (!op.urgente && op.de !== 'ja' && poucoJapones(textos));
  for (const o of new Set(textos)) {
    if (solto && idioma(umIdioma(o)) === 'ja') {
      prontos.push([o, o]);
      continue;
    }
    const n = op.nomes?.[o.trim()], f = n ? o.replace(o.trim(), n) : fixo(o) ?? (serve(o, marcas) ? undefined : o);
    if (f !== undefined) {
      prontos.push([o, f]);
      continue;
    }
    const u = arruma(o),
      p = separa(u, marcas),
      de = idioma(u) === 'ja' && (fala === 'auto' || fala === 'ja') ? 'ja' : fala === 'es' ? 'es' : 'en',
      m = p.cods.length ? undefined : fixo(p.html);
    if (m !== undefined) {
      prontos.push([o, p.antes + m + p.depois]);
      continue;
    }
    (G[de + (p.cods.length ? 1 : 0)] ??= []).push({ o, p });
  }
  entrega(prontos);
  const limpo = x => x.p.cods.length ? x.p.html : x.p.html.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&');
  // sem codigo no meio o texto nao vai como html: escapa os sinais na volta para o juntador nao confundir
  const monta = (x, t) => {
    const r = br(junta(x.p, x.p.cods.length ? t : t.replace(/&/g, '&amp;').replace(/</g, '&lt;')));
    return marcas ? r : quebra(r, umIdioma(x.o));
  };
  const tarefas = [];
  for (const k in G) {
    const v = G[k].sort((a, b) => a.p.html.length - b.p.html.length), de = k.slice(0, 2), html = k[2] === '1';
    for (let i = 0; i < v.length; i += 24) { const g = v.slice(i, i + 24);
      tarefas.push(async () => {
        if (op.parou?.()) return;
        const r = await lote({ de, html, textos: g.map(limpo) }, op.urgente), sai = [], refaz = [];
        g.forEach((x, n) => {
          const t = monta(x, r[n]);
          const falta = nomes.find(([, b, r]) => !t.includes(b) && r.test(x.o));
          if (falta) refaz.push([x, falta, t]); else sai.push([x.o, repetido(t, x.o) ? x.o : t]);
        });
        if (refaz.length) { // o nome foi traduzido ("Crane" virou "Guindaste"): repete com um nome que o tradutor nao mexe
          const q = await lote({ de, html, textos: refaz.map(([x, [a]]) => limpo(x).replaceAll(a, 'Marcos')) }, op.urgente);
          refaz.forEach(([x, [, b], t], n) => {
            const s = monta(x, q[n]);
            sai.push([x.o, s.includes('Marcos') ? s.replaceAll('Marcos', b) : t]);
          });
        }
        entrega(sai);
    }); }
  }
  // poucas tarefas na mao de cada vez, para "Parar" responder logo
  let i = 0;
  await Promise.all(Array.from({ length: op.urgente ? 1 : recursos.maximo }, async () => {
    while (i < tarefas.length) try { await tarefas[i++](); } catch (e) {
      i = tarefas.length;
      throw e;
    }
  }));
  return saida;
}
