import test from 'node:test';
import assert from 'node:assert/strict';
import { busca, recado } from '../web/busca.js';

test('recado da busca acompanha quantos lugares restam', () => {
  assert.match(recado(null), /Digite um número/);
  assert.match(recado(0, '50'), /Não achei 50/);
  assert.match(recado(1234, '50'), /1\.234 lugares.*mude esse valor no jogo/);
  assert.match(recado(20, '50'), /Restaram 20/);
  assert.match(recado(1, '50'), /só um lugar/);
});

/** Tela de mentira: guarda so o que busca.js escreve. */
function tela() {
  const e = {};
  const novo = () => ({
    textContent: '', value: '', hidden: false, disabled: false,
    classList: { toggle() {} }, focus() {}, select() {},
  });
  globalThis.document = { querySelector: s => (e[s] ??= novo()) };
  return e;
}
const respira = () => new Promise(r => setTimeout(r, 5));

const abertas = [];
test.afterEach(() => abertas.splice(0).forEach(b => b.sai()));

/** Abre a tela com respostas controladas: `espera` guarda o que ainda nao respondeu. */
function abre(estado = { aberto: true, quantos: null }) {
  const e = tela(), espera = [], avisos = [];
  let id = 'A';
  const b = busca({
    jogo: () => ({ id }),
    avisa: t => avisos.push(t),
    tenta: f => f().catch(x => avisos.push(String(x))),
    abre: () => new Promise((ok, erro) => espera.push({ ok, erro })),
    chama: (nome, dados) => {
      if (nome === 'busca_estado') return Promise.resolve(estado);
      if (nome === 'busca_zera') return Promise.resolve();
      return new Promise((ok, erro) => espera.push({ ok, erro, nome, dados }));
    },
  });
  abertas.push(b);
  const manda = (form, campo, valor) => {
    e[campo].value = valor;
    e[form].onsubmit({ preventDefault() {} });
  };
  return { e, espera, avisos, b, manda, vai: x => {
    b.sai();
    id = x;
    b.entra();
  } };
}

test('procura de um jogo não aparece na tela do outro', async () => {
  const t = abre();
  t.b.entra();
  await respira();
  t.manda('#bu-form', '#bu-valor', '50');
  assert.equal(t.e['#bu-vai'].disabled, true);
  t.vai('B');
  await respira();
  assert.equal(t.e['#bu-vai'].disabled, false, 'B já pode procurar');
  t.manda('#bu-form', '#bu-valor', '70');
  t.espera[0].erro('parada');
  await respira();
  assert.equal(t.e['#bu-vai'].disabled, true, 'o fim da procura de A não solta a de B');
  assert.deepEqual(t.avisos, []);
  t.espera[1].ok(3);
  await respira();
  assert.match(t.e['#bu-recado'].textContent, /Restaram 3/);
});

test('mudança que termina depois da troca de jogo não mexe no outro', async () => {
  const t = abre({ aberto: true, quantos: 2 });
  t.b.entra();
  await respira();
  t.manda('#bu-novo', '#bu-quero', '999');
  t.vai('B');
  await respira();
  t.espera[0].ok(2);
  await respira();
  assert.equal(t.e['#bu-valor'].value, '');
  assert.deepEqual(t.avisos, []);
});

test('abrir um jogo não deixa o outro como abrindo', async () => {
  const t = abre({ aberto: false, quantos: null });
  t.b.entra();
  await respira();
  t.e['#bu-abre'].onclick();
  assert.match(t.e['#bu-estado'].textContent, /Abrindo/);
  t.vai('B');
  await respira();
  assert.match(t.e['#bu-estado'].textContent, /fechado/);
  assert.equal(t.e['#bu-abre'].hidden, false);
});
