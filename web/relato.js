// Relatorio de erro para colar num pedido de ajuda. Nada e enviado: o texto so vai para a area de transferencia.
const LIMITE = 20;
const CAMINHO = /(?:file:\/+)?(?:\b[a-z]:[\\/]|\\\\)[^"\n<>|?*]*/gi;
const literal = s => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const inteira = s => new RegExp(`(?<![\\p{L}\\d])${literal(s)}(?![\\p{L}\\d])`, 'giu');

/** Guarda um erro com a hora. O mesmo erro seguido so aumenta a conta. */
export function anota(erros, e, hora = new Date()) {
  const texto = String(e?.message ?? e);
  const ultimo = erros.at(-1);
  if (ultimo?.texto === texto) {
    ultimo.vezes++;
    return;
  }
  erros.push({ texto, hora, vezes: 1 });
  if (erros.length > LIMITE) erros.shift();
}

/** Tira pastas, o nome do usuario do Windows e os nomes dos jogos. Na duvida, tira a mais. */
export function limpa(texto, { usuario = '', jogos = [] } = {}) {
  let s = texto.replace(CAMINHO, c => '[pasta]' + (c.match(/ \(os error \d+\)\s*$/)?.[0] ?? ''));
  for (const nome of jogos) if (nome.length > 1) s = s.replace(inteira(nome), '[jogo]');
  return usuario.length > 1 ? s.replace(inteira(usuario), '[nome]') : s;
}

const sim = v => v ? 'sim' : 'não';

export function relato({ pc, jogo, jogos = [], erros }) {
  const l = [
    `TraduTool ${pc.versao}`,
    `Windows ${pc.windows}, WebView2 ${pc.navegador}`,
    `Memória ${Math.round(pc.memoria)} GB, ${pc.nucleos} núcleos`,
  ];
  if (jogo) {
    l.push(
      `Jogo aberto na tela: ${jogo.motor} ${jogo.versao ?? ''}`.trim(),
      `Traduzido: ${sim(jogo.aplicado)}, ${jogo.feitas} de ${jogo.total} textos, idioma ${jogo.de}`,
      `Pela tela: ${sim(jogo.tela)}, URM: ${sim(jogo.urm)}`
    );
    if (jogo.motivo) l.push(`Motivo de não abrir por dentro: ${jogo.motivo}`);
  }
  l.push('', erros.length ? 'Últimos erros:' : 'Nenhum erro desde que o programa abriu.');
  for (const e of erros) {
    const hora = e.hora.toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' });
    l.push(`- ${hora} ${e.texto}${e.vezes > 1 ? ` (${e.vezes} vezes)` : ''}`);
  }
  return limpa(l.join('\n'), { usuario: pc.usuario, jogos: jogos.map(j => j.nome) });
}
