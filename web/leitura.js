// Traducao pela tela: arruma o que o leitor do Windows devolveu e junta as linhas em frases. Nao fala com o programa.
import { serve, fixo, idioma, lingua } from './texto.js';

const JA = /[\u3040-\u30ff\u4e00-\u9fff]/g;
const LETRA_JA = '[\\u3000-\\u30ff\\u4e00-\\u9fff\\uff00-\\uffef]';
const SEM_ESPACO = new RegExp(`(?<=${LETRA_JA}) +(?=${LETRA_JA})`, 'g');
const conta = (s, r) => (s.match(r) ?? []).length;

/** Conserta os enganos comuns: "0h" por "Oh", "l..." por "I...", bolinhas por reticencias. */
export function limpa(t) {
  return t.replace(SEM_ESPACO, '')
    .replace(/セープ/g, 'セーブ')
    .replace(/(?<=[\u3040-\u30ff\u4e00-\u9fff、。]) *L[Il1](?![a-zA-Z]) */g, 'い')
    .replace(/(?<=[\u3040-\u30ff\u4e00-\u9fff]) *([?!])/g, (m, s) => (s === '?' ? '？' : '！'))
    .replace(/[•·・]{2,}/g, '...')
    .replace(/(^|[^\w])0h(?=[^\w]|$)/g, '$1Oh')
    .replace(/(^|[^\w])Il(?=m\s)/g, "$1I'")
    .replace(/(^|[^\w])[l|](?='|\.\.|\s+[a-z])/g, (m, a) => a + 'I')
    .replace(/(?<=[a-z])€|€(?=[a-z])/g, 'e')
    .replace(/\b([A-Z][a-z]{2,})E\b/g, '$1e')
  // o apostrofo sai como "l": "hels", "Youlre", "donlt"
    .replace(/\b(he|she|it|that|what|who|where|there|here|let)ls\b/gi, "$1's")
    .replace(/\b(you|we|they)lre\b/gi, "$1're")
    .replace(/\b(you|we|they|she|it)lll?\b/gi, (m, a) => (/^(well|shell)$/i.test(m) ? m : a + "'ll"))
    .replace(/\b(do|did|does|is|was|were|are|ca|wo|would|could|should|have|has|had)nlt\b/gi, "$1n't")
    .trim();
}

/** Se o texto merece traducao. Desenho de fundo vira "co", "zoo" e sinais soltos. */
export function vale(t) {
  if (fixo(t) !== undefined) return true;
  if (!serve(t)) return false;
  const visiveis = conta(t, /\S/g);
  if (idioma(t) === 'ja') return conta(t, JA) > 1 && conta(t, JA) * 2 > visiveis;
  const palavras = t.match(/[A-Za-zÀ-ÿ']{2,}/g) ?? [], letras = palavras.join('').length;
  if (letras < 4 || letras * 2 < visiveis) return false;
  return !/[ãõ]|ç[ãõa-z]|(?<![\wà-ÿ])(voc[êe]|tamb[ée]m|isso|uma|seu|sua)(?![\wà-ÿ])/i.test(t) && lingua([t]) !== 'pt';
}

/** A linha de baixo continua a de cima? Fala continua; item de menu e nome de quem fala, nao. */
function continua(a, b, larga) {
  const alto = Math.min(a.r[3], b.r[3]), vao = b.r[1] - (a.r[1] + a.r[3]);
  if (vao > alto * 0.75 || vao < -alto * 0.5 || Math.max(a.r[3], b.r[3]) > alto * 1.6) return false;
  const perto = Math.abs(a.r[0] - b.r[0]) < alto * 1.5, meio = Math.abs(a.r[0] + a.r[2] / 2 - b.r[0] - b.r[2] / 2) < alto * 1.5;
  if (!perto && !meio) return false;
  if (/^[a-zà-ÿ]/.test(b.t) || /[,、]$/.test(a.t)) return true;
  const ja = idioma(a.t) === 'ja', longa = ja ? a.t.length > 9 : a.t.split(/\s+/).length > 3;
  return longa && a.r[2] >= larga * 0.6;
}

/** Junta as linhas em blocos: {t, r: [x, y, largura, altura], alt, fim, centro}. `fim` e ate onde o texto pode crescer. */
export function blocos(linhas, largura) {
  const ls = linhas.map(l => ({ ...l, t: limpa(l.t) })).sort((a, b) => a.r[1] - b.r[1] || a.r[0] - b.r[0]), grupos = [];
  for (const l of ls) {
    const g = grupos.find(g => continua(g.at(-1), l, Math.max(l.r[2], ...g.map(x => x.r[2]))));
    if (g) g.push(l); else grupos.push([l]);
  }
  const feitos = grupos.map(g => {
    const x = Math.min(...g.map(l => l.r[0])),
      y = g[0].r[1],
      x2 = Math.max(...g.map(l => l.r[0] + l.r[2])),
      y2 = Math.max(...g.map(l => l.r[1] + l.r[3]));
    const t = g.reduce((s, l) => s + (!s || idioma(s.at(-1)) === 'ja' || /[\u3000-\u303f\uff00-\uffef]$/.test(s) ? '' : ' ') + l.t, '');
    return {
      t,
      r: [x, y, x2 - x, y2 - y],
      alt: Math.round(g.reduce((s, l) => s + l.r[3], 0) / g.length),
      centro: Math.abs(x + x2 - largura) < largura * 0.06
    };
  });
  for (const b of feitos) {
    const ao_lado = feitos.filter(o => o !== b && o.r[0] > b.r[0] && o.r[1] < b.r[1] + b.r[3] && b.r[1] < o.r[1] + o.r[3]);
    b.fim = Math.min(largura, ...ao_lado.map(o => o.r[0])) - 8;
  }
  return feitos;
}
