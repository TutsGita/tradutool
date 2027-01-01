import { traduz, recursos, ajusta, descansa } from './motor.js';
import { titulo, url, prepara, fotografa, escolhe, esquece } from './capa.js';
import { nu, idioma, cargo, lingua } from './texto.js';
import { editor } from './editor.js';
import { busca } from './busca.js';
import { leitor } from './leitor.js';
import { anota, relato } from './relato.js';
const $ = s => document.querySelector(s),
  $$ = s => [...document.querySelectorAll(s)],
  T = window.__TAURI__,
  chama = (c, a) => T.core.invoke(c, a);
const el = (t, p = {}, ...f) => {
  const e = Object.assign(document.createElement(t), p);
  e.append(...f);
  return e;
}, num = n => n.toLocaleString('pt-BR');
const MOTOR = { renpy: "Ren'Py", unity: 'Unity', godot3: 'Godot', godot4: 'Godot', rpgmaker: 'RPG Maker', rgss: 'RPG Maker' };
/** Jogos em que "Editar jogo" e a busca de valores, e nao a pagina com os itens. */
const porBusca = j => ['unity', 'rgss'].includes(j.motor) || j.motor.startsWith('godot');
/** A Unity compilada so traduz pela tela, mas a busca vale nela. */
const editavel = j => aoVivo(j) || ['rpgmaker', 'rgss'].includes(j.motor) && !j.motivo;
/** Jogo que nao abre por dentro: so traduz lendo a janela dele. */
const soTela = j => !!j.motivo && j.tela, parado = j => !!j.motivo && !j.tela;
/** Jogos esperando a vez de traduzir, e os que ja passaram por ela. */
let fila = [], passou = { feitos: [], fora: [] };
let jogos = [], atual = null, pagina = 'jogos', tarefa = null, vivos = {}, ver = 'falas';
const jogo = () => jogos.find(j => j.id === atual),
  pronto = j => j.aplicado && j.feitas >= j.total && (j.total > 0 || j.motor !== 'unity') && !j.motor.startsWith('godot'),
  aoVivo = j => j.motor === 'unity' || j.motor.startsWith('godot');

/** O que deu errado desde que o programa abriu, para o relatorio. */
const erros = [];
addEventListener('error', e => anota(erros, `${e.message} (${e.filename?.split('/').pop()}:${e.lineno})`));
addEventListener('unhandledrejection', e => anota(erros, e.reason));
function avisa(e, botao, bom) {
  const a = $('#aviso');
  a.hidden = !e;
  a.classList.toggle('bom', !!bom);
  a.querySelectorAll('.p').forEach(x => x.remove());
  a.querySelector('span').textContent = e ? String(e.message ?? e) : '';
  if (botao) {
    const b = el('button', { type: 'button', className: 'p', textContent: botao[0], onclick: () => {
      avisa();
      botao[1]();
    } });
    a.querySelector('span').after(b);
    b.focus({ focusVisible: false });
  }
}
/** Erro de verdade: aparece na tela e vai para o relatorio. */
function falhou(e) {
  anota(erros, e);
  avisa(e);
}
const tenta = async f => {
  try {
    avisa();
    return await f();
  } catch (e) { falhou(e); }
};
const poe = j => {
  const k = jogos.findIndex(x => x.id === j.id);
  k < 0 ? jogos.unshift(j) : jogos[k] = j;
  pinta();
  return j;
};
// o jogo pode ter saido da lista enquanto a capa ficava pronta
const capou = (id, n) => {
  const j = jogos.find(x => x.id === id);
  if (j && n) poe({ ...j, capa: n.capa });
};
const viu = (id, pares) => {
  const v = vivos[id] ??= [];
  v.unshift(...pares.slice(-6).reverse());
  v.length = Math.min(v.length, 40);
  if (id === atual) pintaVivo();
};

const quanto = t => t.total ? Math.floor(t.feitas / t.total * 100) : 0,
  falta = t => t?.inicio && t.feitas > t.base + 50
  ? Math.ceil((t.total - t.feitas) / ((t.feitas - t.base) / (Date.now() - t.inicio)) / 1000)
  : 0,
  tempo = s => s > 90 ? `faltam ${Math.round(s / 60)} min` : `faltam ${s} s`;
function estado(j) {
  if (tarefa?.id === j.id) return tarefa.total ? quanto(tarefa) + '%' : 'Lendo';
  if (le.lendo(j.id)) return 'Lendo a tela';
  if (fila.includes(j.id)) return 'Na fila';
  return soTela(j)
    ? 'Pela tela'
    : j.motivo
    ? 'Ainda não'
    : !j.aplicado
    ? (j.feitas ? 'No original' : 'Novo')
    : pronto(j) ? 'Traduzido' : j.motor.startsWith('godot') ? 'Ao vivo' : j.total ? `${Math.floor(j.feitas / j.total * 100)}%` : 'Ao vivo';
}
/** "jogado ontem", a partir da hora da ultima abertura. */
function jogado(ms) {
  if (!ms) return null;
  const dia = d => Math.floor((d - new Date(d).getTimezoneOffset() * 60000) / 86400000), n = dia(Date.now()) - dia(ms);
  if (n < 1) return 'jogado hoje';
  if (n < 2) return 'jogado ontem';
  return n < 31 ? `jogado há ${n} dias` : 'jogado em ' + new Date(ms).toLocaleDateString('pt-BR');
}
function sobre(j) {
  if (soTela(j)) return ['Traduz lendo a tela enquanto você joga', jogado(j.ultimo)].filter(Boolean).join(' · ');
  const versao = ['rpgmaker', 'rgss'].includes(j.motor) ? j.versao : '';
  const falas = aoVivo(j) ? 'traduz enquanto você joga'
    : pronto(j) ? `${num(j.feitas)} falas em português`
    : !j.feitas ? (j.total ? `${num(j.total)} falas` : 'ainda não traduzido')
    : j.aplicado ? `${num(j.feitas)} de ${num(j.total)} falas em português` : 'no original, com a tradução guardada';
  const partes = [`${MOTOR[j.motor] ?? j.motor} ${versao}`.trim(), falas, temPt(j) && 'já traz português', jogado(j.ultimo)];
  return partes.filter(Boolean).join(' · ');
}
/** Jogo que traduz tudo antes de abrir: so esse pode esperar na fila. */
const emFila = j => !j.motivo && !j.motor.startsWith('godot') && !pronto(j);
const ocupado = j => !!tarefa && tarefa.id !== j.id;
function principal(j) {
  if (tarefa?.id === j.id) return 'Traduzindo';
  if (ocupado(j) && emFila(j)) return fila.includes(j.id) ? 'Tirar da fila' : 'Pôr na fila';
  if (soTela(j)) return le.lendo(j.id) ? 'Parar de traduzir' : 'Jogar e traduzir';
  return pronto(j) ? 'Jogar traduzido' : 'Traduzir e jogar';
}
// sem falas ao vivo, mostra algumas ja traduzidas para a pessoa ver como ficou
const mostras = {}, velhas = id => {
  mostras[id] = null;
  if (tarefa?.id !== id) vivos[id] = [];
};
async function amostra(j) {
  if (mostras[j.id] || !j.feitas) return;
  mostras[j.id] = [];
  const l = Object
    .entries((await chama('textos', { id: j.id })).t)
    .filter(([o, p]) => o.length > 14 && o.length < 56 && p.length < 60 && o !== p && !/[{}\\\[<]/.test(o)),
    n = Math.floor(l.length / 4) || 1;
  mostras[j.id] = l.filter((_, i) => i % n === 0).slice(0, 4);
  if (atual === j.id) pintaVivo();
}
function pintaVivo() {
  const j = jogo();
  if (!j) return;
  const v = vivos[atual]?.length ? vivos[atual].slice(0, 4) : mostras[atual] ?? [];
  $('#vivo-t').textContent = tarefa?.id === atual ? 'Traduzindo agora' : vivos[atual]?.length ? 'Últimas falas' : 'Falas';
  $('#vivo').replaceChildren(
    ...(v.length
        ? v.map(([o, p]) => el('li', {}, el('small', {}, nu(o)), el('span', {}, nu(p))))
        : [el(
          'li',
          { className: 'nada' },
          (parado(j) && j.motivo)
            || (soTela(j) || aoVivo(j)
                ? 'As falas aparecem aqui enquanto você joga. Deixe o TraduTool aberto.'
                : 'As falas aparecem aqui durante a tradução.')
    )])
  );
}
// linha da lista e cartao da grade: feitos uma vez e so atualizados, para nao piscar nem perder o foco
const icone = n => {
  const i = el('i', { className: 'ico' });
  i.innerHTML = `<svg class="ic" aria-hidden="true"><use href="#i-${n}"/></svg>`;
  return i.firstChild;
};
const linhas = {},
  mais = el('button', { type: 'button', className: 'mais', onclick: () => soma() }, icone('mais'), 'Solte a pasta de um jogo aqui');
/** Com uma traducao em andamento, o botao de outro jogo serve para a fila. */
const livre = j => !parado(j) && (!tarefa || le.lendo(j.id) || ocupado(j) && emFila(j));
const joga = id => {
  const j = jogos.find(x => x.id === id);
  if (livre(j)) {
    vaiPara(id);
    ACAO.vai(j);
  }
};
function faz(j) {
  const n = titulo(j.nome), foto = el('i', { className: 'mini' }, n[0]), st = el('small', { className: 'n' });
  const estrela = icone('estrela');
  const li = el('button', {
    type: 'button',
    className: 'j',
    onclick: () => vaiPara(j.id, true),
    ondblclick: () => pronto(jogos.find(x => x.id === j.id)) && joga(j.id),
  }, foto, el('span', { title: n }, n, st), estrela);
  const im = el('img', { alt: '', draggable: false }), sombra = el('i', { className: 'falta' });
  const k = el('button', { type: 'button', className: 'k', onclick: () => vaiPara(j.id) }, im, sombra);
  const pl = el('button', { type: 'button', className: 'pl', onclick: () => joga(j.id) }, icone('play'));
  const s = el('small', { className: 'n' }), e = el('div', { className: 'c' }, k, pl, el('b', { title: n }, n), s);
  linhas[j.id] = { li, st, estrela, foto, im, sombra, k, pl, s, e };
  prepara(j).then(x => capou(j.id, x)).catch(() => {});
  return linhas[j.id];
}
function linha(j) {
  const c = linhas[j.id] ?? faz(j), t = tarefa?.id === j.id ? tarefa : null, e = estado(j), u = url(j.id);
  if (u && c.im.getAttribute('src') !== u.capa) {
    c.im.src = u.capa;
    c.foto.style.backgroundImage = `url(${u.mini})`;
    c.foto.textContent = '';
  }
  const nome = `${titulo(j.nome)}, ${e}`;
  c.st.textContent = e === 'Traduzido' ? '' : e;
  c.estrela.toggleAttribute('hidden', !j.favorito);
  c.li.setAttribute('aria-current', j.id === atual && ['jogos', 'falas', 'editor', 'busca'].includes(pagina));
  c.li.setAttribute('aria-label', j.favorito ? nome + ', favorito' : nome);
  c.k.setAttribute('aria-label', nome);
  c.pl.disabled = !livre(j);
  c.pl.title = principal(j);
  c.pl.setAttribute('aria-label', `${principal(j)}: ${titulo(j.nome)}`);
  c.sombra.style.height = t ? 100 - quanto(t) + '%' : 0;
  const f = falta(t);
  c.s.textContent = t ? (f ? `${e}, ${tempo(f)}` : t.fase) : e;
  return c;
}
/** Favoritos primeiro; depois, do jogado por ultimo para o mais antigo. */
const ordena = l => [...l].sort((a, b) => !!b.favorito - !!a.favorito || (b.ultimo || 0) - (a.ultimo || 0));
const arruma = (cx, l) => {
  if (l.length !== cx.children.length || l.some((e, i) => cx.children[i] !== e)) {
    const a = document.activeElement;
    cx.replaceChildren(...l);
    if (cx.contains(a)) a.focus({ focusVisible: false });
  }
};
let filtro = '', vestido;
/** Arte do topo e cor de destaque do jogo escolhido. */
function veste() {
  const u = jogo() && url(atual);
  if (vestido === u?.arte) return;
  vestido = u?.arte;
  const [a, b] = $$('#arte i'), novo = a.classList.contains('on') ? b : a, r = document.documentElement.style;
  if (u) Object.assign(novo.style, { backgroundImage: `url(${u.arte})`, filter: `brightness(${u.luz})` });
  for (const x of [a, b]) x.classList.toggle('on', !!u && x === novo);
  for (const [k, v] of [['--ac', 'cheia'], ['--act', 'letra'], ['--acl', 'clara']]) {
    if (u) r.setProperty(k, `rgb(${u.cor[v].join(' ')})`);
    else r.removeProperty(k);
  }
}
function pinta() {
  if (!jogo()) atual = jogos[0]?.id ?? null;
  const l = ordena(jogos).map(j => [j, linha(j)]).filter(([j]) => !filtro || titulo(j.nome).toLowerCase().includes(filtro)).map(x => x[1]);
  arruma($('#lista'), l.length || !jogos.length ? l.map(c => c.li) : [nada]);
  arruma($('#grade'), [...l.map(c => c.e), ...(filtro ? (l.length ? [] : [nada2]) : [mais])]);
  const j = jogo(), t = tarefa?.id === atual ? tarefa : null;
  document.body.classList.toggle('sem', !j);
  $('#vazio').hidden = !!j;
  $('#ficha').hidden = !j;
  veste();
  if (!j) return;
  $('#nome').textContent = titulo(j.nome);
  $('#nome').classList.toggle('longo', titulo(j.nome).length > 24);
  $('#sobre').textContent = le.lendo(j.id)
    ? le.diz()
    : soTela(j)
    ? `${sobre(j)}. Deixe o TraduTool aberto.`
    : j.motivo ?? sobre(j) + (aoVivo(j) ? '. Deixe o TraduTool aberto durante o jogo.' : '');
  const u = url(j.id)?.capa;
  if (u) { if ($('#capa').getAttribute('src') !== u) $('#capa').src = u; } else $('#capa').removeAttribute('src');
  $('#de').value = j.de;
  $('#de').disabled = !!tarefa;
  const renpy = j.motor === 'renpy',
    tem = { original: renpy, fonte: renpy || j.motor === 'unity', urm: renpy, encolher: j.motor === 'unity', tela: true };
  $$('.op[data-chave]').forEach(b => {
    b.hidden = !tem[b.dataset.chave] || !!j.motivo;
    b.disabled = !!t;
    b.setAttribute('aria-checked', !!j[b.dataset.chave]);
  });
  $('#vai').disabled = !livre(j);
  $('#vai span').textContent = principal(j);
  $('#vai').hidden = !!t;
  $('#anda').hidden = !t;
  $('[data-acao=falas]').hidden = parado(j);
  $('[data-acao=editar]').hidden = !editavel(j);
  $('[data-acao=editar]').disabled = !!t;
  $('#sombra').style.height = t ? 100 - quanto(t) + '%' : 0;
  const mostra = {
    restaurar: j.aplicado || j.urm || j.editor,
    jogar: !pronto(j) && !j.motivo && !(j.aplicado && aoVivo(j)),
    nomes: !parado(j),
    fila: emFila(j) && !tarefa
  };
  $$('#menu .op').forEach(b => {
    b.hidden = mostra[b.dataset.acao] === false;
    b.disabled = !!t && ['restaurar', 'tirar', 'jogar'].includes(b.dataset.acao);
  });
  $('[data-acao=favorito] span').textContent = j.favorito ? 'Tirar dos favoritos' : 'Pôr nos favoritos';
  $('[data-acao=jogar] span').textContent = j.aplicado ? 'Jogar como está' : 'Abrir sem traduzir';
  if (t) {
    $('#fase').textContent = t.fase;
    $('#pct').textContent = t.total ? quanto(t) + '%' : '';
    $('#para').hidden = t.parar || !t.total;
    if (t.total) $('#barra').value = t.feitas / t.total * 100; else $('#barra').removeAttribute('value');
    const f = falta(t);
    $('#conta').textContent = t.total ? `${num(t.feitas)} de ${num(t.total)}` + (f ? `, ${tempo(f)}` : '') : '';
  }
  pintaVivo();
  amostra(j).catch(() => { mostras[j.id] = null; });
}
/** Antes de sair das falas, avisa se ha correcao digitada e nao salva. */
function sai(f) {
  const s = pagina === 'falas' && $('#achados .sujo');
  if (!s) return f();
  avisa('Você tem uma correção que ainda não foi salva.', ['Sair sem salvar', () => {
    $$('#achados .sujo').forEach(x => x.classList.toggle('sujo', false));
    f();
  }]);
}
const nada = el('p', { className: 'nada' }, 'Nenhum jogo com esse nome.'), nada2 = nada.cloneNode(true);
/** Escolhe um jogo. Na pagina de falas continua nela, ja com as falas dele. */
function vaiPara(id, fica) {
  if (fica && ['falas', 'editor', 'busca'].includes(pagina) && id === atual) return;
  sai(() => vai(id, fica));
}
function vai(id, fica) {
  const mudou = id !== atual;
  atual = id;
  avisa();
  $('#menu').hidePopover();
  const editando = pagina === 'editor' && jogo().editor;
  if (fica && editando) tenta(async () => poe(await chama('editor_abre', { id })));
  aba(fica && (pagina === 'falas' || editando) ? pagina : 'jogos', true);
  if (mudou) $('#p-jogos').scrollTop = 0;
}
$$('.filtro').forEach(i => i.oninput = () => {
  filtro = i.value.trim().toLowerCase();
  $$('.filtro').forEach(x => { if (x !== i) x.value = i.value; });
  pinta();
});
$('#lista').onkeydown = e => {
  const d = { ArrowDown: 1, ArrowUp: -1 }[e.key], l = [...$('#lista').children], x = d && l[l.indexOf(document.activeElement) + d];
  if (x) {
    e.preventDefault();
    x.focus();
    x.click();
  }
};
document.addEventListener('keydown', e => {
  if (e.key === 'Escape' && !$('#menu').matches(':popover-open')) {
    if (!$('#aviso').hidden) avisa(); else if (pagina !== 'jogos' && !e.target.matches?.('input,textarea,select')) sai(() => {
      aba('jogos');
      linhas[atual]?.li.focus({ focusVisible: false });
    });
  }
});
$('#menu').onbeforetoggle = e => {
  if (e.newState === 'open') {
    const r = $('#mais').getBoundingClientRect(), alto = $$('#menu .op:not([hidden])').length * 42 + 22;
    Object.assign(
      $('#menu').style,
      { left: Math.min(r.left, innerWidth - 270) + 'px', top: Math.max(8, Math.min(r.bottom + 8, innerHeight - alto)) + 'px' }
    );
  }
};
$('#menu').ontoggle = e => { if (e.newState === 'open') $('#menu .op:not([hidden])').focus({ focusVisible: false }); };
$('#menu').onkeydown = e => {
  const d = { ArrowDown: 1, ArrowUp: -1 }[e.key], l = $$('#menu .op:not([hidden],:disabled)');
  if (d) {
    e.preventDefault();
    l[(l.indexOf(document.activeElement) + d + l.length) % l.length].focus();
  }
};
/** Abre o jogo e, se a capa ainda e so o icone, tira uma foto da janela dele. Lendo a tela, nenhuma imagem do jogo vai para o disco. */
const fotos = new Set();
async function abre(id) {
  poe(await chama('jogar', { id }));
  const acha = () => jogos.find(x => x.id === id), j = acha();
  if (j?.tela) {
    await le.liga(id);
    esquenta();
  } else if (j?.capa === 'icone' && !fotos.has(id)) {
    fotos.add(id);
    const serve = () => ['icone', 'foto'].includes(acha()?.capa) && !acha().tela;
    fotografa(j, serve, n => capou(id, n)).catch(() => {}).finally(() => fotos.delete(id));
  }
}
const temPt = j => j.idiomas.some(x => /^(pt|br|ptbr)$|pt[_-]?br|portug|brazil|brasil/i.test(x));

const SEM = {
  pt: 'Este jogo já parece estar em português.',
  outra: 'As falas deste jogo estão num idioma que o tradutor não conhece (só inglês, espanhol e japonês).'
};
/** Poe na fila ou tira dela. Sem nada em andamento, comeca na hora. */
function enfileira(id) {
  mesmoAssim.delete(id);
  fila = fila.includes(id) ? fila.filter(x => x !== id) : [...fila, id];
  if (!tarefa) return proximo();
  pinta();
}
function esqueceFila(id) {
  fila = fila.filter(x => x !== id);
  mesmoAssim.delete(id);
}
/** Jogos que a pessoa mandou traduzir mesmo ja tendo portugues ou estando noutro idioma. */
const mesmoAssim = new Set();
/** Traduz o proximo da fila, sem abrir o jogo. No fim, diz como foi. */
async function proximo() {
  const id = fila.shift();
  if (id) {
    const motivo = await traduzir(id, mesmoAssim.delete(id), true);
    if (motivo) passou.fora.push({ id, ...motivo });
    else passou.feitos.push(id);
    return proximo();
  }
  const { feitos, fora } = passou, nome = x => titulo(jogos.find(j => j.id === x)?.nome ?? '');
  passou = { feitos: [], fora: [] };
  if (!feitos.length && !fora.length) return;
  const pulados = fora.filter(x => x.pulou).map(x => x.id);
  const botao = pulados.length ? ['Traduzir mesmo assim', () => {
    pulados.forEach(x => mesmoAssim.add(x));
    fila.push(...pulados.filter(x => !fila.includes(x)));
    if (!tarefa) proximo();
  }] : null;
  const n = feitos.length === 1 ? '1 jogo traduzido' : `${feitos.length} jogos traduzidos`;
  const faltou = fora.map(x => `${nome(x.id)} (${x.porque})`).join(', ');
  avisa(
    !feitos.length && fora.length === 1
      ? `${nome(fora[0].id)} não foi traduzido: ${fora[0].porque}.`
      : `Fila terminada: ${n}.` + (faltou ? ` Ficou de fora: ${faltou}.` : ''),
    botao,
    !fora.length
  );
}
/** O jogo saiu da vez. Fora da fila, guarda o motivo para o resumo e chama o proximo. */
function pula(id, motivo, quieto) {
  if (quieto) return motivo;
  if (motivo) passou.fora.push({ id, ...motivo });
  return proximo();
}
/** Com `quieto` (fila), nao pergunta nem abre o jogo, e devolve por que ele ficou de fora. */
async function traduzir(id, forcar, quieto) {
  const t = tarefa = { id, fase: 'Lendo as falas', feitas: 0, total: 0, base: 0 };
  pinta();
  avisa();
  let erro;
  try {
    const falas = await chama('ler', { id });
    jogos = (await chama('comeco')).jogos;
    let j = jogos.find(x => x.id === id);
    if (temPt(j) && !forcar && !j.aplicado) {
      tarefa = null;
      pinta();
      if (quieto || fila.length) return pula(id, { porque: 'já traz português', pulou: true }, quieto);
      return avisa(
        'Este jogo já traz tradução em português, que costuma ser melhor que a nossa. Procure por ela nas opções do jogo.',
        ['Traduzir mesmo assim', () => traduzir(id, true)],
        true
      );
    }
    const d = await chama('textos', { id }), lg = j.de === 'auto' && falas.length > 5 ? lingua(falas) : 'en';
    if (SEM[lg] && !forcar && !j.aplicado) {
      tarefa = null;
      pinta();
      const porque = lg === 'pt' ? 'já está em português' : 'idioma que o tradutor não conhece';
      if (quieto || fila.length) return pula(id, { porque, pulou: true }, quieto);
      return avisa(SEM[lg], ['Traduzir mesmo assim', () => traduzir(id, true)]);
    }
    // guardado, para valer nas correcoes e no que aparecer durante o jogo
    if (lg === 'es') j = poe(await chama('opcao', { id, chave: 'de', valor: 'es' }));
    if (!Object.keys(d.t).length) {
      const c = Object.keys(d.nomes).filter(n => d.nomes[n] === n && cargo(n));
      if (c.length) {
        const r = await traduz(c.map(n => n.toLowerCase()), { de: j.de });
        c.forEach(n => {
          const v = r.get(n.toLowerCase());
          d.nomes[n] = v[0].toUpperCase() + v.slice(1);
        });
        await mudaNomes(id, d.nomes);
      }
    }
    const faltam = falas.filter(f => !Object.hasOwn(d.t, f));
    Object.assign(
      t,
      {
        fase: 'Traduzindo',
        total: falas.length,
        feitas: falas.length - faltam.length,
        base: falas.length - faltam.length,
        inicio: Date.now()
      }
    );
    pinta();
    let ult = 0, salvou = Date.now(), pend = [];
    const manda = async () => {
      const p = pend;
      pend = [];
      const salvar = Date.now() - salvou > 15000;
      if (salvar) salvou = Date.now();
      if (p.length) await chama('guardar', { id, pares: p, salvar });
    };
    await traduz(faltam, { de: j.de, nomes: d.nomes, marcas: d.marcas, parou: () => t.parar }, p => {
      t.feitas += p.length;
      pend.push(...p);
      viu(id, p);
      if (Date.now() - ult > 250) {
        ult = Date.now();
        pinta();
        manda().catch(e => {
          erro = e;
          t.parar = true;
        });
      }
    });
    await manda();
    t.fase = 'Gravando no jogo';
    pinta();
    if (!erro) poe(await chama('aplicar', { id, total: falas.length }));
    mostras[id] = null;
    if (!fila.length) descansa();
    if (!t.parar && !quieto) {
      await abre(id);
      if (aoVivo(j)) esquenta();
    }
  } catch (e) { erro = e; }
  tarefa = null;
  pinta();
  if (erro) falhou(erro);
  let motivo = t.parar ? { porque: 'parado antes do fim' } : null;
  if (erro) motivo = { porque: String(erro.message ?? erro).replace(/\.$/, '') };
  if (quieto || fila.length) return pula(id, motivo, quieto);
}
const esquenta = () => traduz(['Hello there.'], { urgente: true }).catch(falhou); // carrega o tradutor enquanto o jogo abre
const le = leitor({
  chama, traduz, viu, avisa: falhou, pinta: () => pinta(),
  jogo: id => jogos.find(x => x.id === id),
  nomes: async id => nomesDe[id] ??= (await chama('textos', { id })).nomes,
});
const nomesDe = {}, mudaNomes = (id, nomes) => {
  delete nomesDe[id];
  return chama('nomes', { id, nomes });
};
async function refaz(id, falas) {
  if (!falas.length) return;
  const j = jogos.find(x => x.id === id), d = await chama('textos', { id });
  await traduz(falas, { de: j.de, nomes: d.nomes, marcas: d.marcas }, pares => chama('guardar', { id, pares, salvar: true }));
  if (j.aplicado) poe(await chama('aplicar', { id, total: j.total }));
}

const ACAO = {
  fila: j => enfileira(j.id),
  vai: j => ocupado(j) && emFila(j) ? enfileira(j.id) : soTela(j) ? tenta(() => le.lendo(j.id)
      ? le.para()
      : abre(j.id)) : j.motor.startsWith('godot') ? tenta(async () => {
        poe(await chama('aplicar', { id: j.id, total: 0 }));
        await abre(j.id);
        esquenta();
      }) : pronto(j) ? tenta(async () => {
        await abre(j.id);
        if (aoVivo(j)) esquenta();
      }) : traduzir(j.id),
  favorito: j => tenta(async () => poe(await chama('favorito', { id: j.id, valor: !j.favorito }))),
  jogar: j => tenta(() => abre(j.id)), pasta: j => tenta(() => chama('pasta', { id: j.id })),
  restaurar: j => tenta(async () => {
    esqueceFila(j.id);
    poe(await chama('restaurar', { id: j.id }));
    avisa('O jogo voltou ao original. A tradução continua guardada aqui.', null, true);
  }),
  capa: j => tenta(async () => capou(j.id, await escolhe(j.id))),
  tirar: async j => avisa(`Tirar "${titulo(
j.nome
)}" da lista? O jogo volta ao original, e a tradução, as correções, a capa e a cópia dos saves são apagadas. ${await chama(
'editor_trocados',
{ id: j.id }
)
? 'Os saves que saíram do jogo quando você voltou à cópia também são apagados. '
: ''}O jogo e os saves que estão nele ficam.`, ['Tirar', () => tenta(async () => {
        if (le.lendo(j.id)) await le.para();
        const sumiu = await chama('tirar', { id: j.id });
        jogos = jogos.filter(x => x.id !== j.id);
        esqueceFila(j.id);
        passou = { feitos: passou.feitos.filter(x => x !== j.id), fora: passou.fora.filter(x => x.id !== j.id) };
        for (const m of [linhas, vivos, nomesDe, mostras]) delete m[j.id];
        esquece(j.id);
        ed.esquece(j.id);
        atual = null;
        aba('jogos');
        if (sumiu) avisa('Tirado da lista. Como a pasta do jogo não foi encontrada, o que estava dentro dela não pôde ser desfeito.');
  })]),
  editar: j => porBusca(j) ? aba('busca') : tenta(async () => {
    poe(await chama('editor_abre', { id: j.id }));
    aba('editor');
  }),
  nomes: () => {
    ver = 'nomes';
    aba('falas');
  }, falas: () => {
    ver = 'falas';
    aba('falas');
  },
};
$$('[data-acao]').forEach(b => b.onclick = () => {
  if (b.closest('#menu')) $('#menu').hidePopover();
  if (jogo()) ACAO[b.dataset.acao](jogo());
});
/** Liga ou desliga um ajuste do jogo `id`, mesmo que a pessoa ja esteja olhando outro. */
async function opcao(id, chave, valor) {
  const falta = chave === 'urm' && valor && await chama('urm_falta');
  const mostra = async () => { if (await chama('urm_escolhe')) await opcao(id, chave, valor); };
  if (falta) return avisa(falta, ['Mostrar o arquivo', () => tenta(mostra)], true);
  poe(await chama('opcao', { id, chave, valor }));
  if (chave !== 'tela') return;
  if (!valor && le.lendo(id)) await le.para();
  if (valor && (await chama('busca_estado', { id })).aberto) await le.liga(id);
}
$$('.op[data-chave]').forEach(b => {
  b.onclick = () => tenta(() => opcao(atual, b.dataset.chave, b.getAttribute('aria-checked') !== 'true'));
});
$('#de').onchange = e => tenta(async () => poe(await chama('opcao', { id: atual, chave: 'de', valor: e.target.value })));
$('#para').onclick = () => {
  fila = [];
  mesmoAssim.clear();
  tarefa.parar = true;
  tarefa.fase = 'Parando';
  pinta();
};
$('#aviso>button').onclick = () => avisa();

const ed = editor({ chama, el, jogo, avisa, falhou, tenta, abre }), bu = busca({ chama, jogo, avisa, tenta, abre });
function aba(n, quieto) {
  ed.sai();
  bu.sai();
  pagina = n;
  document.body.dataset.v = n;
  for (const p of ['jogos', 'grade', 'falas', 'editor', 'busca', 'dic', 'opcoes']) $('#p-' + p).hidden = p !== n;
  $$('.aba').forEach(b => {
    if (b.dataset.aba === n || (['falas', 'editor', 'busca'].includes(n) && b.dataset.aba === 'jogos'))
      b.setAttribute('aria-current', 'page');
    else b.removeAttribute('aria-current');
  });
  pinta();
  if (n === 'falas') {
    $('#falas-de').textContent = jogo() ? titulo(jogo().nome) : '';
    $('#busca').value = '';
    $('#achados').replaceChildren();
    procura();
    if (!quieto) $('#sai').focus({ focusVisible: false });
  }
  if (n === 'dic') $('#frase').focus();
  if (n === 'busca') {
    $('#bu-nome').textContent = titulo(jogo().nome);
    bu.entra();
    $('#bu-sai').focus({ focusVisible: false });
  }
  if (n === 'editor') {
    $('#ed-nome').textContent = titulo(jogo().nome);
    ed.entra();
    if (!quieto) $('#ed-sai').focus({ focusVisible: false });
  }
  if (n === 'jogos' && document.activeElement?.closest('section')?.hidden)
    ($('#vai').hidden || $('#vai').disabled ? linhas[atual]?.li : $('#vai'))?.focus({ focusVisible: false });
}
$('#sai').onclick = () => sai(() => aba('jogos'));
$('#ed-sai').onclick = $('#bu-sai').onclick = () => aba('jogos');
$$('.aba').forEach(b => b.onclick = () => sai(() => aba(b.dataset.aba)));

let relogio;
const depois = (f, ms) => {
  clearTimeout(relogio);
  relogio = setTimeout(f, ms);
};
async function procura() {
  const j = jogo(), cx = $('#achados'), q = $('#busca').value.trim().toLowerCase(), dica = $('#dica');
  $$('[data-ver]').forEach(b => b.setAttribute('aria-pressed', b.dataset.ver === ver));
  $('#novo').hidden = ver !== 'nomes' || !j;
  if (!j) {
    cx.replaceChildren();
    dica.textContent = '';
    return;
  }
  const d = await tenta(() => chama('textos', { id: j.id }));
  if (!d || j.id !== atual) return;
  const l = Object
    .entries(ver === 'nomes' ? d.nomes : d.t)
    .filter(([a, b]) => !q || a.toLowerCase().includes(q) || b.toLowerCase().includes(q)),
    mostra = l.slice(0, 80);
  dica.textContent = ver === 'nomes'
    ? 'O nome da esquerda sempre aparece como o da direita.'
    : !Object.keys(d.t).length
    ? 'Traduza o jogo primeiro; as falas aparecem aqui.'
    : `${num(l.length)} falas`
    + (l.length > 80 ? ', mostrando 80. Procure para achar outra.' : '.')
    + ' A correção vale na próxima vez que abrir o jogo.';
  const sujas = [...cx.querySelectorAll('.sujo')], ja = new Set(sujas.map(x => x.dataset.o)); // a busca nao apaga o que esta sendo digitado
  arruma(cx, [...sujas, ...mostra.filter(([o]) => !ja.has(o)).map(([o, p]) => {
    const c = el(ver === 'nomes' ? 'input' : 'textarea', { value: p, spellcheck: false }),
      b = el('button', { type: 'button', className: 'q', textContent: 'Salvar', disabled: true });
    c.setAttribute('aria-label', 'Tradução de: ' + o);
    c.oninput = () => {
      b.disabled = !c.value.trim() || c.value === p;
      b.textContent = 'Salvar';
      c.parentNode.classList.toggle('sujo', c.value !== p);
    };
    const nome = ver === 'nomes';
    b.onclick = () => tenta(async () => {
      const v = c.value;
      b.disabled = true;
      try {
        if (nome)
          await refaz(j.id, await mudaNomes(j.id, { ...(await chama('textos', { id: j.id })).nomes, [o]: v.trim() }));
        else await chama('corrigir', { id: j.id, original: o, nova: v });
      } catch (e) {
        b.disabled = false;
        throw e;
      }
      p = v;
      velhas(j.id);
      if (c.value === v) {
        b.textContent = 'Salvo';
        c.parentNode.classList.toggle('sujo', false);
      }
    });
    const par = el('div', { className: 'par' }, el('span', {}, o), c, b);
    par.dataset.o = o;
    return par;
  })]);
}
$('#busca').oninput = () => depois(procura, 180);
$$('[data-ver]').forEach(b => b.onclick = () => sai(() => {
  ver = b.dataset.ver;
  procura();
}));
$('#novo').onclick = () => {
  const a = el('input', { placeholder: 'Nome no jogo' }),
    c = el('input', { placeholder: 'Como deve aparecer' }),
    b = el('button', { type: 'button', className: 'p', textContent: 'Salvar' }),
    id = atual;
  a.setAttribute('aria-label', 'Nome no jogo');
  c.setAttribute('aria-label', 'Como deve aparecer');
  const par = el('div', { className: 'par' }, a, c, b);
  par.oninput = () => par.classList.toggle('sujo', !!(a.value.trim() || c.value.trim()));
  b.onclick = () => a.value.trim() && c.value.trim() && tenta(async () => {
    b.disabled = true;
    try {
      await refaz(id, await mudaNomes(id, { ...(await chama('textos', { id })).nomes, [a.value.trim()]: c.value.trim() }));
    } catch (e) {
      b.disabled = false;
      throw e;
    }
    velhas(id);
    par.classList.toggle('sujo', false);
    procura();
  });
  $('#achados').prepend(par);
  a.focus();
};

$('#frase').oninput = () => depois(async () => {
  const f = $('#frase').value.trim();
  if (!f) {
    $('#trad').textContent = '';
    return $('#palavras').replaceChildren();
  }
  await tenta(async () => { const es = lingua([f]) === 'es' ? 'es' : 'auto', r = await traduz([f], { urgente: true, de: es });
    if (f !== $('#frase').value.trim()) return;
    $('#trad').textContent = r.get(f);
    const p = idioma(f) === 'ja'
      ? [...new Intl.Segmenter('ja', { granularity: 'word' }).segment(f)].filter(x => x.isWordLike).map(x => x.segment)
      : f.toLowerCase().match(/[a-zà-ÿ][a-zà-ÿ'’-]+/g) ?? [],
      u = [...new Set(p)].slice(0, 40);
    if (u.length < 2) return $('#palavras').replaceChildren();
    const m = await traduz(u, { urgente: true, de: es });
    if (f === $('#frase').value.trim())
      $('#palavras').replaceChildren(
        ...u.map(w => el('div', {}, el('dt', {}, w), el('dd', {}, m.get(w).toLowerCase().replace(/[.!]$/, ''))))
  ); });
}, 350);

const entrou = j => {
  filtro = '';
  $$('.filtro').forEach(i => i.value = '');
  poe(j);
  vaiPara(j.id);
  $('#vai').focus({ focusVisible: false });
};
const soltou = async l => { for (const caminho of l) await tenta(async () => entrou(await chama('adicionar', { caminho }))); };
const soma = () => tenta(async () => {
  const j = await chama('escolher');
  if (j) entrou(j);
});
$$('.soma').forEach(b => b.onclick = soma);
$$('.varios').forEach(b => b.onclick = () => tenta(async () => {
  const r = await chama('escolher_varios');
  if (!r) return;
  jogos = r.jogos;
  pinta();
  const achou = r.novos === 1 ? '1 jogo adicionado' : r.novos ? `${num(r.novos)} jogos adicionados` : 'Nenhum jogo novo nessa pasta';
  const ficou = r.fora === 1 ? 'pasta ficou' : 'pastas ficaram';
  avisa(`${achou}.` + (r.fora ? ` ${num(r.fora)} ${ficou} de fora; se for jogo, adicione um por um.` : ''), null, r.novos > 0);
}));
T.webview.getCurrentWebview().onDragDropEvent(({ payload: p }) => {
  document.body.classList.toggle('sobre', p.type === 'enter' || p.type === 'over');
  if (p.type === 'drop') soltou(p.paths);
});
T.event.listen('tela', ({ payload }) => le.recebe(payload));
T.event.listen('visto', ({ payload: { id, o, p } }) => o !== p && viu(id, [[o, p]]));
T.event.listen('pedido', async ({ payload: { n, id, texto } }) => {
  let r = '';
  try {
    const d = nomesDe[id] ??= (await chama('textos', { id })).nomes, j = jogos.find(x => x.id === id);
    r = (await traduz([texto], { de: j?.de, nomes: d, urgente: true })).get(texto) ?? '';
    if (r !== texto) viu(id, [[texto, r]]);
  } catch (e) { falhou(e); }
  chama('responder', { n, texto: r });
});
$('#max').onclick = () => T.window.getCurrentWindow().toggleMaximize();
$('#min').onclick = () => T.window.getCurrentWindow().minimize();
$('#fecha').onclick = () => T.window.getCurrentWindow().close();
document.addEventListener('contextmenu', e => { if (!e.target.closest('input,textarea,#vivo,#trad')) e.preventDefault(); });
tenta(async () => {
  const c = await chama('comeco');
  jogos = c.jogos;
  const auto = Math.max(1, Math.min(4, Math.floor(c.nucleos / 2), Math.round(c.memoria / 4))),
    s = $('#proc'),
    teto = Math.max(1, Math.min(8, c.nucleos - 1));
  s.append(
    el('option', { value: 0 }, `Automático (${auto} de ${c.nucleos} núcleos)`),
    ...[1, 2, 4, 6, 8].filter(x => x <= teto).map(x => el('option', { value: x }, x === 1 ? '1 núcleo, para PC fraco' : `${x} núcleos`))
  );
  s.value = [...s.options].some(o => +o.value === c.processos) ? c.processos : 0;
  const usa = () => {
    recursos.maximo = +s.value || auto;
    const gb = (recursos.maximo * 0.6 + 0.3).toLocaleString('pt-BR', { maximumFractionDigits: 1 });
    $('#proc-dica').textContent = `Usa cerca de ${gb} GB de memória enquanto traduz; japonês usa mais. Mais núcleos terminam antes.`;
  };
  usa();
  s.onchange = () => tenta(async () => {
    usa();
    ajusta();
    await chama('opcoes', { processos: +s.value });
  });
  pinta();
  const pc = { ...await chama('pc'), memoria: c.memoria, nucleos: c.nucleos };
  $('#versao').textContent = pc.versao;
  $('#relato').onclick = () => tenta(async () => {
    await navigator.clipboard.writeText(relato({ pc, jogo: jogo(), jogos, erros }));
    avisa('Relatório copiado. Agora é só colar na mensagem de quem vai ajudar.', null, true);
  });
  $('#licencas').onclick = () => tenta(() => chama('licencas'));
});
