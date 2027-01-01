import test from 'node:test';
import assert from 'node:assert/strict';
import { titulo, lisa, brilho } from '../web/capa.js';
test('nome da pasta vira título legível', () => {
  for (const [a, b] of [
    ['TheLastHarbor', 'The Last Harbor'],
    ['TheColorOfRain', 'The Color of Rain'],
    ['FAROL', 'FAROL'],
    ['farolzinho', 'farolzinho'],
    ['my_little-game', 'my little game'],
    ['TheLastHarbor-0.2-pc', 'The Last Harbor'],
    ['Game2D', 'Game2D'],
    ['港の灯', '港の灯'],
    ['ABCD', 'ABCD'],
    ['', '']
  ]) assert.equal(titulo(a), b);
});
const foto = f => {
  const v = new Uint8ClampedArray(32 * 32 * 4);
  for (let i = 0; i < 1024; i++) v.set([...f(i), 255], i * 4);
  return v;
};
test('imagem lisa não serve de capa', () => {
  assert.ok(lisa(foto(() => [26, 26, 36])));
  assert.ok(lisa(foto(i => i === 500 ? [90, 90, 90] : [255, 255, 255])));
  assert.ok(!lisa(foto(i => i % 3 ? [10, 10, 60] : [220, 200, 255])));
});
import { destaque } from '../web/capa.js';
const lum = c => {
  const v = c.map(x => (x /= 255) <= .03928 ? x / 12.92 : ((x + .055) / 1.055) ** 2.4);
  return .2126 * v[0] + .7152 * v[1] + .0722 * v[2];
}, contraste = (a, b) => {
  const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
  return (x + .05) / (y + .05);
};
test('destaque sai da cor da capa e sempre dá para ler', () => {
  for (let h = 0; h < 360; h += 10) { const f = 1 - Math.abs(h / 60 % 2 - 1),
      k = [[1, f, 0], [f, 1, 0], [0, 1, f], [0, f, 1], [f, 0, 1], [1, 0, f]][Math.floor(h / 60)].map(x => x * 200),
      d = destaque(foto(i => i % 4 ? [12, 12, 14] : k));
    assert.ok(Math.min(Math.abs(d.h - h), 360 - Math.abs(d.h - h)) < 16, `${h} virou ${d.h}`);
    assert.ok(contraste(d.cheia, d.letra) >= 4.5, `botão ${h}: ${contraste(d.cheia, d.letra)}`);
    assert.ok(contraste(d.clara, [40, 37, 43]) >= 4.5, `texto ${h}`);
    assert.ok(contraste(d.cheia, [20, 18, 22]) >= 2.4, `fundo ${h}: ${contraste(d.cheia, [20, 18, 22])}`); }
  const cinza = destaque(foto(i => i % 2 ? [30, 30, 30] : [200, 200, 200]));
  assert.ok(contraste(cinza.cheia, cinza.letra) >= 4.5);
  assert.ok(Math.max(...cinza.cheia) - Math.min(...cinza.cheia) < 12);
});
import { regula } from '../web/capa.js';
test('fundo: capa branca escurece até dar para ler, capa escura clareia', () => {
  const sobreFundo = (v, a) => v.map((x, i) => x * (1 - a) + [20, 18, 22][i] * a),
    claro = foto(() => [255, 255, 255]),
    escuro = foto(i => i % 3 ? [20, 5, 5] : [60, 12, 12]);
  regula(claro);
  regula(escuro);
  assert.ok(contraste([196, 188, 194], sobreFundo([...claro.slice(0, 3)], .45).map(x => x * .92 + 255 * .08)) >= 4.5);
  assert.equal(claro[3], 255);
  assert.ok(escuro[0] > 60 && escuro[0] <= 110);
});

test('so a arte clara e escurecida, para o titulo aparecer', () => {
  const cor = (...c) => Uint8ClampedArray.from({ length: 32 * 32 * 4 }, (_, i) => [...c, 255][i % 4]);
  assert.equal(brilho(cor(40, 60, 120)), 1);
  assert.ok(Math.abs(brilho(cor(255, 255, 255)) - 165 / 255) < .01);
});
