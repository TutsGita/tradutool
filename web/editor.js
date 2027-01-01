// Pagina "Editar jogo": mostra e muda valores do jogo aberto. Quem mexe no jogo e recursos/rpgmaker-editor.js.
import { traduz, descansa } from './motor.js';

const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
const ATRIBUTOS = ['Vida máxima', 'Mana máxima', 'Ataque', 'Defesa', 'Ataque mágico', 'Defesa mágica', 'Agilidade', 'Sorte'];
const TIPO = { item: 'item', arma: 'arma', armadura: 'armadura', variavel: 'variável', chave: 'chave' };
const LIMITE = 300;

/** "lampara_Azul" vira "lampara Azul" e "mainPlot" vira "main plot", para o tradutor entender. */
export const legivel = s => s
  .replace(/<[^>]*>/g, ' ')
  .replace(/_+/g, ' ')
  .replace(/([a-zà-ÿ])([A-Z])/g, (_, a, b) => `${a} ${b.toLowerCase()}`)
  .replace(/\s+/g, ' ')
  .trim();
/** Numero como a pessoa digita: "1.500" e 1500. Devolve null se nao for numero. */
export const numero = s => {
  const t = s.replace(/[\s.]/g, '');
  return /^-?\d+$/.test(t) ? Number(t) : null;
};
/** Nomes que programador usa e o tradutor erra sem contexto ("contador" virava "Balcão"). */
const PRONTOS = { contador: 'Contador', counter: 'Contador', count: 'Contagem', flag: 'Marcador', plot: 'História', karma: 'Carma' };
const maiuscula = s => s && s[0].toUpperCase() + s.slice(1);

/** `op` traz da tela principal: chama, el, jogo, avisa, tenta e abre. */
export function editor({ chama, el, jogo, avisa, falhou = avisa, tenta, abre }) {
  let aba = 'grupo', vez = 0, dono = null, campos = new Map(), dados = null, abrindo = 0;
  const nomes = {}; // por jogo: nome original -> traduzido

  // ---- campos ----

  function manda(c, valor, semCopia = false) {
    const id = dono;
    c.ocupado = true;
    return tenta(async () => {
      try {
        const novo = await chama('editor_muda', { id, pedido: { ...c.alvo, valor }, semCopia });
        c.valor = novo;
        c.mostra();
        c.cx.classList.remove('foi');
        void c.cx.offsetWidth; // recomeca o brilho
        c.cx.classList.add('foi');
        if (typeof valor === 'number' && novo !== valor) avisa(`O jogo só aceitou ${novo}: é o mais perto que ele permite.`, null, true);
      } catch (e) {
        c.mostra();
        if (e !== 'FORA') throw e;
        avisa('Este jogo guarda os saves fora da pasta dele, então não consigo copiar antes.'
          + ' Salve no jogo em outro espaço antes de continuar.',
          ['Mudar mesmo assim', () => manda(c, valor, true)]);
      } finally {
        c.ocupado = false;
      }
    });
  }
  /** Caixa de numero (ou texto) que muda no jogo ao sair dela ou apertar Enter. */
  function caixa(alvo, rotulo) {
    const cx = el('input', { type: 'text', autocomplete: 'off', spellcheck: false });
    cx.setAttribute('aria-label', rotulo);
    const c = { alvo, cx, valor: undefined };
    c.mostra = () => {
      cx.value = c.valor ?? '';
      cx.inputMode = typeof c.valor === 'string' ? 'text' : 'numeric';
    };
    cx.onfocus = () => cx.select();
    cx.onkeydown = e => {
      if (e.key === 'Enter') cx.blur();
      if (e.key === 'Escape') {
        c.mostra();
        cx.blur();
      }
    };
    cx.onchange = () => {
      const texto = typeof c.valor === 'string', v = texto ? cx.value : numero(cx.value);
      if (v === null) {
        c.mostra();
        return avisa('Digite só números.');
      }
      if (v !== c.valor) manda(c, v);
    };
    return c;
  }
  function chave(alvo, rotulo) {
    const cx = el('button', { type: 'button', className: 'liga' }, el('i', { className: 'sw' }));
    cx.setAttribute('role', 'switch');
    cx.setAttribute('aria-label', rotulo);
    const c = { alvo, cx, valor: false };
    c.mostra = () => cx.setAttribute('aria-checked', !!c.valor);
    cx.onclick = () => { if (!c.ocupado) manda(c, !c.valor); };
    return c;
  }
  /** Mostra o valor do jogo, sem apagar o que esta sendo digitado. */
  function atualiza(c, valor) {
    if (c.ocupado || document.activeElement === c.cx && c.cx.tagName === 'INPUT' || c.valor === valor) return;
    c.valor = valor;
    c.mostra();
  }
  function campo(id, cria) {
    if (!campos.has(id)) campos.set(id, cria());
    return campos.get(id);
  }

  // ---- abas ----

  function rotulado(id, alvo, nome, de) {
    return campo(id, () => {
      const c = caixa(alvo, de ? `${nome} de ${de}` : nome);
      c.li = el('label', { className: 'dado' }, el('span', {}, nome), c.cx);
      return c;
    });
  }
  function pintaGrupo(d) {
    const ouro = rotulado('ouro', { tipo: 'ouro' }, 'Dinheiro');
    atualiza(ouro, d.ouro);
    const blocos = d.grupo.map(p => {
      const dele = p.pt ?? p.nome, nome = /[\p{L}\d]/u.test(dele) ? dele : `Personagem ${p.id}`, faz = (k, alvo, rotulo, valor) => {
        const c = rotulado(`${p.id}-${k}`, { id: p.id, ...alvo }, rotulo, nome);
        atualiza(c, valor);
        return c.li;
      };
      const b = campo('p' + p.id, () => {
        const li = el('div', { className: 'quadro' }, el('h3', {}), el('div', { className: 'dados' }));
        return { li };
      });
      b.li.firstChild.textContent = nome;
      arruma(b.li.lastChild, [
        faz('nivel', { tipo: 'nivel' }, 'Nível', p.nivel),
        faz('vida', { tipo: 'vida' }, 'Vida agora', p.vida),
        faz('mana', { tipo: 'mana' }, 'Mana agora', p.mana),
        ...p.atributos.map((v, i) => faz('a' + i, { tipo: 'atributo', qual: i }, ATRIBUTOS[i], v)),
      ]);
      return b.li;
    });
    const topo = campo('topo', () => ({ li: el('div', { className: 'quadro' }, el('div', { className: 'dados' }, ouro.li)) }));
    arruma($('#ed-lista'), [topo.li, ...blocos]);
    diz('#ed-dica', '');
  }
  const traduzido = x => x.pt ?? nomes[dono]?.get(x.nome);
  function pintaLista(l) {
    const q = $('#ed-busca').value.trim().toLowerCase();
    const acha = x => !q || `${x.nome} ${traduzido(x) ?? ''} ${TIPO[x.tipo]} ${x.id}`.toLowerCase().includes(q);
    const vistos = l.filter(acha);
    arruma($('#ed-lista'), vistos.slice(0, LIMITE).map(x => {
      const c = campo(x.tipo + x.id, () => {
        const nome = x.nome || `${maiuscula(TIPO[x.tipo])} ${x.id}`;
        const n = (x.tipo === 'chave' ? chave : caixa)({ tipo: x.tipo, id: x.id }, nome);
        n.li = el('div', { className: 'par item' }, el('div', {}, el('b', {}), el('small', {})), n.cx);
        n.mostra();
        return n;
      });
      const titulo = traduzido(x) || x.nome || `${maiuscula(TIPO[x.tipo])} ${x.id}`, [b, s] = c.li.firstChild.children;
      const embaixo = [x.nome && x.nome !== titulo ? x.nome : '', x.nome || x.pt ? `${TIPO[x.tipo]} ${x.id}` : 'sem nome no jogo'];
      const apoio = embaixo.filter(Boolean).join(', ');
      if (b.textContent !== titulo) b.textContent = titulo;
      if (s.textContent !== apoio) s.textContent = apoio;
      c.cx.disabled = !!x.trava;
      if (x.trava) c.cx.placeholder = 'lista';
      atualiza(c, x.valor);
      return c.li;
    }));
    const quantos = vistos.length > LIMITE ? `Mostrando ${LIMITE} de ${vistos.length}. Procure para achar outro.` : '';
    const vazio = l.length ? 'Nada com esse nome.' : 'Este jogo não tem nada aqui.';
    diz('#ed-dica', [
      aba === 'valores' ? 'Cuidado: mudar a variável ou a chave errada pode travar a história.' : '',
      vistos.length ? quantos : vazio,
    ].filter(Boolean).join(' '));
  }
  /** Poe e tira so o que mudou. A linha onde a pessoa esta digitando nao sai do lugar. */
  function arruma(cx, l) {
    const fica = new Set(l);
    for (const e of [...cx.children]) if (!fica.has(e) && !(e.contains(document.activeElement) && e.querySelector('input'))) e.remove();
    let i = 0;
    for (const e of l) {
      if (cx.children[i] && !fica.has(cx.children[i])) i++;
      if (cx.children[i] !== e) cx.insertBefore(e, cx.children[i] ?? null);
      i++;
    }
  }

  // ---- nomes ----

  let traduzindo = false;
  async function traduzNomes(l, j) {
    const m = nomes[j.id] ??= new Map();
    const faltam = [...new Set(l.filter(x => x.nome && !x.pt && !m.has(x.nome)).map(x => x.nome))];
    if (!faltam.length || traduzindo) return;
    traduzindo = true;
    try {
      const claro = new Map();
      for (const n of faltam) {
        const c = legivel(n), certo = PRONTOS[c.toLowerCase()];
        if (certo) m.set(n, certo); else claro.set(n, c);
      }
      const r = await traduz([...new Set(claro.values())].filter(Boolean), { de: j.de });
      for (const [n, c] of claro) m.set(n, r.has(c) && r.get(c) !== c ? maiuscula(r.get(c)) : n); // lingua desconhecida fica como e
      descansa(); // o jogo esta aberto: devolve a memoria logo
    } catch {
      for (const n of faltam) m.set(n, n); // sem traducao, fica o nome do jogo
    } finally {
      traduzindo = false;
    }
    if (dados && dono === j.id) pinta();
  }

  // ---- estado e relogio ----

  /** Escreve so quando muda: o leitor de tela repetiria a frase a cada segundo. */
  const diz = (s, t) => { if ($(s).textContent !== t) $(s).textContent = t; };
  function pinta() {
    const v = dados, d = v?.jogo, vale = v?.aberto && d?.fase === 'jogo' && !d.erro && (aba !== 'grupo' ? d[aba] : d.grupo);
    const titulo = v?.aberto && d?.fase === 'titulo', espera = !v?.aberto && Date.now() < abrindo;
    $('#ed-ponto').classList.toggle('on', !!v?.aberto);
    diz('#ed-estado', !v ? 'Procurando o jogo.'
        : d?.erro ? `Jogo aberto, mas ele não deixou ler esta parte (${d.erro}). Tente outra aba.`
        : titulo ? 'O jogo está na tela de título. Comece ou carregue um jogo para ver os valores.'
        : v.aberto ? 'Jogo aberto. As mudanças valem na hora; para não perder, salve dentro do jogo.'
        : espera ? 'Abrindo o jogo.'
        : v.rodando ? 'O jogo está aberto, mas não responde. Espere um pouco; se continuar assim, feche e abra por aqui.'
        : 'O jogo está fechado. Abra por aqui.');
    $('#ed-abre').hidden = !v || v.rodando || espera;
    $('#ed-cx').hidden = !vale;
    $('#ed-procura').hidden = aba === 'grupo';
    $$('[data-ed]').forEach(b => b.setAttribute('aria-pressed', b.dataset.ed === aba));
    pintaCopia(v?.copia, v?.rodando);
    if (!vale) return;
    if (aba === 'grupo') pintaGrupo(d);
    else pintaLista(d[aba]);
  }
  function pintaCopia(c, aberto) {
    const quando = c && new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeStyle: 'short' }).format(c.quando);
    $('#ed-copia').textContent = !c ? 'Antes da primeira mudança, o TraduTool copia os seus saves.'
      : c.fora ? 'Este jogo guarda os saves em outro lugar, então não há cópia deles.'
      : `Cópia dos seus saves: ${quando}.`;
    $('#ed-volta').hidden = !c?.arquivos;
    $('#ed-volta').disabled = !!aberto;
    $('#ed-volta').title = aberto ? 'Feche o jogo primeiro' : '';
  }
  async function gira(minha) {
    while (minha === vez) {
      const j = jogo(), pedida = aba;
      try {
        const v = await chama('editor_ve', { id: j.id, aba: pedida });
        if (minha !== vez) return;
        if (pedida === aba) {
          dados = v;
          if (v.aberto) abrindo = 0;
          pinta();
          if (v.jogo?.itens || v.jogo?.valores) traduzNomes(v.jogo.itens ?? v.jogo.valores, j);
        } else continue;
      } catch (e) { falhou(e); }
      await new Promise(r => setTimeout(r, 1000));
    }
  }
  function troca(n) {
    aba = n;
    dados = dados && { ...dados, jogo: dados.jogo && { fase: dados.jogo.fase } };
    $('#ed-busca').value = '';
    $('#ed-lista').replaceChildren();
    $('#ed-lista').scrollTop = 0;
    pinta();
    gira(++vez);
  }
  $$('[data-ed]').forEach(b => { b.onclick = () => troca(b.dataset.ed); });
  $('#ed-busca').oninput = () => pinta();
  $('#ed-abre').onclick = () => tenta(async () => {
    abrindo = Date.now() + 20000;
    pinta();
    try { await abre(dono); } catch (e) {
      abrindo = 0;
      throw e;
    }
  });
  $('#ed-volta').onclick = () => avisa(
    'Voltar aos saves dessa cópia? Os saves de agora saem do jogo e ficam guardados na pasta "dados".',
    ['Voltar', () => tenta(async () => {
      await chama('editor_volta', { id: dono });
      avisa('Pronto. O jogo voltou aos saves da cópia.', null, true);
  })]);

  return {
    entra() {
      dono = jogo().id;
      campos = new Map();
      dados = null;
      troca('grupo');
    },
    sai() { vez++; },
    esquece(id) { delete nomes[id]; },
  };
}
