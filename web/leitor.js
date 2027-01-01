// Traducao pela tela, lado do programa: recebe o que foi lido na janela do jogo,
// traduz o que e novo e manda de volta para desenhar por cima.
import { blocos, vale } from './leitura.js';

const ESTADOS = {
  esperando: 'Esperando a janela do jogo.',
  lendo: 'Lendo a tela do jogo. F8 esconde ou mostra o português. Deixe o TraduTool aberto.',
  minimizado: 'O jogo está minimizado.',
  cega: 'O Windows não está mostrando a imagem deste jogo. Se ele estiver em tela cheia, mude para janela nas opções dele.',
  cheia: 'O jogo está em tela cheia exclusiva, e nada aparece por cima dele.'
    + ' Nas opções do jogo, mude para janela ou tela cheia sem bordas.',
};
const simples = t => t.toLowerCase().replace(/\s+/g, ' ').trim();
const igual = (a, b) => simples(a) === simples(b);

/** `op`: chama, traduz, jogo(id), nomes(id), viu(id, pares), avisa e pinta, da tela principal. */
export function leitor({ chama, traduz, jogo, nomes, viu, avisa, pinta }) {
  let dono = null, estado = '', ultima = 0, antes = new Set();
  // de um jogo so: `sabidas` tem original e portugues; `voando`, o que ainda esta sendo traduzido;
  // `prontos`, o portugues que o jogo ja mostra
  let sabidas = new Map(), voando = new Map(), prontos = new Set();
  /** No jogo que so traduz pela tela, as falas lidas ficam guardadas e podem ser corrigidas. */
  const guarda = id => !!jogo(id)?.motivo;

  async function liga(id) {
    [dono, estado, sabidas, voando, prontos, antes] = [id, 'esperando', new Map(), new Map(), new Set(), new Set()];
    const meu = sabidas;
    try {
      if (!guarda(id)) {
        for (const [o, p] of Object.entries((await chama('textos', { id })).t)) {
          meu.set(o, p);
          prontos.add(simples(p));
        }
      }
      await chama('tela_liga', { id });
    } catch (e) {
      if (sabidas === meu) [dono, estado] = [null, ''];
      throw e;
    } finally {
      pinta();
    }
  }
  async function para() {
    [dono, estado] = [null, ''];
    await chama('tela_para');
    pinta();
  }
  /** Traduz o que falta. O que outra leitura ja pediu, so espera. */
  async function completa(id, textos, sei, indo) {
    const novas = textos.filter(t => !sei.has(t) && !indo.has(t));
    if (novas.length) {
      const pedido = (async () => {
        const r = await traduz(novas, { de: jogo(id)?.de, nomes: await nomes(id), urgente: true });
        for (const [o, p] of r) sei.set(o, p);
        const pares = [...r].filter(([o, p]) => p && !igual(o, p));
        if (guarda(id) && pares.length) await chama('guardar', { id, pares, salvar: false });
      })().finally(() => novas.forEach(t => indo.delete(t)));
      novas.forEach(t => indo.set(t, pedido));
    }
    await Promise.all(new Set(textos.map(t => indo.get(t)).filter(Boolean)));
  }

  async function linhas({ id, vez, largura, linhas: ls }) {
    const minha = ++ultima, [sei, indo, ja] = [sabidas, voando, prontos];
    const bs = blocos(ls, largura).filter(b => vale(b.t) && !ja.has(simples(b.t)));
    if (guarda(id)) for (const [o, p] of Object.entries((await chama('textos', { id })).t)) sei.set(o, p);
    const traduzidos = () => bs.filter(b => sei.get(b.t) && !igual(sei.get(b.t), b.t));
    const atual = () => minha === ultima && sei === sabidas && dono === id;
    const mostra = () => atual() && chama('tela_mostra', { vez, blocos: traduzidos().map(b => ({ ...b, t: sei.get(b.t) })) });
    await mostra();
    const textos = [...new Set(bs.map(b => b.t))];
    if (textos.some(t => !sei.has(t))) {
      await completa(id, textos, sei, indo);
      await mostra();
    }
    if (!atual()) return;
    const naTela = traduzidos().map(b => [b.t, sei.get(b.t)]), chegou = naTela.filter(([o]) => !antes.has(o));
    antes = new Set(naTela.map(([o]) => o));
    if (chegou.length) viu(id, chegou);
  }
  async function recebe(p) {
    if (p.id !== dono) return;
    if (p.tipo === 'linhas') return linhas(p).catch(avisa);
    if (p.estado === 'fim') return para();
    estado = p.estado;
    pinta();
  }
  return {
    liga,
    para,
    recebe,
    lendo: id => dono === id,
    diz: () => ESTADOS[estado] ?? '',
    atrapalha: () => estado === 'cega' || estado === 'cheia'
  };
}
