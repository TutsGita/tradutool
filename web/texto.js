// Separa os codigos do jogo do texto, decide o que traduzir e guarda as palavras de menu.
const BASE = String.raw`\{\{|\{[^{}]*\}|<[^<>]{1,80}>|%\([^)]*\)[a-z]|%[sd]|%\d+|\\[A-Za-z]+(?:\[[^\]]*\]|<[^<>]*>)?|\\[^A-Za-z\s]|\n`,
  COD = new RegExp(String.raw`\[\[|\[[^\[\]]*\]|` + BASE, 'g');
// No RPG Maker colchete e fala ("[A porta abre.]"), menos os atalhos que o jogo define ("[cor1]"): `marcas` traz esses.
const feitos = new WeakMap();
// "\fiOi": negrito, italico e normal vem colados na palavra; sem isto ela passaria por codigo e ficaria sem traduzir.
const COLADO = String.raw`\\f[bir](?![\[<])|`;
function cod(marcas) {
  if (!marcas) return COD;
  if (!feitos.has(marcas)) {
    const atalhos = [...marcas].map(m => String.raw`\[${m.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\]|`).join('');
    feitos.set(marcas, new RegExp(atalhos + COLADO + BASE, 'gi'));
  }
  return feitos.get(marcas);
}
const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const des = s => s
  .replace(/&lt;/g, '<')
  .replace(/&gt;/g, '>')
  .replace(/&quot;/g, '"')
  .replace(/&#39;/g, "'")
  .replace(/&nbsp;/g, ' ')
  .replace(/&amp;/g, '&');
const VAR = /^(\[[^\[]|%|\\(?:[VNP]|\w*Name)\[)/i; // valor que aparece na frase: conta como palavra
const vale = (c, marcas) => VAR.test(c) && !(marcas && c[0] === '[');

export function separa(s, marcas) {
  s = s.replace(/(?<![\w{\[-])([A-Za-z])-(?=\1(?:[a-z']|\b(?!-?\1?\b\W*$)))/gi, ''); // "T-That": o gaguejo confunde o tradutor
  const p = [];
  let u = 0;
  for (const m of s.matchAll(cod(marcas))) {
    if (m.index > u) p.push(s.slice(u, m.index));
    p.push({ c: m[0] });
    u = m.index + m[0].length;
  }
  if (u < s.length) p.push(s.slice(u));
  const solto = x => typeof x === 'string' ? !x.trim() : !vale(x.c, marcas);
  let a = 0, b = p.length;
  while (a < b && solto(p[a])) a++;
  while (b > a && solto(p[b - 1])) b--;
  const t = x => x.map(y => y.c ?? y).join(''), meio = p.slice(a, b), cods = [];
  const mm = t(meio), ei = /^\s*/.exec(mm)[0], ef = /\s*$/.exec(mm)[0];
  let html = meio.map(x => x.c ? (cods.push(x.c), `<img id=${cods.length - 1}>`) : esc(x)).join('').trim();
  return { antes: t(p.slice(0, a)) + ei, depois: ef + t(p.slice(b)), html, cods, marcas };
}
export function junta(p, h) {
  const vi = new Set();
  let s = h.replace(/<img[^>]*?id="?(\d+)"?[^>]*>(?:<\/img>)?/g, (m, n) => {
    if (vi.has(n)) return '';
    vi.add(n);
    const c = p.cods[n] ?? '';
    return vale(c, p.marcas) ? `\u0001${c}\u0002` : c;
  });
  s = des(s.replace(/<\/?img[^>]*>/g, ''))
    .replace(/([A-Za-zÀ-ÿ,;:.!?])\u0001/g, '$1 ')
    .replace(/\u0002(?=[A-Za-zÀ-ÿ])/g, ' ')
    .replace(/[\u0001\u0002]/g, '');
  p.cods.forEach((c, i) => { if (!vi.has(String(i))) s += c; });
  return p.antes + s.trim() + p.depois;
}
// coreano, russo, arabe, tailandes, hindi: sem modelo aqui
const OUTRA = /[\uac00-\ud7af\u0400-\u04ff\u0600-\u06ff\u0e00-\u0e7f\u0900-\u097f]/;
const conta = (s, r) => (s.match(r) ?? []).length;
/** Lingua da maioria dos textos: en, es, ja, pt ou outra. */
export function lingua(l) {
  const a = l.length > 4000 ? l.filter((_, i) => i % Math.ceil(l.length / 4000) === 0) : l,
    s = a.map(x => nu(x)).join('\n'),
    n = a.filter(x => OUTRA.test(x)).length;
  if (n > a.length / 2) return 'outra';
  if (a.filter(x => idioma(x) === 'ja').length > a.length / 2) return 'ja';
  const v = {
    en: conta(s, /\b(the|you|and|to|is|it|of|that|what|this|are|don't|for|with|have|not|my|your|was|be|do|they)\b/gi),
    es: conta(s, /\b(el|la|los|las|es|una|por|con|pero|muy|del|al|lo|yo|hay|eso|esto|que|te|su|sus|y)\b|[¿¡ñ]/gi),
    pt: conta(s, /\b(os|um|uma|por|com|mas|muito|do|da|dos|das|isso|que|te|seu|sua|e|em|eu)\b|[ãõ]|ç/gi)
  };
  return Object.keys(v).reduce((x, y) => v[y] > v[x] ? y : x);
}
/** O autor quebrou a frase para caber na caixa: emenda, porque o tradutor precisa dela inteira. */
export function emenda(s) {
  const l = s.split('\n'), r = [l[0]];
  for (const x of l.slice(1)) {
    const a = nu(r.at(-1)), b = nu(x);
    if (a && b && !/\\[!^]\s*$/.test(r.at(-1)) && !/[.!?…:;"”»)\]>*~\-]$/.test(a) && (/^[a-zà-ÿ]/.test(b) || a.length > 24))
      r[r.length - 1] = r.at(-1).trimEnd() + ' ' + x.trimStart();
    else r.push(x);
  }
  return r.join('\n');
}
export const idioma = s => /[\u3040-\u30ff\u4e00-\u9fff]/.test(s) ? 'ja' : 'en';
export const nu = (s, marcas) => s.replace(cod(marcas), ' ').replace(/\s+/g, ' ').trim();
export function serve(s, marcas) {
  const n = nu(s, marcas);
  if (OUTRA.test(n)) return false;
  if (idioma(n) === 'ja') return true;
  if (!/[A-Za-zÀ-ÿ]{2}/.test(n) || n.length > 4000) return false;
  if (/^(https?:|www\.)/.test(n) || !/\s/.test(n) && (/[_/\\]|\.\w{2,4}$/.test(n) || /^[A-Z][a-z]+(?:[A-Z][a-z]+)+$/.test(n))) return false;
  return true;
}
export function repetido(t, o) {
  return t.length > 60 && t.length > o.length * 3 || /(.{1,12}?)\1{9,}/.test(t) && !/(.{1,12}?)\1{9,}/.test(o);
}
const M = {};
for (const l of `
  Yes=Sim|No=Não|OK=OK|Save=Salvar|Load=Carregar|Start=Começar|New Game=Novo jogo|Continue=Continuar|Exit=Sair|
  Quit=Sair|Back=Voltar|Return=Voltar|Close=Fechar|Cancel=Cancelar|Confirm=Confirmar|Apply=Aplicar|Reset=Restaurar|
  Default=Padrão|Defaults=Padrões|Options=Opções|Settings=Configurações|Config=Configurações|Preferences=Preferências|
  Main Menu=Menu principal|Title Screen=Tela inicial|Menu=Menu|Pause=Pausa|Paused=Pausado|Resume=Continuar|
  Retry=Tentar de novo|Restart=Recomeçar|Skip=Pular|Fast=Rápido|Title=Título|To Title=Tela inicial|Fight=Lutar|
  Game End=Sair do jogo|Formation=Formação|Hero=Herói|Lv=Nv|Lv.=Nv.|Guard=Defender|Optimize=Otimizar|Clear=Limpar|
  Buy=Comprar|Sell=Vender|Weapon=Arma|Armor=Armadura|Key Item=Item-chave|Auto=Automático|History=Histórico|
  Log=Histórico|Help=Ajuda|About=Sobre|Credits=Créditos|Language=Idioma|English=Inglês|Japanese=Japonês|
  Gallery=Galeria|Extras=Extras|Fullscreen=Tela cheia|Full Screen=Tela cheia|Window=Janela|Windowed=Janela|
  Display=Tela|Sound=Som|Music=Música|Voice=Voz|Volume=Volume|Music Volume=Volume da música|
  Sound Volume=Volume dos sons|Voice Volume=Volume das vozes|Master Volume=Volume geral|Mute=Mudo|
  Mute All=Silenciar tudo|Text Speed=Velocidade do texto|Auto-Forward Time=Tempo do automático|Transitions=Transições|
  After Choices=Depois das escolhas|Unseen Text=Texto não lido|On=Ligado|Off=Desligado|Play=Jogar|Next=Próximo|
  Previous=Anterior|Delete=Apagar|Page {}=Página|Empty=Vazio|Empty Slot=Espaço vazio|Item=Item|Items=Itens|
  Inventory=Inventário|Equip=Equipar|Equipment=Equipamento|Skill=Habilidade|Skills=Habilidades|Status=Estado|
  Level=Nível|Attack=Atacar|Defend=Defender|Magic=Magia|Escape=Fugir|Game Over=Fim de jogo|Score=Pontos|
  High Score=Recorde|Quick Save=Salvamento rápido|Quick Load=Carregamento rápido|Q.Save=S. rápido|Q.Load=C. rápido|
  Prefs=Opções|Rollback Side=Lado de voltar|Disable=Desativar|Left=Esquerda|Right=Direita|Boss=Chefe|Weird=Estranho|
  Info=Informações|Autosave=Salvamento automático|Auto Save=Salvamento automático|Load Autosave=Carregar automático|
  Delete Data=Apagar dados|He / Him=Ele / Dele|She / Her=Ela / Dela|They / Them=Elu / Delu|He/Him=Ele/Dele|
  She/Her=Ela/Dela|They/Them=Elu/Delu|Customer=Cliente|Who are you?=Quem é você?|Sí=Sim|Guardar=Salvar|
  Cargar=Carregar|Comenzar=Começar|Nueva partida=Novo jogo|Continuar=Continuar|Salir=Sair|Volver=Voltar|Cerrar=Fechar|
  Cancelar=Cancelar|Opciones=Opções|Ajustes=Configurações|Idioma=Idioma|Español=Espanhol|Objetos=Itens|
  Equipo=Equipamento|Habilidades=Habilidades|Estado=Estado|Nivel=Nível|Atacar=Atacar|Defender=Defender|Huir=Fugir|
  Usar=Usar|はい=Sim|いいえ=Não|セーブ=Salvar|ロード=Carregar|スタート=Começar|はじめから=Novo jogo|つづきから=Continuar|続ける=Continuar|終了=Sair|
  戻る=Voltar|設定=Configurações|オプション=Opções|言語=Idioma|タイトルへ=Tela inicial|セーブしますか？=Deseja salvar?|
  ロードしますか？=Deseja carregar?|日本語=Japonês|閉じる=Fechar|キャンセル=Cancelar|決定=Confirmar|アイテム=Itens|装備=Equipamento|
  スキル=Habilidades|ステータス=Estado
`.trim().split(/\s*\|\s*/)) {
  const [a, b] = l.split('=');
  M[a.toLowerCase()] = b;
}
export function fixo(s) {
  const k = s.trim(), r = M[k.toLowerCase()];
  if (!r) return;
  return s.replace(k, () => k.length > 2 && k === k.toUpperCase() && k !== k.toLowerCase() ? r.toUpperCase() : r);
}

// Quem fala sem nome proprio ("Doctor", "Customer 2") deve ser traduzido; nome de gente fica como esta.
const ADJETIVO = `
  the |a |an |old |young |little |strange |mysterious |unknown |random |another |evil |female |male
`.trim().split(/ *\| */).join(' |').trim() + ' ';
const PESSOA = `
  doctor|woman|man|boss|customer|unknown|strange|stranger|girl|boy|mom|mum|dad|mother|father|sister|brother|teacher|
  guard|police|policeman|officer|narrator|everyone|all|both|voice|nurse|waiter|waitress|clerk|student|driver|child|
  kid|baby|king|queen|prince|princess|knight|witch|demon|ghost|monster|soldier|shopkeeper|villager|crowd|people|
  person|someone|somebody|me|you|hero|merchant|priest|maid|butler|captain|seller|vendor|radio|phone|computer|tv|cat|
  dog|friend|neighbor|manager|owner|bartender|receptionist
`.replace(/\s+/g, '');
const CARGO = new RegExp(`^(${ADJETIVO})*(${PESSOA})s?( ?\\d+| [a-z])?$`, 'i');
export const cargo = n => CARGO.test(n.trim());

/** Aviso escrito em japones e em ingles ao mesmo tempo: fica so o ingles, para nao sair repetido. */
export function umIdioma(s) {
  const l = s.split('\n'), en = l.filter(x => idioma(x) !== 'ja' && (x.match(/[A-Za-z]{2,}/g) ?? []).length > 1);
  return en.length && l.some(x => idioma(x) === 'ja') && en.length >= l.filter(x => idioma(x) === 'ja').length ? en.join('\n').trim() : s;
}
/** O tradutor junta as linhas; se o original vinha quebrado, quebra de novo em partes parecidas. */
export function quebra(t, o) {
  const n = o.trim().split('\n').filter(x => x.trim()).length;
  if (n < 2 || t.includes('\n') || /[{[<]/.test(t)) return t;
  const alvo = t.length / n, r = [''];
  for (const w of t.split(' ')) {
    const u = r.length - 1;
    if (r[u] && r.length < n && r[u].length + w.length / 2 > alvo) r.push(w); else r[u] += (r[u] ? ' ' : '') + w;
  }
  return r.join('\n');
}
/** Jogo em ingles com um ou outro nome em japones nao precisa do modelo de japones (800 MB por processo). */
export const poucoJapones = l => {
  const n = l.filter(x => idioma(x) === 'ja').length;
  return n > 0 && l.length > 40 && n / l.length < 0.03;
};
