// Criado pelo TraduTool (Editar jogo). O botao "Voltar ao original" tira este arquivo.
// Mostra e muda valores do jogo aberto. Nada e gravado aqui: so fica se voce salvar dentro do jogo.
(function () {
  'use strict';
  if (typeof require !== 'function') return;
  var fs = require('fs'), path = require('path'), http = require('http');
  var depois = require('timers').setTimeout; // o relogio da pagina quase para com a janela escondida
  var LIGA = path.join(path.dirname(process.execPath), '_tradutool', 'liga.json');
  var LISTAS = { item: '$dataItems', arma: '$dataWeapons', armadura: '$dataArmors' };

  function global(n) { try { return (0, eval)(n); } catch (e) { return undefined; } }

  // ---- o que o jogo mostra ----

  /** Antes de comecar ou carregar um jogo, mudar valores nao adianta: eles sao trocados logo depois. */
  function noTitulo() {
    var SM = global('SceneManager'), mapa = global('$gameMap');
    if (!SM || !SM._scene || !global('$gameParty') || !mapa || !mapa.mapId()) return true;
    var cenas = [SM._scene.constructor].concat(SM._stack || []);
    return cenas.some(function (c) { return c && /Title|Boot|Splash/.test(c.name); });
  }
  function nomeia(alvo, texto) {
    var DK = global('DKTools'), s = String(texto || '');
    try {
      if (DK && DK.Localization && DK.Localization.getText && s.indexOf('{') >= 0) s = DK.Localization.getText(s);
    } catch (e) { /* fica o nome cru */ }
    alvo.nome = s.replace(/\\[A-Za-z]+(\[[^\]]*\]|<[^>]*>)?|<[^>]*>/g, '').trim();
    var pt = typeof window.TraduTool === 'function' ? window.TraduTool(s) : undefined;
    if (pt !== undefined) alvo.pt = pt;
    return alvo;
  }
  function grupo() {
    var termos = (global('$dataSystem').terms || {}).params || [];
    return {
      ouro: $gameParty.gold(),
      moeda: global('$dataSystem').currencyUnit,
      termos: termos.slice(0, 8).map(function (t) { return nomeia({}, t); }),
      grupo: $gameParty.allMembers().map(function (a) {
        return nomeia({
          id: a.actorId(), nivel: a.level, vida: a.hp, mana: a.mp,
          atributos: [0, 1, 2, 3, 4, 5, 6, 7].map(function (i) { return a.param(i); })
        }, a.name());
      })
    };
  }
  function itens() {
    var r = [];
    Object.keys(LISTAS).forEach(function (tipo) {
      (global(LISTAS[tipo]) || []).forEach(function (x) {
        if (x && x.name) r.push(nomeia({ tipo: tipo, id: x.id, valor: $gameParty.numItems(x) }, x.name));
      });
    });
    return { itens: r };
  }
  function valores() {
    var r = [];
    function junta(tipo, nomes, guarda) {
      var fim = Math.max(nomes.length, (guarda._data || []).length); // o jogo pode usar mais do que nomeou
      for (var i = 1; i < fim; i++) {
        var v = guarda.value(i), simples = typeof v !== 'object' || v === null;
        if (!nomes[i] && !v) continue;
        var x = { tipo: tipo, id: i, nome: nomes[i] || '', valor: simples ? v : '' };
        if (!simples) x.trava = true;
        r.push(x);
      }
    }
    junta('variavel', global('$dataSystem').variables, $gameVariables);
    junta('chave', global('$dataSystem').switches, $gameSwitches);
    return { valores: r };
  }
  function pastaDosSaves() {
    var S = global('StorageManager');
    try { return S.fileDirectoryPath ? S.fileDirectoryPath() : S.localFileDirectoryPath(); } catch (e) { return ''; }
  }

  // ---- mudar ----

  function numero(v, minimo) {
    if (v === null || v === '' || !isFinite(v)) throw Error('Digite um número.');
    return Math.max(minimo, Math.round(+v));
  }
  /**
   * O jogo pode multiplicar e limitar o atributo. Acha o bonus certo por tentativa: dobra ate passar do pedido
   * (ou parar no limite) e volta pela metade. Se o atributo nao mexer, o bonus volta ao que era.
   */
  function atributo(a, i, alvo) {
    var posto = 0, vida = a.hp, mana = a.mp, inicio = a.param(i), rumo = alvo > inicio ? 1 : -1;
    function com(bonus) {
      if (bonus !== posto) {
        a.addParam(i, bonus - posto);
        posto = bonus;
        a.refresh();
      }
      return a.param(i);
    }
    function chegou(v) { return rumo > 0 ? v >= meta : v <= meta; }
    var meta = alvo, longe = 1, antes = inicio;
    if (alvo !== inicio) {
      while (longe < 16777216) {
        var v = com(rumo * longe);
        if (chegou(v)) break;
        if (longe >= 1024 && v === antes) {
          meta = v;
          break;
        } // parou no limite do jogo
        antes = v;
        longe *= 2;
      }
      var perto = 0;
      if (meta === inicio) longe = 0;
      while (longe - perto > 1) {
        var meio = Math.floor((longe + perto) / 2);
        if (chegou(com(rumo * meio))) longe = meio; else perto = meio;
      }
      // entre os dois vizinhos, o mais perto do pedido
      var b = com(rumo * longe), c = com(rumo * perto);
      if (Math.abs(b - alvo) < Math.abs(c - alvo)) com(rumo * longe);
    }
    a.setHp(Math.min(vida, a.param(0)));
    a.setMp(Math.min(mana, a.param(1)));
    return a.param(i);
  }
  function personagem(id) {
    var a = $gameParty.allMembers().filter(function (x) { return x.actorId() === id; })[0];
    if (!a) throw Error('Esse personagem não está mais no grupo.');
    return a;
  }
  var MUDA = {
    ouro: function (p) {
      $gameParty.gainGold(numero(p.valor, 0) - $gameParty.gold());
      return $gameParty.gold();
    },
    nivel: function (p) {
      var a = personagem(p.id);
      a.changeLevel(numero(p.valor, 1), false);
      return a.level;
    },
    vida: function (p) {
      var a = personagem(p.id);
      a.setHp(numero(p.valor, 1));
      return a.hp;
    },
    mana: function (p) {
      var a = personagem(p.id);
      a.setMp(numero(p.valor, 0));
      return a.mp;
    },
    atributo: function (p) { return atributo(personagem(p.id), p.qual, numero(p.valor, p.qual === 0 ? 1 : 0)); },
    variavel: function (p) {
      var v = $gameVariables.value(p.id);
      if (typeof v === 'object' && v !== null) throw Error('Essa variável guarda uma lista e não dá para mudar aqui.');
      $gameVariables.setValue(p.id, typeof v === 'string' ? String(p.valor) : numero(p.valor, -Infinity));
      return $gameVariables.value(p.id);
    },
    chave: function (p) {
      $gameSwitches.setValue(p.id, !!p.valor);
      return $gameSwitches.value(p.id);
    }
  };
  Object.keys(LISTAS).forEach(function (tipo) {
    MUDA[tipo] = function (p) {
      var x = (global(LISTAS[tipo]) || [])[p.id];
      if (!x) throw Error('Esse item não existe mais.');
      $gameParty.gainItem(x, numero(p.valor, 0) - $gameParty.numItems(x), false);
      return $gameParty.numItems(x);
    };
  });
  /** O menu aberto no jogo mostra o valor novo sem precisar sair e voltar. */
  function redesenha() {
    var cena = global('SceneManager')._scene;
    $gameMap.requestRefresh();
    ['_goldWindow', '_statusWindow', '_itemWindow'].forEach(function (n) {
      try { if (cena[n] && cena[n].visible) cena[n].refresh(); } catch (e) { /* a janela atualiza quando for aberta de novo */ }
    });
  }

  function responde(p) {
    var fase;
    try {
      var titulo = noTitulo();
      fase = titulo ? 'titulo' : 'jogo';
      if (p.op === 'estado') return { fase: fase, saves: pastaDosSaves() };
      if (p.op === 'ver') {
        var r = titulo ? {} : { grupo: grupo, itens: itens, valores: valores }[p.aba]();
        r.fase = fase;
        return r;
      }
      if (titulo) throw Error('Comece ou carregue um jogo primeiro.');
      if (!MUDA[p.tipo]) throw Error('Não sei mudar isso.');
      var valor = MUDA[p.tipo](p);
      redesenha();
      return { valor: valor };
    } catch (e) { return { erro: e.message, fase: fase }; }
  }
  window.TraduToolEditor = responde;

  // ---- a conversa: pergunta ao programa o que ele quer e fica esperando ----

  function conversa(resposta) {
    var liga;
    try { liga = JSON.parse(fs.readFileSync(LIGA, 'utf8')); } catch (e) {
      depois(conversa, 3000);
      return;
    }
    var corpo = resposta ? JSON.stringify(resposta) : '', acabou = false;
    function espera() {
      if (!acabou) {
        acabou = true;
        depois(conversa, 2000);
      }
    }
    var q = http.request({
      host: '127.0.0.1', port: liga.porta, path: '/' + liga.id + '/editor', method: 'POST',
      headers: { 'X-TraduTool-Chave': liga.chave, 'Content-Length': Buffer.byteLength(corpo) }
    }, function (r) {
      var texto = '';
      r.setEncoding('utf8');
      r.on('data', function (t) { texto += t; });
      r.on('end', function () {
        if (r.statusCode !== 200) {
          espera();
          return;
        }
        acabou = true;
        var pedido = null;
        try { pedido = JSON.parse(texto); } catch (e) { /* ninguem pediu nada: so continua ouvindo */ }
        conversa(pedido ? { n: pedido.n, r: responde(pedido.p) } : null);
      });
    });
    q.on('error', espera);
    q.setTimeout(20000, function () { q.abort(); });
    q.end(corpo);
  }
  conversa(null);
})();
