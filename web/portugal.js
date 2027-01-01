// Palavras de Portugal que, ao virar do Brasil, mexem no resto da frase:
// "fui à casa de banho" vira "fui ao banheiro", e nao "fui à banheiro".
const LETRA = 'A-Za-zÀ-ÖØ-öø-ÿ';
const INICIO = `(?<![${LETRA}-])`;
const FIM = `(?![${LETRA}-])`;

/** Junta pares "masculino feminino" separados por barra. */
const pares = t => t.split('|').map(p => p.trim().split(' '));
const DETERMINANTES = pares(`o a|os as|um uma|uns umas|do da|dos das|no na|nos nas|ao à|aos às|pelo pela|pelos pelas
  |num numa|nuns numas|dum duma|este esta|estes estas|esse essa|esses essas|aquele aquela|aqueles aquelas
  |deste desta|destes destas|desse dessa|desses dessas|daquele daquela|daqueles daquelas|neste nesta|nestes nestas
  |nesse nessa|nesses nessas|naquele naquela|naqueles naquelas|àquele àquela|meu minha|meus minhas|teu tua|teus tuas
  |seu sua|seus suas|nosso nossa|nossos nossas|outro outra|outros outras|todo toda|todos todas|mesmo mesma
  |próprio própria|único única|algum alguma|alguns algumas|nenhum nenhuma|primeiro primeira|segundo segunda
  |último última|dois duas|muitos muitas|poucos poucas|vários várias`);
/** So qualidades de lugar ou objeto: "saiu da casa de banho molhada" fala da pessoa, e fica como esta. */
const QUALIDADES = pares(`pequeno pequena|sujo suja|limpo limpa|público pública|privado privada|novo nova|velho velha
  |antigo antiga|vazio vazia|cheio cheia|ocupado ocupada|escuro escura|fechado fechada|trancado trancada|aberto aberta
  |partido partida|quebrado quebrada|avariado avariada|rachado rachada|inundado inundada|ligado ligada
  |desligado desligada|preto preta|branco branca|vermelho vermelha|inteiro inteira|feminino feminina
  |masculino masculina|bonito bonita|estreito estreita`);
const comPlural = l => l.flatMap(([m, f]) => [[m, f], [m + 's', f + 's']]);
const mapa = (l, para) => new Map(l.map(([m, f]) => para === 'm' ? [f, m] : [m, f]));
const ANTES = { m: mapa(DETERMINANTES, 'm'), f: mapa(DETERMINANTES, 'f') };
const DEPOIS = { m: mapa(comPlural(QUALIDADES), 'm'), f: mapa(comPlural(QUALIDADES), 'f') };

function caixa(de, para) {
  if (de.length > 1 && de === de.toUpperCase()) return para.toUpperCase();
  return de[0] === de[0].toLowerCase() ? para : para[0].toUpperCase() + para.slice(1);
}
const uma = m => `(?:${[...m.keys()].sort((a, b) => b.length - a.length).join('|')})`;

/** Troca o nome e faz artigo, pronome e qualidade acompanharem o genero novo. */
function trocaNome(de, para, genero) {
  const antes = ANTES[genero], depois = DEPOIS[genero], qualidade = uma(depois);
  const liga = `(?: (?:é|era|eram|são|foi|(?:est|fic|parec|continu)[${LETRA}]*)(?: (?:sempre|ainda|já|bem|muito|quase))?)?`;
  const r = new RegExp(
    `${INICIO}((?:${uma(antes)} ){0,3}(?:${qualidade} )?)(${de})${FIM}((?:${liga} ${qualidade}(?: e ${qualidade})?${FIM})?)`,
    'gi',
  );
  const acerta = (t, m) => t.replace(new RegExp(`[${LETRA}]+`, 'g'), p => {
    const novo = m.get(p.toLowerCase());
    return novo ? caixa(p, novo) : p;
  });
  const comeco = new Map([...depois, ...antes]);
  return s => s.replace(r, (_, a, nome, d) => acerta(a, comeco) + caixa(nome, para) + acerta(d, depois));
}
const geladeira = trocaNome('frigorífico', 'geladeira', 'f');
const NOMES = [
  trocaNome('casa de banho', 'banheiro', 'm'),
  trocaNome('casas de banho', 'banheiros', 'm'),
  trocaNome('ecrã', 'tela', 'f'),
  trocaNome('ecrãs', 'telas', 'f'),
  s => ABATEDOURO.test(s) ? s : geladeira(s),
  trocaNome('autoclismo', 'descarga', 'f'),
];

/** "Apanhar" so vira "pegar" com alguma coisa depois: "apanhou do irmão" e "apanhou uma surra" ja sao do Brasil. */
const COISA = '(?:[oa]s?|uma?|uns|umas|est[ea]s?|ess[ea]s?|aquel[ea]s?|isso|isto|aquilo|tudo|algo|todos|todas|alguns|algumas'
  + '|meus?|minhas?|seus?|suas?|nossos?|nossas?|outros?|outras?|dois|duas|três)';
const PANCADA = `(?:[${LETRA}]+ )?(?:surra|sova|tareia|coça|couro|tapas?|socos?|chutes?|murros?|vez|vezes|vida|dias?|noites?|anos?)`;
const APANHAR = new RegExp(
  `${INICIO}(a)panh(ar|a|e|o|am|em|amos|ei|ou|aram|ava|avam|ando)(?= ${COISA} (?!${PANCADA}${FIM}))${FIM}`,
  'gi',
);
const APANHAR_ELE = new RegExp(`${INICIO}(a)panh(á)(?=-[ln][oa]s?${FIM})`, 'gi');
const pegar = (_, a, fim) => (a === 'A' ? 'P' : 'p') + 'eg' + (/^e/i.test(fim) ? 'u' : '') + fim;

const BOTAO = '(?:botão|botões|tecla|teclas|interruptor|gatilho|pedal|campainha|alavanca|enter|play|start|esc|barra(?= de espaço))';
const SEM_EM = {
  no: 'o', na: 'a', nos: 'os', nas: 'as', num: 'um', numa: 'uma', neste: 'este', nesta: 'esta', nesse: 'esse', nessa: 'essa',
};
const CARREGAR = new RegExp(
  `${INICIO}(c)arreg(?:u(?=e))?(ar|a|e|o|am|em|amos|uei|ei|ou|aram|ando) `
    + `(em|${Object.keys(SEM_EM).join('|')}) (?=(?:[${LETRA}]+ )?${BOTAO}${FIM})`,
  'gi',
);
const apertar = (_, c, fim, em) => {
  const artigo = SEM_EM[em.toLowerCase()];
  return (c === 'C' ? 'A' : 'a') + 'pert' + fim + (artigo ? ` ${artigo} ` : ' ');
};
/** "A partilha" da herança e um nome. "Partilha" so e verbo com alguem antes. */
const PARTILHAR = new RegExp(
  `${INICIO}partilh(?=(?:ar|arem|armos|ou|ei|ando|ad[oa]s?|o|am|amos|ava|avam|aram|em?)${FIM})`
    + `|(?<=${INICIO}(?:ele|ela|você|quem|que|tu|não|gente|nunca|sempre) )partilh(?=as?${FIM})`
    + `|${INICIO}partilh(?=a (?:isso|isto|tudo|comigo|conosco)${FIM})`,
  'gi',
);
/** Lugar onde se trabalha com carne: esse nome e do Brasil tambem. */
const ABATEDOURO = new RegExp(`trabalh[${LETRA}]* n(?:o|um) frigorífico`, 'i');

export function portugal(s) {
  for (const troca of NOMES) s = troca(s);
  return s
    .replace(/(?<=\baté )ao(s?) (?=banheiro)/g, 'o$1 ')
    .replace(APANHAR, pegar)
    .replace(APANHAR_ELE, pegar)
    .replace(CARREGAR, apertar)
    .replace(PARTILHAR, x => (x[0] === 'P' ? 'C' : 'c') + 'ompartilh');
}
