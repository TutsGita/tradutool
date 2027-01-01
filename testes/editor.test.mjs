// O editor dentro de um RPG Maker de mentira: node --test testes/editor.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';

const CODIGO = fs.readFileSync(new URL('../recursos/rpgmaker-editor.js', import.meta.url), 'utf8');
const LIGA = JSON.stringify({ porta: 51733, id: 'abc', chave: 'segredo' });

function monta({ liga = LIGA, servidor = () => [500, ''] } = {}) {
  const pedidos = [], esperas = [];
  const modulos = {
    fs: { readFileSync: () => {
      if (!liga) throw Error('sem arquivo');
      return liga;
    } },
    path: { join: (...p) => p.join('/'), dirname: p => p.replace(/\/[^/]*$/, '') },
    timers: { setTimeout: f => esperas.push(f) },
    http: {
      request(op, cb) {
        const ouve = {};
        return {
          on: (n, f) => { ouve[n] = f; },
          setTimeout() {},
          end(corpo) {
            pedidos.push({ ...op, corpo });
            const [statusCode, texto] = servidor(pedidos.length, corpo);
            const o = {};
            cb({ statusCode, setEncoding() {}, on: (n, f) => { o[n] = f; } });
            o.data?.(texto);
            o.end?.();
          },
        };
      },
    },
  };
  const c = { console, Buffer, process: { execPath: 'C:/jogo/Game.exe' }, require: n => modulos[n] };
  c.window = c;
  vm.createContext(c);
  vm.runInContext(`
    function Scene_Boot() {} function Scene_Title() {} function Scene_Map() {} function Scene_Options() {}
    function Scene_EventedTitleMap() {}
    var SceneManager = { _scene: new Scene_Map(), _stack: [] };
    var StorageManager = { localFileDirectoryPath: function () { return 'C:/jogo/save/'; } };
    var $dataSystem = { currencyUnit: 'G', variables: ['', 'coins', '', 'texto', 'lista'], switches: ['', 'door', ''],
      terms: { params: ['HP'] } };
    var $dataItems = [null, { id: 1, name: 'Potion' }, { id: 2, name: '' }], $dataWeapons = [null, { id: 1, name: 'Sword' }];
    var $dataArmors = [null];
    var $gameMap = { mapId: function () { return 1; }, requestRefresh: function () { this.pediu = true; } };
    function guarda(o) { return { _data: o, value: function (i) { return this._data[i] === undefined ? this.zero : this._data[i]; },
      setValue: function (i, v) { this._data[i] = v; } }; }
    var $gameVariables = guarda([, 5, 7, 'oi', [1, 2]]), $gameSwitches = guarda([]);
    $gameVariables.zero = 0; $gameSwitches.zero = false;
    var ator = { _p: [100, 20, 10, 10, 10, 10, 10, 10], _hp: 80, _mp: 5, level: 3, hp: 80, mp: 5,
      actorId: function () { return 4; }, name: function () { return 'Harold'; }, maxLevel: function () { return 99; },
      param: function (i) { return Math.min(999, Math.round(this._p[i] * (this.vezes || 1.5))); },
      addParam: function (i, v) { this._p[i] += v; }, refresh: function () {},
      setHp: function (v) { this.hp = Math.min(v, this.param(0)); }, setMp: function (v) { this.mp = v; },
      changeLevel: function (v) { this.level = Math.min(v, 99); } };
    var $gameParty = { _gold: 10, _n: {}, gold: function () { return this._gold; }, maxGold: function () { return 9999; },
      gainGold: function (v) { this._gold = Math.max(0, Math.min(9999, this._gold + v)); },
      allMembers: function () { return [ator]; }, maxItems: function () { return 99; },
      numItems: function (x) { return this._n[x.name] || 0; },
      gainItem: function (x, v) { this._n[x.name] = Math.max(0, Math.min(99, this.numItems(x) + v)); } };`, c);
  const g = s => vm.runInContext(s, c);
  return { g, pedidos, esperas, entra: () => vm.runInContext(CODIGO, c) };
}
/** Manda um pedido como o programa mandaria e devolve a resposta do jogo. */
function pede(m, p) {
  m.g(`var pedido = ${JSON.stringify(p)}`);
  return JSON.parse(m.g('JSON.stringify(TraduToolEditor(pedido))'));
}
const pronto = () => {
  const m = monta({ liga: null });
  m.entra();
  return m;
};
const muda = (m, p) => pede(m, { op: 'muda', ...p }).valor;

test('sem o arquivo de ligação, o jogo não fala com ninguém', () => {
  const m = pronto();
  assert.equal(m.pedidos.length, 0);
  assert.equal(m.esperas.length, 1);
});
test('manda a chave no cabeçalho, só para este PC, e devolve a resposta no pedido seguinte', () => {
  const m = monta({ servidor: n => n === 1 ? [200, '{"n":7,"p":{"op":"muda","tipo":"ouro","valor":50}}'] : [403, ''] });
  m.entra();
  const [a, b] = m.pedidos;
  assert.equal(a.host, '127.0.0.1');
  assert.equal(a.headers['X-TraduTool-Chave'], 'segredo');
  assert.equal(a.path, '/abc/editor');
  assert.equal(a.path.includes('segredo'), false);
  assert.deepEqual(JSON.parse(b.corpo), { n: 7, r: { valor: 50 } });
  assert.equal(m.esperas.length, 1, 'recusado: espera antes de tentar outra vez');
});
test('grupo: dinheiro, nível, vida, mana e atributos', () => {
  const m = pronto(), r = pede(m, { op: 'ver', aba: 'grupo' });
  assert.equal(r.fase, 'jogo');
  assert.equal(r.ouro, 10);
  assert.equal(r.grupo[0].nome, 'Harold');
  assert.deepEqual([r.grupo[0].nivel, r.grupo[0].vida, r.grupo[0].mana, r.grupo[0].atributos[0]], [3, 80, 5, 150]);
  assert.equal(muda(m, { tipo: 'ouro', valor: 777 }), 777);
  assert.equal(muda(m, { tipo: 'ouro', valor: 99999 }), 9999, 'devolve o que o jogo aceitou');
  assert.equal(muda(m, { tipo: 'nivel', id: 4, valor: 12 }), 12);
  assert.equal(muda(m, { tipo: 'vida', id: 4, valor: 0 }), 1, 'vida zero mataria o personagem');
  assert.equal(muda(m, { tipo: 'mana', id: 4, valor: 9 }), 9);
  assert.equal(m.g('$gameMap.pediu'), true);
});
test('atributo chega ao valor pedido mesmo quando o jogo multiplica', () => {
  const m = pronto();
  assert.equal(muda(m, { tipo: 'atributo', id: 4, qual: 2, valor: 60 }), 60);
  assert.equal(muda(m, { tipo: 'atributo', id: 4, qual: 0, valor: 5000 }), 999);
  assert.ok(m.g('ator._p[0]') < 1000, 'não acumula valor escondido acima do limite');
});
test('atributo com multiplicador alto, baixo ou travado não estraga o personagem', () => {
  for (const vezes of [0.1, 0.5, 1, 1.8, 2, 2.5, 3, 10]) for (const alvo of [60, 7, 400]) {
    const m = pronto();
    m.g(`ator.vezes = ${vezes}; ator.hp = 1`);
    const r = muda(m, { tipo: 'atributo', id: 4, qual: 2, valor: alvo });
    assert.ok(Math.abs(r - alvo) <= vezes / 2 + 0.5, `vezes ${vezes}, pedi ${alvo}, ficou ${r}`);
  }
  const m = pronto();
  m.g('ator.param = function () { return 5; }');
  assert.equal(muda(m, { tipo: 'atributo', id: 4, qual: 2, valor: 60 }), 5);
  assert.equal(m.g('ator._p[2]'), 10, 'atributo travado fica sem bônus escondido');
});
test('mudar a vida máxima não gasta a vida de agora', () => {
  const m = pronto();
  m.g('ator.refresh = function () { this.hp = Math.min(this.hp, this.param(0)); }');
  muda(m, { tipo: 'atributo', id: 4, qual: 0, valor: 120 });
  assert.equal(m.g('ator.hp'), 80);
});
test('estado diz a fase e a pasta dos saves mesmo se o grupo der erro', () => {
  const m = pronto();
  m.g('$dataSystem.terms = null; $gameParty.allMembers = function () { throw Error("quebrou"); }');
  assert.deepEqual(pede(m, { op: 'estado' }), { fase: 'jogo', saves: 'C:/jogo/save/' });
  assert.deepEqual(pede(m, { op: 'ver', aba: 'grupo' }), { erro: 'quebrou', fase: 'jogo' });
});
test('itens: só os que têm nome, com a quantidade', () => {
  const m = pronto(), r = pede(m, { op: 'ver', aba: 'itens' });
  assert.deepEqual(r.itens.map(x => [x.tipo, x.id, x.nome, x.valor]), [['item', 1, 'Potion', 0], ['arma', 1, 'Sword', 0]]);
  assert.equal(muda(m, { tipo: 'item', id: 1, valor: 5 }), 5);
  assert.equal(muda(m, { tipo: 'item', id: 1, valor: 2 }), 2);
  assert.equal(muda(m, { tipo: 'arma', id: 1, valor: 3 }), 3);
});
test('variáveis e chaves: com nome ou em uso; lista não é editável', () => {
  const m = pronto(), r = pede(m, { op: 'ver', aba: 'valores' });
  assert.deepEqual(r.valores.map(x => [x.tipo, x.id, x.nome]),
    [['variavel', 1, 'coins'], ['variavel', 2, ''], ['variavel', 3, 'texto'], ['variavel', 4, 'lista'], ['chave', 1, 'door']]);
  assert.equal(r.valores[3].trava, true);
  assert.equal(muda(m, { tipo: 'variavel', id: 1, valor: 42 }), 42);
  assert.equal(muda(m, { tipo: 'variavel', id: 3, valor: '12' }), '12', 'texto continua texto');
  assert.ok(pede(m, { op: 'muda', tipo: 'variavel', id: 4, valor: 1 }).erro);
  assert.equal(muda(m, { tipo: 'chave', id: 1, valor: true }), true);
});
test('variável usada pelo jogo além da lista de nomes também aparece', () => {
  const m = pronto();
  m.g('$gameVariables._data[9] = 3; $gameSwitches._data[8] = true');
  const l = pede(m, { op: 'ver', aba: 'valores' }).valores.map(x => x.tipo + x.id);
  assert.ok(l.includes('variavel9') && l.includes('chave8'), l.join());
});
test('na tela de título não mexe em nada', () => {
  for (const s of ['SceneManager._scene = new Scene_Title()', 'SceneManager._scene = new Scene_EventedTitleMap()',
    'SceneManager._stack = [Scene_Title]; SceneManager._scene = new Scene_Options()', '$gameParty = null']) {
      const m = pronto();
      m.g(s);
      assert.equal(pede(m, { op: 'ver', aba: 'grupo' }).fase, 'titulo', s);
      assert.ok(pede(m, { op: 'muda', tipo: 'ouro', valor: 1 }).erro, s);
    }
});
test('número inválido e personagem que não existe viram aviso, não travam o jogo', () => {
  const m = pronto();
  for (const p of [{ tipo: 'ouro', valor: 'abc' }, { tipo: 'ouro', valor: null }, { tipo: 'nivel', id: 99, valor: 1 },
    { tipo: 'item', id: 99, valor: 1 }, { tipo: 'nada', valor: 1 }]) assert.ok(pede(m, { op: 'muda', ...p }).erro, JSON.stringify(p));
  assert.equal(m.g('$gameParty.gold()'), 10);
});
test('nome traduzido vem junto quando o jogo já foi traduzido', () => {
  const m = pronto();
  m.g(`window.TraduTool = function (s) { return s === 'Potion' ? 'Poção' : undefined; }`);
  const [a, b] = pede(m, { op: 'ver', aba: 'itens' }).itens;
  assert.deepEqual([a.nome, a.pt], ['Potion', 'Poção']);
  assert.equal(b.pt, undefined);
});
