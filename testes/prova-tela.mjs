// Prova da tela no programa de verdade. Durante um ajuste, rode so a parte mexida; tudo, uma vez, antes de entregar.
// Uso: node testes/prova-tela.mjs <porta> <pasta das fotos> [partes separadas por virgula]
// Partes: lista, menu, falas, dicionario, traduz, tamanhos. "tirar" so roda se for pedida: ela TIRA TODOS os jogos da lista de teste.
// busca: abre o jogo de JOGO_NOVO pela tela e o deixa aberto no fim.
// editor: o jogo tem de abrir com --remote-debugging-port.
//   No package.json da copia, em chromium-args. Com a janela coberta o jogo congela; para evitar, ponha tambem
//   --disable-backgrounding-occluded-windows --disable-features=CalculateNativeWinOcclusion
//   JOGO=nome PORTA_JOGO=9556 node testes/prova-tela.mjs 9444 <pasta> editor
// Os jogos vem de fora, pelo nome que aparece na lista. Use sempre copias:
//   JOGO_PRONTO  ja traduzido (e mais um qualquer, tambem traduzido)
//   JOGO_RPG     RPG Maker MV ou MZ, com bastante texto, ainda sem traduzir
//   JOGO_NOVO    Godot ou Unity que nunca foi aberto pelo programa
import path from 'node:path';
import { conecta, espera } from './janela.mjs';

const [porta, pasta, pedidas] = process.argv.slice(2);
const { JOGO_PRONTO: PRONTO = '', JOGO_RPG: RPG = '', JOGO_NOVO: NOVO = '' } = process.env;
const j = await conecta(porta), { roda, tecla, tamanho } = j;
let falhas = 0;
const ok = (nome, passou, visto = '') => {
  if (!passou) falhas++;
  console.log(passou ? 'PASS' : 'FAIL', nome, passou ? '' : JSON.stringify(visto));
};
const foto = nome => j.foto(path.join(pasta, nome + '.png'));
const foco = () => roda(
  `const a = document.activeElement; return (a.id || a.className) + '|' + (a.ariaLabel || a.innerText || '').slice(0, 40)`
);
const abre = nome => roda(`qa('.j').find(b => b.innerText.includes(${JSON.stringify(nome)})).click(); await d(700)`);
const clica = seletor => roda(`const b = q(${JSON.stringify(seletor)}); b.focus(); b.click(); await d(350)`);
const filtra = v => roda(`const i = q('#lado .filtro'); i.value = '${v}'; i.dispatchEvent(new Event('input'))`);
const digita = v => roda(`const c = q('#achados textarea'); c.value = ${v}; c.dispatchEvent(new Event('input', { bubbles: true }))`);
const cor = () => roda(`return getComputedStyle(document.documentElement).getPropertyValue('--ac')`);
const SEM_ROLAGEM_LATERAL = `return document.documentElement.scrollWidth <= innerWidth
  && qa('section:not([hidden])').every(s => s.scrollWidth <= s.clientWidth)`;

const outro = await roda(
  `return qa('.j').map(b => b.ariaLabel).find(x => x.endsWith(', Traduzido') && !x.includes(${JSON.stringify(PRONTO)}))?.split(',')[0]`
);
await roda(`q('[data-aba=jogos]').click()`);

const PARTES = {
  async lista() {
    await filtra(PRONTO.toLowerCase());
    ok('busca acha 1', await roda(`return qa('.j').length`) === 1);
    await filtra('zzz');
    ok('busca vazia avisa', await roda(`return q('#lista').innerText.includes('Nenhum jogo')`));
    await filtra('');
    await abre(PRONTO);
    const antes = await cor(), ultimo = await roda(`return q('#lista').lastElementChild.innerText.includes(${JSON.stringify(PRONTO)})`);
    await roda(`q('.j[aria-current=true]').focus()`);
    await (ultimo ? tecla('ArrowUp', 38) : tecla('ArrowDown', 40));
    ok('seta troca o jogo', !(await roda(`await d(500); return q('#nome').textContent`)).includes(PRONTO));
    ok('cor muda com o jogo', antes !== await cor());
    await tamanho(1200, 720);
    await abre(PRONTO);
    const alturas = await roda(`const p = q('#p-jogos'); return [p.scrollHeight, p.clientHeight]`);
    ok('cabe em 1200x720 sem rolar', alturas[0] <= alturas[1] + 1, alturas);
    await foto('jogo');
    await tamanho();
  },
  // abre de verdade o primeiro jogo que so traduz pela tela; o texto precisa aparecer, ficar sem piscar e parar quando mandar
  async leitura() {
    const jogo = await roda(`return qa('.j').map(b => b.ariaLabel).find(x => x.endsWith(', Pela tela'))?.split(',')[0]`);
    ok('há um jogo que só traduz pela tela', !!jogo);
    if (!jogo) return;
    await abre(jogo);
    ok('botão diz Jogar e traduzir', await roda(`return q('#vai').innerText.trim()`) === 'Jogar e traduzir');
    ok('sem Traduzir antes nem Editar', await roda(`return !qa('#acts button').some(b => b.offsetParent && /Editar/.test(b.innerText))`));
    await roda(`window.lido = [];
      window.larga = await window.__TAURI__.event.listen('tela', ({ payload: p }) => { if (p.tipo === 'linhas') lido.push([Date.now(), p.linhas.map(l => l.t)]); })`);
    await clica('#vai');
    await espera(25000);
    const lido = JSON.parse(await roda(`larga(); return JSON.stringify(lido)`));
    ok('leu texto da janela do jogo', lido.some(x => x[1].length), lido);
    ok('não pisca: no máximo 12 mudanças em 25 s', lido.length <= 12, lido.length);
    ok('mostra a tradução', await roda(`return !!q('#vivo small') && q('#vivo').innerText.trim().length > 0`));
    ok(
      'avisa que está lendo',
      (await roda(`return q('#sobre').textContent`)).startsWith('Lendo a tela'),
      await roda(`return q('#sobre').textContent`)
    );
    await foto('leitura');
    ok('botão vira Parar de traduzir', await roda(`return q('#vai').innerText.trim()`) === 'Parar de traduzir');
    await clica('#vai');
    await espera(1500);
    ok('para quando manda', await roda(`return q('#vai').innerText.trim()`) === 'Jogar e traduzir');
    console.log('AVISO o jogo ficou aberto: feche por número de processo');
  },
  async menu() {
    await abre(PRONTO);
    await clica('#mais');
    ok('menu abre com foco', (await foco()).includes('favoritos'), await foco());
    await tecla('ArrowDown', 40);
    ok('seta anda no menu', (await foco()).includes('Nomes'), await foco());
    await tecla('Escape', 27);
    ok('Esc fecha o menu e volta', (await foco()).startsWith('mais'), await foco());
  },
  async falas() {
    await abre(PRONTO);
    await clica('[data-acao=falas]');
    await abre(outro);
    ok(
      'trocar de jogo mostra as falas dele',
      await roda(`return !q('#p-falas').hidden && q('#falas-de').textContent.includes(${JSON.stringify(outro)})`)
    );
    await roda(`q('#busca').focus()`);
    await tecla('Escape', 27);
    ok('Esc no campo de busca não sai', await roda(`return !q('#p-falas').hidden`));
    await roda(`window.antes = q('#achados textarea').value`);
    await digita(`'Teste da prova'`);
    await roda(`const b = q('#busca'); b.value = 'zzzz'; b.dispatchEvent(new Event('input')); await d(500)`);
    ok('busca não apaga o que foi digitado', await roda(`return q('#achados textarea')?.value === 'Teste da prova'`));
    await abre(PRONTO);
    ok(
      'avisa antes de perder a correção',
      await roda(`return q('#aviso').innerText.includes('não foi salva') && q('#achados textarea').value === 'Teste da prova'`)
    );
    await roda(`q('#aviso>button:last-child').click()`);
    await digita('window.antes + " "');
    await clica('#achados .par button');
    ok('salvou', await roda(`return q('#achados .par button').textContent === 'Salvo' && !q('#achados .sujo')`));
    await digita('window.antes');
    await clica('#achados .par button');
    await clica('#sai');
    ok('voltar leva o foco ao botão', (await foco()).startsWith('vai'), await foco());
  },
  async dicionario() {
    await clica('[data-aba=dic]');
    await roda(`const t = q('#frase'); t.value = 'You hear footsteps coming closer.'; t.dispatchEvent(new Event('input'));
      for (let i = 0; i < 80 && !qa('#palavras div').length; i++) await d(100)`);
    ok('dicionário traduz a frase e as palavras', await roda(`return q('#trad').textContent.length > 5 && qa('#palavras div').length > 3`));
    await clica('[data-aba=jogos]');
  },
  async traduz() {
    await abre(RPG);
    await roda(`q('#vai').click(); await d(9000)`);
    await foto('traduzindo');
    ok('andamento à vista', await roda(`return !q('#anda').hidden && /^\\d+%$/.test(q('#pct').textContent)`));
    ok('Falas e Mais à mão, Tirar travado', await roda(`const v = s => q(s).offsetWidth > 0;
      return v('[data-acao=falas]') && v('#mais') && q('[data-acao=tirar]').disabled`));
    await abre(PRONTO);
    ok('outro jogo não mostra o andamento', await roda(`return q('#anda').hidden`));
    await abre(RPG);
    await roda(`q('#para').click(); while (!q('#anda').hidden) await d(50)`);
    ok(
      'parado: Jogar como está',
      await roda(`const b = q('[data-acao=jogar]'); return !b.hidden && b.textContent.trim() === 'Jogar como está'`)
    );
  },
  async tamanhos() {
    await tamanho(960, 600);
    await abre(PRONTO);
    ok('960 px: botões numa linha só', await roda(`return new Set(qa('#acts button:not([hidden])').map(b => b.offsetTop)).size === 1`));
    for (const l of [960, 1200]) { // jogo novo, sem o botão "Jogar como está"
      await tamanho(l, l === 960 ? 600 : 720);
      await abre(NOVO);
      ok(
        l + ' px: com Editar jogo ainda numa linha só',
        await roda(`return new Set(qa('#acts button:not([hidden])').map(b => b.offsetTop)).size === 1`)
      );
    }
    await tamanho(960, 600);
    await abre(RPG);
    await clica('[data-acao=editar]');
    ok('960 px sem rolagem lateral: editor', await roda(SEM_ROLAGEM_LATERAL));
    await clica('#ed-sai');
    await clica('[data-acao=restaurar]');
    await abre(PRONTO);
    await clica('#mais');
    ok('menu inteiro dentro da janela', await roda(`const r = q('#menu').getBoundingClientRect(); q('#menu').hidePopover();
      return r.bottom <= innerHeight && r.right <= innerWidth`));
    for (const a of ['jogos', 'grade', 'dic', 'opcoes']) {
      await clica(`[data-aba=${a}]`);
      ok('960 px sem rolagem lateral: ' + a, await roda(SEM_ROLAGEM_LATERAL));
    }
    await tamanho(1920, 1040);
    await clica('[data-aba=grade]');
    await foto('grade-grande');
    await roda(`const k = qa('.k').find(b => b.ariaLabel.includes(${JSON.stringify(PRONTO)})); k.focus(); k.click(); await d(300)`);
    ok('da grade para o jogo sem perder o foco', (await foco()).startsWith('vai'), await foco());
    await foto('jogo-grande');
    await tamanho();
  },
  async editor() {
    const nome = process.env.JOGO ?? RPG;
    await abre(nome);
    await clica('[data-acao=editar]');
    ok('página do editor no lugar da do jogo', await roda(`return !q('#p-editor').hidden && q('#p-jogos').hidden && qa('.j').length > 0`));
    await roda(`for (let i = 0; i < 20 && !q('#ed-estado').textContent.includes('fechado'); i++) await d(300)`);
    ok(
      'fechado: diz o que fazer',
      await roda(`return !q('#ed-abre').hidden && q('#ed-estado').textContent.includes('fechado') && q('#ed-cx').hidden`)
    );
    if (!process.env.PORTA_JOGO) return clica('#ed-sai');
    await provaEditor(nome, process.env.PORTA_JOGO);
  },
  async busca() { // precisa do JOGO_NOVO na lista, fechado
    await abre(NOVO);
    await clica('[data-acao=editar]');
    await roda('await d(1500)');
    ok('busca fechada: diz o que fazer', await roda(`return !q('#p-busca').hidden && !q('#bu-abre').hidden && q('#bu-cx').hidden`));
    await clica('#bu-abre');
    await roda(`for (let i = 0; i < 60 && q('#bu-cx').hidden; i++) await d(250); await d(3000)`);
    ok('busca aberta: pede o número', await roda(`return !q('#bu-cx').hidden && q('#bu-recado').textContent.startsWith('Digite')`));
    const procura = v => roda(`q('#bu-valor').value = '${v}'; q('#bu-form').requestSubmit(); await d(100);
      while (q('#bu-vai').disabled) await d(50); return q('#bu-recado').textContent + ' | ' + q('#aviso').innerText`);
    ok('zero é recusado com explicação', (await procura('0')).includes('zero aparece'));
    ok('letra é recusada', (await procura('abc')).includes('Digite um número'));
    const r = await procura('1280'); // largura da janela do jogo
    ok('acha e diz o próximo passo', /Achei 1280 em [\d.]+ lugares/.test(r), r);
    await clica('#bu-zera');
    const m = await procura('1.280');
    ok('ponto de milhar acha o mesmo número', /Achei 1\.280 em [\d.]+ lugares/.test(m), m);
    ok('muitos lugares: não deixa mudar', await roda(`return q('#bu-novo').hidden`));
    await tamanho(960, 600);
    ok('960 px sem rolagem lateral: busca', await roda(SEM_ROLAGEM_LATERAL));
    await foto('busca');
    await tamanho();
    await clica('#bu-sai');
    console.log('AVISO feche o jogo que esta prova abriu');
  },
  async tirar() {
    for (let n = await roda(`return qa('.j').length`); n > 0; n--) {
      await roda(`q('.j').click(); await d(150); q('[data-acao=tirar]').click(); await d(150)`);
      ok('confirmação recebe o foco', (await foco()).includes('Tirar'), await foco());
      await roda(`q('#aviso .p').click(); await d(700)`);
    }
    ok('sem jogos mostra onde soltar', await roda(`return !q('#vazio').hidden && (await T('comeco')).jogos.length === 0`));
  },
};

/** Muda no programa, confere no jogo, salva, fecha, reabre e confere de novo. */
async function provaEditor(nome, porta) {
  let g;
  const abreJogo = async () => {
    await clica('#ed-abre');
    for (let i = 0; i < 60 && !g; i++) {
      await espera(500);
      g = await conecta(porta, /index\.html/).catch(() => null);
    }
    for (let i = 0; i < 40 && !(await g.roda(`return /Title/.test(window.SceneManager?._scene?.constructor.name)`)); i++) await espera(400);
    await espera(1500);
    await g.roda('SceneManager.isGameActive = () => true');
  };
  const estado = () => roda(`await d(2200); return q('#ed-estado').textContent`);
  const poe = (rotulo, v) => roda(`const c = qa('#ed-lista input').find(x => x.ariaLabel === ${JSON.stringify(rotulo)});
    c.focus(); c.value = '${v}'; c.dispatchEvent(new Event('change')); c.blur(); await d(1500); return c.value`);
  const procura = v => roda(`const b = q('#ed-busca'); b.value = '${v}'; b.dispatchEvent(new Event('input')); await d(200)`);

  await abreJogo();
  ok('no título: diz o que fazer', (await estado()).includes('tela de título'), await estado());
  await g.roda('DataManager.setupNewGame(); SceneManager.goto(Scene_Map); await d(3500)');
  ok('jogo aberto aparece', (await estado()).startsWith('Jogo aberto'), await estado());
  await foto('editor-grupo');

  const pistas = await g.roda(`
    const a = $gameParty.allMembers()[0], livre = l => l.find(x => x && x.name) ?? null;
    // jogo sem nenhum nome: usa uma variavel e uma chave em uso
    if (!$dataSystem.variables.some(Boolean)) { $gameVariables.setValue(1, 3); $gameSwitches.setValue(1, true); }
    const nomeado = (l, usa) => l.findIndex((n, i) => i && n && usa(i));
    return { quem: a?.actorId(), item: livre($dataItems)?.id, arma: livre($dataWeapons)?.id,
      variavel: nomeado($dataSystem.variables, i => typeof $gameVariables.value(i) === 'number'),
      chave: nomeado($dataSystem.switches, i => !$gameSwitches.value(i) && !/</.test($dataSystem.switches[i])) }`);
  const semNome = pistas.variavel < 0;
  if (semNome) pistas.variavel = pistas.chave = 1;
  console.log('pistas', JSON.stringify(pistas));
  const agora = () => g.roda(`const a = $gameParty.allMembers()[0]; return [$gameParty.gold(), a.param(2), ${pistas.item
    ? `$gameParty.numItems($dataItems[${pistas.item}])` : '-1'}, $gameVariables.value(${pistas.variavel}), $gameSwitches.value(${pistas.chave})]`);
  const quem = await roda(`return qa('#ed-lista h3').find(h => h.textContent)?.textContent`);
  const quero = [1234, 77, pistas.item ? 5 : -1, 42, !semNome];
  await poe('Dinheiro', '1.234');
  await poe('Ataque de ' + quem, 77);
  await clica('[data-ed=itens]');
  await espera(1500);
  if (pistas.item) {
    await procura('item ' + pistas.item);
    await roda(`const c = qa('.item').find(x => x.querySelector('small').textContent.endsWith('item ${pistas.item}')).querySelector('input');
      c.focus(); c.value = '5'; c.dispatchEvent(new Event('change')); c.blur(); await d(1500)`);
    await procura('');
  } else console.log('AVISO este jogo não tem item com nome');
  await espera(3000);
  await foto('editor-itens');
  await clica('[data-ed=valores]');
  await espera(1500);
  for (const [tipo, id] of [['variável', pistas.variavel], ['chave', pistas.chave]]) {
    await procura(`${tipo} ${id}`);
    await roda(`const c = qa('.item').find(x => x.textContent.toLowerCase().includes('${tipo} ${id}')), i = c.querySelector('input');
      if (i) { i.focus(); i.value = '42'; i.dispatchEvent(new Event('change')); i.blur(); } else c.querySelector('button').click(); await d(1500)`);
  }
  await procura('');
  await espera(6000);
  await foto('editor-valores');
  ok('mudou no jogo aberto', JSON.stringify(await agora()) === JSON.stringify(quero), await agora());
  ok(
    'cópia dos saves feita',
    await roda(`return /Cópia dos|Antes da/.test(q('#ed-copia').textContent)`),
    await roda(`return q('#ed-copia').textContent`)
  );
  ok(
    'salvou',
    await g.roda(
      '$gameSystem.onBeforeSave(); return String(await DataManager.saveGame(1))'
    ) === (await g.roda('return Utils.RPGMAKER_NAME') === 'MV' ? 'true' : '0')
  );

  const fechaJogo = async () => {
    g.roda('nw.App.quit()');
    await espera(2500);
    console.log('fechando:', await fetch(`http://127.0.0.1:${porta}/json`).then(() => 'AINDA ABERTO', () => 'fechou'));
    g.fecha();
    g = null;
    await espera(7000);
  };
  await fechaJogo();
  ok('percebe que o jogo fechou', (await estado()).includes('fechado'), await estado());
  await abreJogo();
  await g.roda('await DataManager.loadGame(1)'); // le antes de o mapa rodar: um evento do jogo pode dar mais itens
  const depois = await agora();
  ok('continua depois de reabrir', JSON.stringify(depois) === JSON.stringify(quero), depois);
  await fechaJogo();
  await clica('#ed-sai');
  await clica('[data-acao=restaurar]');
  ok(
    'voltou ao original',
    await roda(`return (await T('comeco')).jogos.find(x => x.nome.includes('${nome.replaceAll(' ', '')}')).editor === false`)
  );
}

for (const nome of pedidas ? pedidas.split(',') : ['lista', 'menu', 'falas', 'dicionario', 'traduz', 'tamanhos']) await PARTES[nome]();
ok('sem erro na página', !j.erros.length, j.erros);
console.log(falhas ? `RUIM: ${falhas}` : 'TUDO PASSOU');
process.exit(falhas ? 1 : 0);
