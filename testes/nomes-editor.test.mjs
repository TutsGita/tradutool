import test from 'node:test';
import assert from 'node:assert/strict';

const { legivel, numero } = await import('../web/editor.js');
test('nome de variável vira frase para traduzir', () => {
  assert.equal(legivel('mainPlot'), 'main plot');
  assert.equal(legivel('lampara_Azul'), 'lampara Azul');
  assert.equal(legivel('<Global> PUERTO'), 'PUERTO');
  assert.equal(legivel('BARCO_UPS'), 'BARCO UPS');
});
test('número como a pessoa digita', () => {
  assert.equal(numero('1.500'), 1500);
  assert.equal(numero(' -3 '), -3);
  for (const s of ['', 'abc', '1,5', '--2']) assert.equal(numero(s), null, s);
});
