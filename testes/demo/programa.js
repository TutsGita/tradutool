// Faz o papel da parte em Rust com jogos inventados, para ver e clicar na tela sem compilar nem abrir jogo.
import { LISTA, cena } from './arte.js';

const DIA = 86400000, agora = Date.now();
const FALAS = [
  ['The ferry won\'t come back tonight.', 'A balsa não volta mais hoje.'],
  ['Someone left the lamp burning.', 'Alguém deixou a lamparina acesa.'],
  ['You should not be here alone.', 'Você não devia estar aqui sozinho.'],
  ['I kept your letter all these years.', 'Guardei sua carta todos esses anos.'],
  ['Do you hear the bell under the water?', 'Está ouvindo o sino debaixo da água?'],
  ['Take the old key and go upstairs.', 'Pegue a chave antiga e suba.'],
  ['The captain never speaks about the storm.', 'O capitão nunca fala da tempestade.'],
  ['We still have time before sunrise.', 'Ainda temos tempo antes do amanhecer.'],
];
const NOVAS = [
  'Who turned off the lights?', 'The bridge is closed until morning.', 'I found this map in the attic.',
  'Stay close and keep quiet.', 'My sister used to live here.', 'The train leaves in five minutes.',
  'Nobody has opened that door in years.', 'We need more wood for the fire.', 'Your hands are cold.',
  'I will wait for you by the river.', 'The music stopped all of a sudden.', 'Tell me what you saw last night.',
];
const MUDA = {
  farol: { total: 2114, feitas: 2114, aplicado: true, favorito: true, ultimo: agora - DIA },
  bosque: { idiomas: ['portuguese'], total: 860, feitas: 860, aplicado: true, ultimo: agora - 3 * DIA },
  cidade: { motor: 'unity', total: 412, feitas: 412, aplicado: true, favorito: true, ultimo: agora - 9 * DIA },
  duna: { motor: 'rpgmaker', versao: 'MZ', total: 3050, feitas: 1281, aplicado: true, ultimo: agora - 12 * DIA },
  fundo: { motor: 'rgss', versao: 'VX Ace', total: 1733, feitas: 1733, aplicado: true },
  norte: {},
  colina: { motor: 'rpgmaker', versao: 'MV', total: 940, feitas: 940, aplicado: true },
  orbita: { motor: 'outro', motivo: 'Este jogo não abre por dentro.', tela: true },
};
const jogos = LISTA.map(([id, nome]) => ({
  id, nome, pasta: '', exe: '', motor: 'renpy', versao: '8', motivo: null, aplicado: false, total: 0, feitas: 0, idiomas: [],
  de: 'auto', original: false, fonte: false, encolher: false, urm: false, editor: false, capa: 'arte', tela: false,
  favorito: false, ultimo: 0, ...MUDA[id],
}));
const textos = Object.fromEntries(jogos.map(j => [j.id, {
  t: j.feitas ? Object.fromEntries(FALAS) : {}, manuais: [], nomes: { Captain: 'Capitão' }, fontes: [], marcas: null,
}]));
const acha = id => jogos.find(j => j.id === id);
const muda = (id, o) => ({ ...Object.assign(acha(id), o) });
const vazio = new ArrayBuffer(0);
const nao = () => { throw 'Isto é só uma demonstração da tela: aqui nenhum jogo abre de verdade.'; };

const COMANDOS = {
  comeco: () => ({ jogos: jogos.map(j => ({ ...j })), memoria: 16, nucleos: 8, processos: 1 }),
  pc: () => ({ versao: '0.9.0', windows: '10.0.26100', navegador: '140.0', usuario: 'Fulano' }),
  opcoes: () => null,
  textos: ({ id }) => structuredClone(textos[id]),
  ler: async ({ id }) => {
    await new Promise(r => setTimeout(r, 400));
    const l = [...Object.keys(textos[id].t), ...NOVAS];
    muda(id, { total: l.length });
    return l;
  },
  guardar: ({ id, pares }) => { for (const [o, p] of pares) textos[id].t[o] = p; },
  aplicar: ({ id, total }) => muda(id, { aplicado: true, total, feitas: total }),
  opcao: ({ id, chave, valor }) => muda(id, { [chave]: valor }),
  favorito: ({ id, valor }) => muda(id, { favorito: valor }),
  corrigir: ({ id, original, nova }) => { textos[id].t[original] = nova; },
  nomes: ({ id, nomes }) => {
    textos[id].nomes = nomes;
    return [];
  },
  jogar: ({ id }) => muda(id, { ultimo: Date.now() }),
  restaurar: ({ id }) => muda(id, { aplicado: false }),
  tirar: ({ id }) => {
    jogos.splice(jogos.indexOf(acha(id)), 1);
    return false;
  },
  capa: () => vazio,
  imagem: ({ id, tipo }) => tipo === 'arte' ? cena(id) : vazio,
  guardar_capa: ({ id, tipo }) => muda(id, { capa: tipo }),
  modelo: async ({ par, peca }) => (await fetch(`/modelo/${par}/${peca}`)).arrayBuffer(),
  urm_falta: () => 'O mod URM não vem com o programa.',
  escolher_varios: () => ({ jogos: jogos.map(j => ({ ...j })), novos: 0, fora: 2 }),
  editor_trocados: () => false,
  busca_estado: () => ({ aberto: false }),
  tela_para: () => null,
  tela_mostra: () => null,
};
const janela = { toggleMaximize() {}, minimize() {}, close() {} };
window.__TAURI__ = {
  core: { invoke: async (c, a = {}) => (COMANDOS[c] ?? nao)(a) },
  event: { listen() {} },
  window: { getCurrentWindow: () => janela },
  webview: { getCurrentWebview: () => ({ onDragDropEvent() {} }) },
};
await import('/tela.js');
