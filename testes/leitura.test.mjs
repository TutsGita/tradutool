import test from 'node:test';
import assert from 'node:assert/strict';
import { limpa, blocos, vale } from '../web/leitura.js';

const l = (x, y, w, h, t) => ({ r: [x, y, w, h], t });
const textos = (ls, larg = 1920) => blocos(ls, larg).map(b => b.t);

test('conserta os enganos comuns do leitor', () => {
  assert.equal(limpa('0h! What a storm'), 'Oh! What a storm');
  assert.equal(limpa("Wait, l... I can't"), "Wait, I... I can't");
  assert.equal(limpa("(Ilm almost sure the boat isn't over there...)"), "(I'm almost sure the boat isn't over there...)");
  assert.equal(limpa('on the map•••]'), 'on the map...]');
  assert.equal(limpa('Deck 10 l'), 'Deck 10 l');
  assert.equal(
    limpa("Youlre late, welll go when hels here. I donlt care, itls fine."),
    "You're late, we'll go when he's here. I don't care, it's fine."
  );
  assert.equal(limpa('Two pag€s of the LakE, 10 € each'), 'Two pages of the Lake, 10 € each');
  assert.equal(limpa('The wells and the hills fell still.'), 'The wells and the hills fell still.');
});
test('japonês vem sem espaço entre as letras', () => {
  assert.equal(limpa('港 を 見 て く だ さ い 。'), '港を見てください。');
  assert.equal(limpa('船 は 来 な か っ た ・ ・ ・'), '船は来なかった...');
  assert.equal(limpa('セ ー プ し ま す か ?'), 'セーブしますか？');
  assert.equal(limpa('星 が 見 え た LI く つ か'), '星が見えたいくつか');
});
test('fala em duas linhas vira uma frase só', () => {
  assert.deepEqual(textos([
    l(100, 500, 700, 30, 'The harbor is quiet and covered by a thick fog, and nobody'),
    l(100, 540, 300, 30, 'on this island will light the lamp.')
  ]),
    ['The harbor is quiet and covered by a thick fog, and nobody on this island will light the lamp.']);
});
test('japonês junta as linhas sem espaço', () => {
  assert.deepEqual(
    textos([l(100, 500, 400, 30, '海の向こうに小さな島があるらしい、'), l(100, 540, 300, 30, '誰も行ったことがないそうだ。')]),
    ['海の向こうに小さな島があるらしい、誰も行ったことがないそうだ。']
  );
});
test('vírgula no fim da linha puxa a de baixo', () => {
  assert.deepEqual(textos([l(30, 500, 150, 30, 'すみません、'), l(30, 536, 250, 30, '船に乗れなかった。')]), ['すみません、船に乗れなかった。']);
});
test('itens de menu ficam separados', () => {
  assert.deepEqual(
    textos([l(90, 200, 80, 30, 'Item'), l(90, 236, 90, 30, 'Skill'), l(90, 272, 90, 30, 'Equip')]),
    ['Item', 'Skill', 'Equip']
  );
  assert.deepEqual(textos([l(90, 200, 160, 30, 'Yes, I did.'), l(90, 236, 40, 30, 'No')]), ['Yes, I did.', 'No']);
});
test('nome de quem fala não gruda na fala', () => {
  assert.deepEqual(
    textos([l(365, 824, 237, 32, 'Old sailor'), l(405, 882, 881, 29, "The boat is leaving, captain.")]),
    ['Old sailor', "The boat is leaving, captain."]
  );
});
test('bloco traz o lugar, a altura da letra e o espaço à direita', () => {
  const [a, b] = blocos([l(100, 500, 200, 30, 'Save the game'), l(600, 500, 200, 30, 'Load the game')], 1000);
  assert.deepEqual([a.r, a.alt, a.fim], [[100, 500, 200, 30], 30, 592]);
  assert.equal(b.fim, 992);
  assert.equal(blocos([l(400, 500, 200, 30, 'Press any key')], 1000)[0].centro, true);
  assert.equal(a.centro, false);
});
test('lixo do cenário não vira tradução', () => {
  for (const t of ['co', ',4Ü7\'o', 'zoo', '|||', '12:40', 'ロ', 'Sp ョ ( E']) assert.equal(vale(limpa(t)), false, t);
  for (const t of ['No', 'OK', 'Yes', 'Save', 'Old sailor', 'はい', '日本語', 'AUTO', 'Run away!']) assert.equal(vale(limpa(t)), true, t);
});
test('o que já está em português fica como está', () => {
  for (const t of ['Não se preocupe com o barco, capitão.', 'Ela saiu com um mapa', 'Você está perdido?']) assert.equal(vale(t), false, t);
});
