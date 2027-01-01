// capa de cada jogo: arte dos arquivos, foto da janela ou icone sobre uma cor
const chama = (c, a) => window.__TAURI__.core.invoke(c, a), urls = {}, espera = {};
const MIUDAS = /^(Of|The|And|A|An|In|On|To|For|From|With|At)$/;
/** "TheColorOfRain-1.2-pc" -> "The Color of Rain" */
export const titulo = n => n
  .replace(/[-_ ]v?\d+(\.\d+)+.*$/i, '')
  .replace(/[-_](pc|win|windows|win64|win32)$/i, '')
  .replace(/[_-]+/g, ' ')
  .replace(/([a-zà-ÿ])([A-ZÀ-Þ])/g, '$1 $2')
  .trim()
  .split(' ')
  .map((p, i, l) => i && i < l.length - 1 && MIUDAS.test(p) ? p.toLowerCase() : p)
  .join(' ');
const conta = v => {
  let s = 0, q = 0, cor = 0;
  const n = v.length / 4;
  for (let i = 0; i < v.length; i += 4) {
    const l = v[i] * .3 + v[i + 1] * .59 + v[i + 2] * .11;
    s += l;
    q += l * l;
    cor += Math.max(v[i], v[i + 1], v[i + 2]) - Math.min(v[i], v[i + 1], v[i + 2]);
  }
  return { claro: Math.sqrt(Math.max(0, q / n - (s / n) ** 2)), cor: cor / n };
};
/** Quase uma cor so: tela preta, branca ou fundo vazio. */
export const lisa = v => conta(v).claro < 9;

const hsl = (h, s, l) => {
  const a = s * Math.min(l, 1 - l), f = n => {
    const k = (n + h / 30) % 12;
    return Math.round(255 * (l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1))));
  };
  return [f(0), f(8), f(4)];
};
const lum = c => {
  const v = c.map(x => (x /= 255) <= .03928 ? x / 12.92 : ((x + .055) / 1.055) ** 2.4);
  return .2126 * v[0] + .7152 * v[1] + .0722 * v[2];
};
/** Cor de destaque tirada da capa: `cheia` para o botao, `letra` por cima dela, `clara` para texto e foco no escuro. */
export function destaque(v) {
  const caixa = Array(36).fill(0), som = Array(36).fill(0);
  let peso = 0;
  for (let i = 0; i < v.length; i += 4) {
    const [r, g, b] = [v[i], v[i + 1], v[i + 2]], m = Math.max(r, g, b), c = m - Math.min(r, g, b);
    if (c < 24) continue;
    const h = ((m === r ? (g - b) / c : m === g ? 2 + (b - r) / c : 4 + (r - g) / c) * 60 + 360) % 360, k = Math.floor(h / 10) % 36;
    caixa[k] += c;
    som[k] += c * (h - k * 10);
    peso += c;
  }
  const viz = caixa.map((x, i) => x + (caixa[(i + 35) % 36] + caixa[(i + 1) % 36]) / 2),
    k = viz.indexOf(Math.max(...viz)),
    h = peso ? k * 10 + som[k] / (caixa[k] || 1) : 260,
    viva = Math.min(1, peso / (v.length / 4) / 30),
    s = peso < 600 ? .03 : .34 + viva * .36;
  // azul e roxo somem no fundo escuro
  let l = .5, cheia = hsl(h, s, l), letra = [255, 255, 255];
  const branco = () => 1.05 / (lum(cheia) + .05);
  while (branco() < 4.6 && l > .4) cheia = hsl(h, s, l -= .01);
  while ((lum(cheia) + .05) / .0565 < 2.6 && l < .7) cheia = hsl(h, s, l += .01);
  if (branco() < 4.6 || s < .1) {
    cheia = hsl(h, s, s < .1 ? .9 : .66);
    letra = hsl(h, Math.min(s, .4), .09);
  }
  return { h, cheia, letra, clara: hsl(h, Math.min(1, s + .1), .8) };
}

/** Leva o brilho do fundo sempre para o mesmo ponto: a arte aparece e o texto por cima continua legivel. */
export function regula(v) {
  const m = [];
  for (let i = 0; i < v.length; i += 4) m.push(Math.max(v[i], v[i + 1], v[i + 2]));
  const alto = m.sort((a, b) => a - b)[Math.floor(m.length * .97)] || 1, k = Math.min(2.2, 95 / alto);
  for (let i = 0; i < v.length; i++) if (i % 4 < 3) v[i] = Math.min(105, v[i] * k);
  return v;
}

/** Quanto da luz da arte fica no topo da tela: capa clara demais apagaria o titulo e os botoes da janela. */
export function brilho(v) {
  const m = [];
  for (let i = 0; i < v.length; i += 4) m.push(Math.max(v[i], v[i + 1], v[i + 2]));
  m.sort((a, b) => a - b);
  return Math.min(1, 165 / (m[Math.floor(m.length * .9)] || 1));
}

const tela = (l, a) => {
  const c = document.createElement('canvas');
  c.width = l;
  c.height = a;
  return [c, c.getContext('2d', { willReadFrequently: true })];
};
const amostra = im => {
  const [, x] = tela(32, 32);
  x.drawImage(im, 0, 0, 32, 32);
  return x.getImageData(0, 0, 32, 32).data;
};
const crua = b => {
  if (b.byteLength < 9) return null;
  const d = new DataView(b), l = d.getUint32(0, true), a = d.getUint32(4, true), v = new Uint8ClampedArray(b.slice(8));
  for (let i = 0; i < v.length; i += 4) {
    const t = v[i];
    v[i] = v[i + 2];
    v[i + 2] = t;
  }
  return new ImageData(v, l, a);
};
const pega = async (id, tipo) => await chama('imagem', { id, tipo });
async function guarda(id, tipo, im) {
  const k = Math.min(1, 1600 / im.width, 1600 / im.height),
    [c, x] = tela(Math.max(1, Math.round(im.width * k)), Math.max(1, Math.round(im.height * k)));
  x.imageSmoothingQuality = 'high';
  x.drawImage(im, 0, 0, c.width, c.height);
  const b = await new Promise(r => c.toBlob(r, 'image/jpeg', .86)),
    j = await chama('guardar_capa', { id, tipo, dados: [...new Uint8Array(await b.arrayBuffer())] });
  await troca(id, b, tipo);
  return j;
}
async function troca(id, b, tipo) {
  // o fundo e uma copia minuscula ja desfocada: nao pesa na placa de video
  const im = await createImageBitmap(b), [c, x] = tela(240, 150), k = Math.max(260 / im.width, 170 / im.height);
  x.filter = `blur(${tipo === 'icone' ? 20 : 5}px) saturate(1.35)`;
  x.drawImage(im, (240 - im.width * k) / 2, (150 - im.height * k) * .3, im.width * k, im.height * k);
  const f = x.getImageData(0, 0, 240, 150);
  regula(f.data);
  x.putImageData(f, 0, 0);
  esquece(id);
  const larga = tipo !== 'icone' && im.width >= 600 && im.width >= im.height;
  const capa = URL.createObjectURL(b), fundo = c.toDataURL('image/jpeg', .8);
  urls[id] = { capa, fundo, arte: larga ? capa : fundo, luz: larga ? brilho(amostra(im)) : 1, mini: miuda(im), cor: destaque(amostra(im)) };
}
/** Copia pequena da capa, para a lista nao guardar dezenas de imagens grandes na memoria. */
function miuda(im) {
  const [c, x] = tela(90, 120), k = Math.max(90 / im.width, 120 / im.height);
  x.imageSmoothingQuality = 'high';
  x.drawImage(im, (90 - im.width * k) / 2, (120 - im.height * k) * .25, im.width * k, im.height * k);
  return c.toDataURL('image/jpeg', .85);
}
const abre = b => createImageBitmap(new Blob([b])).catch(() => null);

async function doDesenho(id) {
  const p = await pega(id, 'desenho'), im = p.byteLength ? await abre(p) : null;
  if (!im) return crua(await pega(id, 'icone'));
  const [, y] = tela(im.width, im.height);
  y.drawImage(im, 0, 0);
  return y.getImageData(0, 0, im.width, im.height);
}
/** Icone no centro de uma cor tirada dele. */
async function doIcone(id) {
  const d = await doDesenho(id);
  const [c, x] = tela(720, 720);
  let m = -1, h = parseInt(id.slice(0, 4), 16) % 360;
  if (d) for (let i = 0; i < d.data.length; i += 4 * Math.ceil(d.width / 64)) {
    const [r, g, b, a] = d.data.subarray(i, i + 4), t = Math.max(r, g, b), s = t - Math.min(r, g, b);
    if (a > 200 && s > 60 && s > m) {
      m = s;
      h = (t === r ? (g - b) / s : t === g ? 2 + (b - r) / s : 4 + (r - g) / s) * 60;
    }
  }
  x.fillStyle = `hsl(${h} 34% 40%)`;
  x.fillRect(0, 0, 720, 720);
  if (d) {
    const [i, y] = tela(d.width, d.height);
    y.putImageData(d, 0, 0);
    const k = 300 / Math.max(d.width, d.height);
    x.imageSmoothingEnabled = k < 2;
    x.imageSmoothingQuality = 'high';
    x.drawImage(i, 360 - d.width * k / 2, 360 - d.height * k / 2, d.width * k, d.height * k);
  }
  // disco desconectado: tenta de novo na proxima vez
  if (!d) {
    await troca(id, await new Promise(r => c.toBlob(r, 'image/jpeg', .86)), 'icone');
    return { capa: '' };
  }
  return guarda(id, 'icone', c);
}
export const url = id => urls[id];
export const esquece = id => {
  if (urls[id]) URL.revokeObjectURL(urls[id].capa);
  delete urls[id];
};
/** Prepara a capa; devolve o jogo se algo mudou. */
export const prepara = j => espera[j.id] ??= (async () => {
  try {
    if (j.capa) {
      const b = await chama('capa', { id: j.id });
      if (b.byteLength) {
        await troca(j.id, new Blob([b], { type: 'image/jpeg' }), j.capa);
        return j;
      }
    }
    const b = await pega(j.id, 'arte'), im = b.byteLength ? await abre(b) : null;
    return im && !lisa(amostra(im)) ? await guarda(j.id, 'arte', im) : await doIcone(j.id);
  } finally { delete espera[j.id]; }
})();
/** Na primeira abertura fotografa a janela do jogo algumas vezes e fica com a mais rica. */
export async function fotografa(j, existe, mudou) {
  let melhor = 0;
  for (const ms of [9000, 9000, 14000, 20000]) {
    await new Promise(r => setTimeout(r, ms));
    if (!existe()) return;
    const d = crua(await pega(j.id, 'foto'));
    if (!d) continue;
    const [c, x] = tela(d.width, d.height);
    for (let i = 3; i < d.data.length; i += 4) d.data[i] = 255;
    x.putImageData(d, 0, 0);
    const a = amostra(c), q = conta(a), nota = q.claro + q.cor / 2;
    if (!lisa(a) && nota > melhor * 1.25) {
      melhor = nota;
      if (existe()) mudou(await guarda(j.id, 'foto', c));
    }
  }
}
export async function escolhe(id) {
  const b = await chama('escolher_capa');
  if (!b.byteLength) return null;
  const im = await abre(b);
  if (!im) throw 'Não consegui abrir essa imagem. Tente uma em PNG ou JPG.';
  return guarda(id, 'sua', im);
}
