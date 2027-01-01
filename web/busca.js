// "Editar jogo" na Unity, no Godot e no RPG Maker antigo: a pessoa procura o numero que ve no jogo ate restarem poucos lugares, e troca.
const $ = s => document.querySelector(s);
const POUCOS = 20; // igual ao de busca.rs

/** O que dizer depois de cada procura. */
export function recado(quantos, valor) {
  const n = quantos?.toLocaleString('pt-BR');
  if (quantos == null) return 'Digite um número que você está vendo no jogo, como o dinheiro ou a vida.';
  if (!quantos)
    return `Não achei ${valor}. Confira o número no jogo e comece de novo.`
      + ' Alguns jogos guardam o valor de um jeito que não dá para achar.';
  if (quantos > POUCOS)
    return `Achei ${valor} em ${n} lugares. Agora mude esse valor no jogo, gastando ou ganhando, e procure pelo número novo.`;
  return quantos === 1
    ? 'Restou só um lugar. Escolha o valor novo.'
    : `Restaram ${n} lugares. Escolha o valor novo ou continue procurando para ter mais certeza.`;
}

/** `op` traz da tela principal: chama, jogo, avisa, tenta e abre. */
export function busca({ chama, jogo, avisa, tenta, abre }) {
  let dono = null, vez = 0, aberto, quantos = null, ultimo = '', ocupado = false, abrindo = 0, feitas = 0;

  const diz = (s, t) => { if ($(s).textContent !== t) $(s).textContent = t; };
  function pinta() {
    const espera = !aberto && Date.now() < abrindo, achou = quantos > 0;
    $('#bu-ponto').classList.toggle('on', !!aberto);
    diz('#bu-estado', aberto === undefined ? 'Procurando o jogo.'
        : aberto ? 'Jogo aberto. Salve no jogo antes de mudar: o lugar errado pode fechar o jogo.'
        : espera ? 'Abrindo o jogo.' : 'O jogo está fechado. Abra e chegue até onde o valor aparece.');
    $('#bu-abre').hidden = aberto !== false || espera;
    $('#bu-cx').hidden = !aberto;
    diz('#bu-recado', ocupado ? 'Procurando.' : recado(quantos, ultimo));
    $('#bu-vai').textContent = achou ? 'Procurar de novo' : 'Procurar';
    $('#bu-vai').disabled = $('#bu-muda').disabled = $('#bu-zera').disabled = ocupado;
    $('#bu-novo').hidden = !(achou && quantos <= POUCOS);
    $('#bu-zera').hidden = !achou;
  }
  /** Chama o programa e usa a resposta so se a tela ainda e a do mesmo jogo. */
  async function faz(comando, valor, usa) {
    if (ocupado) return;
    const minha = vez;
    ocupado = true;
    feitas++;
    pinta();
    await tenta(async () => {
      try {
        const n = await chama(comando, { id: dono, valor });
        if (minha !== vez) return;
        quantos = n;
        ultimo = valor;
        usa();
      } catch (e) {
        if (minha === vez) throw e;
      }
    });
    if (minha !== vez) return;
    ocupado = false;
    pinta();
  }
  $('#bu-form').onsubmit = e => {
    e.preventDefault();
    const valor = $('#bu-valor').value.trim();
    if (!valor) return $('#bu-valor').focus();
    faz('busca_procura', valor, () => $('#bu-valor').select());
  };
  $('#bu-novo').onsubmit = e => {
    e.preventDefault();
    const valor = $('#bu-quero').value.trim();
    if (!valor) return $('#bu-quero').focus();
    faz('busca_muda', valor, () => {
      $('#bu-valor').value = valor;
      avisa('Mudou. Se o número no jogo não mexer, gaste ou ganhe um pouco. Para não perder, salve dentro do jogo.', null, true);
    });
  };
  async function zera() {
    quantos = null;
    $('#bu-valor').value = $('#bu-quero').value = '';
    await chama('busca_zera').catch(() => {});
    pinta();
  }
  $('#bu-zera').onclick = () => {
    zera();
    $('#bu-valor').focus();
  };
  $('#bu-abre').onclick = () => tenta(async () => {
    const minha = vez;
    abrindo = Date.now() + 20000;
    pinta();
    try { await abre(dono); } catch (e) {
      if (minha === vez) abrindo = 0;
      throw e;
    }
  });
  async function gira(minha) {
    while (minha === vez) {
      const antes = feitas;
      const v = await chama('busca_estado', { id: dono }).catch(() => null);
      if (minha !== vez) return;
      if (v && !ocupado && antes === feitas) { // pergunta feita antes de uma procura chega velha
        aberto = v.aberto;
        quantos = v.quantos; // null se o jogo fechou: a busca antiga nao vale para o jogo reaberto
        if (aberto) abrindo = 0;
        pinta();
      }
      await new Promise(r => setTimeout(r, 1500));
    }
  }
  return {
    entra() {
      dono = jogo().id;
      aberto = undefined;
      ocupado = false;
      abrindo = 0;
      vez++;
      zera();
      gira(vez);
    },
    /** Sair da pagina solta o jogo e a memoria da busca. */
    sai() {
      if (dono) chama('busca_zera').catch(() => {});
      dono = null;
      vez++;
    },
  };
}
