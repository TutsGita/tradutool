import test from 'node:test';
import assert from 'node:assert/strict';
import { leitor } from '../web/leitor.js';

function monta({ motivo = 'x', t = {}, aoLigar } = {}) {
  const pedidos = [], traduzidas = [], vistas = [], guardadas = { ...t };
  const chama = async (c, a) => {
    pedidos.push([c, a]);
    if (c === 'tela_liga') await aoLigar?.(le);
    if (c === 'textos') return { t: a.id === 'a' ? { ...guardadas } : {}, nomes: {} };
    if (c === 'guardar' && a.id === 'a') Object.assign(guardadas, Object.fromEntries(a.pares));
  };
  const traduz = async l => {
    traduzidas.push(...l);
    return new Map(l.map(x => [x, x === 'Nova York' ? x : 'PT ' + x]));
  };
  const le = leitor({ chama, traduz, jogo: () => ({
    motivo,
    de: 'auto'
  }), nomes: async () => ({}), viu: (id, p) => vistas.push(...p), avisa: e => {
    throw e;
  }, pinta() {} });
  const mostrados = () => pedidos.filter(p => p[0] === 'tela_mostra').map(p => p[1].blocos.map(b => b.t));
  return { le, pedidos, traduzidas, vistas, guardadas, mostrados };
}
const fala = (t, y = 800) => ({ r: [300, y, 600, 30], t });
const lida = (...linhas) => ({ tipo: 'linhas', id: 'a', vez: 1, largura: 1920, linhas });

test('texto igual não é traduzido de novo', async () => {
  const m = monta();
  await m.le.liga('a');
  await m.le.recebe(lida(fala('Good morning, my friend.')));
  await m.le.recebe(lida());
  await m.le.recebe(lida(fala('Good morning, my friend.')));
  assert.deepEqual(m.traduzidas, ['Good morning, my friend.']);
  assert.deepEqual(m.mostrados().at(-1), ['PT Good morning, my friend.']);
});
test('a correção feita à mão vale no lugar da tradução', async () => {
  const m = monta();
  await m.le.liga('a');
  await m.le.recebe(lida(fala('Good morning, my friend.')));
  m.guardadas['Good morning, my friend.'] = 'Bom dia, meu amigo.';
  await m.le.recebe(lida(fala('Good morning, my friend.')));
  assert.deepEqual(m.mostrados().at(-1), ['Bom dia, meu amigo.']);
});
test('fala que saiu da tela não volta quando a tradução atrasa', async () => {
  const m = monta();
  await m.le.liga('a');
  await Promise.all([m.le.recebe(lida(fala('The first line is here.'))), m.le.recebe(lida(fala('The second line is here.')))]);
  assert.ok(!m.mostrados().flat().includes('PT The first line is here.'));
  assert.deepEqual(m.mostrados().at(-1), ['PT The second line is here.']);
});
test('texto que a tradução não muda não ganha caixa', async () => {
  const m = monta();
  await m.le.liga('a');
  await m.le.recebe(lida(fala('Nova York')));
  assert.deepEqual(m.mostrados().at(-1), []);
});
test('no jogo traduzido por dentro, o que foi lido não entra nas falas dele', async () => {
  const m = monta({ motivo: null });
  await m.le.liga('a');
  await m.le.recebe(lida(fala('Stay away from the lake!')));
  assert.ok(!m.pedidos.some(p => p[0] === 'guardar'));
  assert.deepEqual(m.mostrados().at(-1), ['PT Stay away from the lake!']);
});
test('no jogo traduzido por dentro, vale a correção guardada e português não é traduzido de novo', async () => {
  const m = monta({ motivo: null, t: { 'Stay away from the lake!': 'Fique longe do lago!', 'Let us go': 'Vamos embora daqui' } });
  await m.le.liga('a');
  await m.le.recebe(lida(fala('Stay away from the lake!', 200), fala('Vamos embora daqui')));
  assert.deepEqual(m.mostrados().at(-1), ['Fique longe do lago!']);
  assert.deepEqual(m.traduzidas, []);
});
test('trocar de jogo no meio da tradução não mistura as falas', async () => {
  const m = monta();
  await m.le.liga('a');
  const atrasada = m.le.recebe(lida(fala('Good morning, my friend.')));
  await m.le.liga('b');
  await atrasada;
  await m.le.recebe({ ...lida(fala('Good morning, my friend.')), id: 'b' });
  assert.deepEqual(m.traduzidas, ['Good morning, my friend.', 'Good morning, my friend.']);
});
test('fala que ainda está sendo traduzida não é pedida outra vez', async () => {
  const m = monta();
  await m.le.liga('a');
  await Promise.all([
    m.le.recebe(lida(fala('The first line is here.'))),
    m.le.recebe(lida(fala('The first line is here.'), fala('Another one', 200)))
  ]);
  assert.deepEqual(m.traduzidas, ['The first line is here.', 'Another one']);
  assert.deepEqual(m.mostrados().at(-1).sort(), ['PT Another one', 'PT The first line is here.']);
});
test('aviso que chega antes de o pedido de ligar voltar não se perde', async () => {
  const m = monta({ aoLigar: le => le.recebe({ tipo: 'estado', id: 'a', estado: 'lendo' }) });
  await m.le.liga('a');
  assert.match(m.le.diz(), /^Lendo a tela/);
});
test('parado ou de outro jogo, ignora', async () => {
  const m = monta();
  await m.le.liga('b');
  await m.le.recebe(lida(fala('Good morning, my friend.')));
  await m.le.recebe({ tipo: 'estado', id: 'b', estado: 'fim' });
  assert.equal(m.le.lendo('b'), false);
  assert.deepEqual(m.traduzidas, []);
});
test('a lista de últimas falas só recebe o que acabou de aparecer', async () => {
  const m = monta();
  await m.le.liga('a');
  await m.le.recebe(lida(fala('New journey', 200)));
  await m.le.recebe(lida(fala('New journey', 200), fala('The door is locked.')));
  assert.deepEqual(m.vistas.map(v => v[0]), ['New journey', 'The door is locked.']);
});
