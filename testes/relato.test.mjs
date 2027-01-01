import test from 'node:test';
import assert from 'node:assert/strict';
import { anota, limpa, relato } from '../web/relato.js';

const CASOS = [
  ['Não consegui gravar C:\\Users\\Maria Silva\\Jogos\\Meu Jogo\\game.exe', 'Não consegui gravar [pasta]'],
  ['Falhou em "D:/Jogos da Maria/x" agora', 'Falhou em "[pasta]" agora'],
  ['C:\\Users\\Maria\\a.json: Acesso negado. (os error 5)', '[pasta] (os error 5)'],
  ['Veio de \\\\servidor\\maria\\jogos', 'Veio de [pasta]'],
  ['file:///C:/Users/Maria/x.js:12', '[pasta]'],
  ['O usuário MARIA não pode', 'O usuário [nome] não pode'],
  ['Mariana ficou', 'Mariana ficou'],
  ['O jogo Glass Woods fechou', 'O jogo [jogo] fechou'],
  ['http://127.0.0.1:51733/t recusou', 'http://127.0.0.1:51733/t recusou'],
];
for (const [suja, certa] of CASOS) {
  test(suja, () => assert.equal(limpa(suja, { usuario: 'Maria', jogos: ['Glass Woods'] }), certa));
}

test('relatório traz o que ajuda e nada pessoal', () => {
  const erros = [];
  anota(erros, new Error('Acesso negado em C:\\Users\\Maria\\save.dat'), new Date(2027, 0, 1, 9, 5));
  const r = relato({
    pc: { versao: '0.9.0', windows: '10.0.26300', navegador: '131.0', usuario: 'Maria', memoria: 15.8, nucleos: 8 },
    jogo: { nome: 'Glass Woods', pasta: 'C:\\Users\\Maria\\Glass Woods', exe: 'GlassWoods.exe', motor: 'renpy', versao: '8',
      aplicado: true, total: 10, feitas: 4, motivo: null, de: 'auto', urm: false, tela: false },
    jogos: [{ nome: 'Glass Woods' }],
    erros,
  });
  for (const x of ['0.9.0', '10.0.26300', '131.0', '16 GB', 'renpy 8', '4 de 10', '09:05', 'Acesso negado em [pasta]']) {
    assert.ok(r.includes(x), x + '\n' + r);
  }
  assert.doesNotMatch(r, /maria|glass|users|save\.dat/i);
});

test('guarda só os 20 últimos e não repete o mesmo seguido', () => {
  const erros = [];
  for (let i = 0; i < 30; i++) anota(erros, 'erro ' + i);
  anota(erros, 'erro 29');
  assert.equal(erros.length, 20);
  assert.equal(erros.at(-1).vezes, 2);
  assert.match(relato({ pc: {}, erros: [] }), /Nenhum erro/);
});
