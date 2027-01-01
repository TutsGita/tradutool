// Criado pelo TraduTool. O botao "Voltar ao original" tira este arquivo.
// Entra por ultimo e troca o texto na hora de aparecer: os dados do jogo e os saves ficam como eram.
(function () {
  'use strict';
  var D = __TEXTOS__, A = __APELIDOS__, tem = Object.prototype.hasOwnProperty, dentro = 0;
  var COD = '\\\\[A-Za-z]+(?:\\[[^\\]]*\\]|<[^>]*>)?|\\\\[^A-Za-z]|\\x1b[A-Za-z]*(?:\\[[^\\]]*\\]|<[^>]*>)?|<[^>]*>';
  var INI = new RegExp('^(?:' + COD + '|\\s)+'), FIM = new RegExp('(?:' + COD + '|\\s)+$'), TODOS = new RegExp(COD, 'g');

  function direto(s) { return tem.call(D, s) ? D[s] : tem.call(A, s) ? (tem.call(D, A[s]) ? D[A[s]] : A[s]) : undefined; }
  function busca(s) {
    if (typeof s !== 'string' || s.length < 2 || s.length > 4000) return undefined;
    var r = direto(s);
    if (r !== undefined) return r;
    var a = (INI.exec(s) || [''])[0], m = s.slice(a.length), f = (FIM.exec(m) || [''])[0], n = m.slice(0, m.length - f.length);
    if (n.length < 2 || n === s) return undefined;
    r = direto(n);
    return r === undefined ? undefined : a + r + f;
  }
  function pt(s) {
    var r = busca(s);
    return r === undefined ? s : r;
  }
  if (typeof window !== 'undefined') window.TraduTool = busca; // o "Editar jogo" mostra os nomes ja traduzidos
  function troca(o, n, f) { if (o && typeof o[n] === 'function') o[n] = f(o[n]); }
  function global(n) { try { return (0, eval)(n); } catch (e) { return undefined; } }

  var Mapa = global('Bitmap'),
    Base = global('Window_Base'),
    Msg = global('Window_Message'),
    Rola = global('Window_ScrollText'),
    Ajuda = global('Window_Help'),
    Fala = global('Game_Message'),
    Dados = global('DataManager');
  var medeDeles = Mapa.prototype.measureTextWidth, mede = function (s) { return medeDeles.call(this, letras(this, s)); };

  // fonte desenhada (letra em imagem, EliMZ_BitmapFontPro): letra que ela nao tem sumiria; usa a mesma sem acento
  var IGUAL = { '\u201c': '"', '\u201d': '"', '\u2018': "'", '\u2019': "'", '\u2026': '...', '\u2014': '-', '\u2013': '-' };
  function letras(mapa, s) {
    var b;
    try { b = mapa.fontBitmap && mapa.fontBitmap().bitmaps; } catch (e) { return s; }
    if (!b) return s;
    return s.replace(/[^\x00-\x7f]/g, function (c) {
      if (b[c]) return c;
      var n = IGUAL[c] || c.normalize('NFD').replace(/[\u0300-\u036f]/g, '');
      return b[n.charAt(0)] ? n : c;
    });
  }

  // so o que aparece: valores no lugar, codigos fora
  function limpo(s) {
    return s.replace(/\\V\[(\d+)\]/gi, function (_, n) { try { return $gameVariables.value(+n); } catch (e) { return '000'; } })
      .replace(/\\N\[(\d+)\]/gi, function (_, n) { try { return $gameActors.actor(+n).name(); } catch (e) { return 'Nome'; } })
      .replace(/\\I\[\d+\]/gi, 'MMM').replace(TODOS, '');
  }
  function quebra(w, s, larg) {
    return s.split('\n').map(function (l) {
      if (mede.call(w.contents, limpo(l)) <= larg) return l;
      var r = [], u = '';
      l.split(' ').forEach(function (p) {
        var t = u ? u + ' ' + p : p;
        if (u && mede.call(w.contents, limpo(t)) > larg) {
          r.push(u);
          u = p;
        } else u = t;
      });
      r.push(u);
      return r.join('\n');
    }).join('\n');
  }

  // falas: procura a caixa inteira, depois linha por linha
  function comeca(f) {
    return function () {
      try {
        var t = $gameMessage._texts.join('\n'), r = busca(t), x = 0;
        if (r === undefined) r = t.split('\n').map(pt).join('\n');
        this.resetFontSettings();
        try { x = this.newLineX ? this.newLineX({ rtl: false }) : 0; } catch (e) { x = 0; }
        if (this.contents && this.contents.width > 60) r = quebra(this, r, this.contents.width - x);
        if (r !== t) $gameMessage._texts = r.split('\n');
      } catch (e) { console.error('TraduTool', e); }
      return f.apply(this, arguments);
    };
  }
  if (Msg) troca(Msg.prototype, 'startMessage', comeca);
  if (Rola) troca(Rola.prototype, 'startMessage', comeca);
  if (Fala) {
    troca(Fala.prototype, 'setChoices', function (f) {
      return function (c) {
        var a = [].slice.call(arguments);
        if (Array.isArray(c)) a[0] = c.map(pt);
        return f.apply(this, a);
      };
    });
    troca(Fala.prototype, 'setSpeakerName', function (f) { return function (n) { return f.call(this, n ? pt(n) : n); }; });
  }

  troca(Base.prototype, 'convertEscapeCharacters', function (f) {
    return function (t) {
      var r = busca(t);
      if (r === undefined) return f.apply(this, arguments);
      if (Ajuda && this instanceof Ajuda && this.contents) { // a ajuda so mostra duas linhas: se passar, letra menor
        var larg = this.contents.width - 8, q = quebra(this, r, larg);
        if (q.split('\n').length > Math.max(2, t.split('\n').length)) {
          var antes = this.contents.fontSize;
          this.contents.fontSize = antes - 12;
          q = '\\}' + quebra(this, r, larg);
          this.contents.fontSize = antes;
        }
        r = q;
      }
      return f.call(this, r);
    };
  });
  troca(Base.prototype, 'flushTextState', function (f) {
    return function () {
      dentro++;
      try { return f.apply(this, arguments); } finally { dentro--; }
    };
  });
  ['drawText', 'measureTextWidth'].forEach(function (n) {
    troca(Mapa.prototype, n, function (f) {
      return function (t) {
        if (typeof t !== 'string') return f.apply(this, arguments);
        var a = [].slice.call(arguments);
        a[0] = letras(this, dentro ? t : pt(t));
        return f.apply(this, a);
      };
    });
  });

  // frases com %1: tem de trocar antes de o jogo encaixar o nome
  function lista(l) { if (l) Object.keys(l).forEach(function (k) { if (typeof l[k] === 'string') l[k] = pt(l[k]); }); }
  troca(Dados, 'onLoad', function (f) {
    return function (o) {
      var r = f.apply(this, arguments);
      try {
        if (o && o.terms) ['basic', 'commands', 'params', 'messages'].forEach(function (k) { lista(o.terms[k]); });
        else if (Array.isArray(o)) o.forEach(function (x) {
          if (x) ['message1', 'message2', 'message3', 'message4'].forEach(function (k) { if (x[k]) x[k] = pt(x[k]); });
        });
      } catch (e) { console.error('TraduTool', e); }
      return r;
    };
  });

  // jogos que guardam as falas em arquivos de idioma (DKTools)
  var DK = global('DKTools');
  function fundo(o) {
    Object.keys(o).forEach(function (k) {
      if (typeof o[k] === 'string') o[k] = pt(o[k]); else if (o[k] && typeof o[k] === 'object') fundo(o[k]);
    });
    return o;
  }
  if (DK && DK.Localization) troca(DK.Localization, '_loadData', function (f) {
    return function () {
      var r = f.apply(this, arguments);
      return r && r.then ? r.then(fundo) : r;
    };
  });
})();
