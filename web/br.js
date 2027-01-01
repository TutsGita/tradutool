// O modelo fala portugues de Portugal; aqui vira portugues do Brasil.
// As formas de "tu" saem de uma lista de verbos conjugados, para nao mexer em substantivo ("triste", "mulheres").
import { portugal } from './portugal.js';

/** Lista escrita em varias linhas, separada por espaco. */
const palavras = t => t.trim().split(/\s+/);
const AR = palavras(`
  abraçar acabar aceitar achar acalmar acordar acreditar adorar afastar aguentar ajudar alcançar amar andar apaixonar
  apanhar aproximar arranjar arrancar assustar atacar atirar avisar baixar beijar brincar buscar cair calar cantar
  cansar carregar casar chamar chegar chorar começar comprar concordar confiar conquistar conseguir contar continuar
  conversar cortar criar cuidar culpar dançar deitar deixar demorar derrotar descansar desejar desistir encontrar
  encarar enganar ensinar entrar enviar errar escapar escutar esperar esforçar estragar estudar evitar explicar falar
  falhar faltar ficar fechar gastar ganhar gostar gritar guardar habituar importar imaginar incomodar interessar
  jogar julgar juntar jurar lavar lembrar levantar levar ligar limpar livrar lutar machucar magoar mandar matar
  mostrar mudar nadar negar notar odiar olhar ousar pagar parar partilhar passar pegar pensar perdoar perguntar pisar
  precisar preocupar preparar procurar provar quebrar queimar recuperar recusar respirar reparar roubar salvar sentar
  sobrar soltar sonhar tentar terminar tirar tocar tomar trabalhar tratar trocar usar virar viajar visitar voltar
`)
  .filter(v => v.endsWith('ar'));
const ER = palavras(`
  acontecer agradecer aparecer aprender atrever bater beber comer compreender conhecer correr crescer defender
  desaparecer descer dever dizer-se entender escolher esconder escrever esquecer lamber ler-se mexer morrer mover
  obedecer oferecer parecer perceber perder pertencer prender prometer receber reconhecer resolver responder sofrer
  temer vencer vender viver
`)
  .filter(v => v.endsWith('er'));
const IR = palavras(`
  abrir assistir conseguir decidir desistir descobrir despedir destruir discutir divertir dormir existir fugir
  impedir insistir mentir ouvir partir pedir permitir perseguir proteger resistir seguir sentir servir sorrir subir
  vestir
`)
  .filter(v => v.endsWith('ir'));
// irregular no presente do subjuntivo (forma de "voce")
const SUB = {
  conseguir: 'consiga',
  seguir: 'siga',
  perseguir: 'persiga',
  despedir: 'despeça',
  divertir: 'divirta',
  dormir: 'durma',
  fugir: 'fuja',
  impedir: 'impeça',
  mentir: 'minta',
  ouvir: 'ouça',
  pedir: 'peça',
  sentir: 'sinta',
  servir: 'sirva',
  vestir: 'vista',
  descobrir: 'descubra',
  perder: 'perca',
  odiar: 'odeie',
  sorrir: 'sorria'
};
const PRE = { conseguir: 'consegue', fugir: 'foge', subir: 'sobe', odiar: 'odeia', destruir: 'destrói', sorrir: 'sorri' };
// substantivos ou outras palavras iguais a uma forma de "tu"
const NAO = new Set(
  palavras(`
  deveres olhares andares falares jantares prazeres lugares pares mares cantares pesares amas falas compras provas
  marcas buscas trocas lutas cartas contas entradas tentes ligas partes sobras passas penas tomes vestes bases ases
  nadas usas notas juras gastes viagens corte cortes chamas pegas ensaios jogues paras cantes andas cuidas julgas
  toques tocas ajudas esperas guardas faltas falhas olhas trabalhas crias perguntas danças chaves mandes sirvas
  vistas esforces pagas casas mudas matas metas paradas limpas soltas descansas salvas trates levas preparas livras
  quebras queimas sentes
`)
);
const FORMA = new Map([['és', 'é'], ['estás', 'está']]), IMP = new Map(), INF = new Set();
const poe = (a, b) => { if (a !== b && !NAO.has(a) && !FORMA.has(a)) FORMA.set(a, b); };
const suave = r => r.replace(/c$/, 'qu').replace(/g$/, 'gu').replace(/ç$/, 'c');
for (const [L, v1, imp, pf, sj] of [
  [AR, 'a', 'ava', ['aste', 'ou'], 'e'],
  [ER, 'e', 'ia', ['este', 'eu'], 'a'],
  [IR, 'e', 'ia', ['iste', 'iu'], 'a']
]) for (const v of L) {
  const r = v.slice(0, -2), t = v.slice(-2, -1);
  INF.add(v);
  const pr = PRE[v] ?? r + v1, sb = SUB[v] ?? (sj === 'e' ? suave(r) + 'e' : r.replace(/c$/, 'ç').replace(/g$/, 'j') + 'a');
  poe(pr + 's', pr);
  poe(r + imp + 's', r + imp);
  poe(r + pf[0], r + pf[1]);
  poe(sb + 's', sb);
  poe(v + 'es', v);
  poe(r + t + 'sses', r + t + 'sse');
  poe(v + 'ás', v + 'á');
  poe(v + 'ias', v + 'ia');
  IMP.set(pr, sb);
}
// "tu" nas palavras acima so vale quando o contexto confirma (pronome por perto)
const DUVIDA = new Map();
for (const [L, v1] of [[AR, 'a'], [ER, 'e'], [IR, 'e']]) for (const v of L) {
  const p = PRE[v] ?? v.slice(0, -2) + v1;
  if (NAO.has(p + 's')) DUVIDA.set(p + 's', p);
}
for (const p of `
  tens tem|vais vai|vens vem|podes pode|queres quer|sabes sabe|fazes faz|dizes diz|vês vê|dás dá|pões põe|trazes traz|
  lês lê|eras era|tinhas tinha|estavas estava|podias podia|querias queria|sabias sabia|devias devia|fazias fazia|
  dizias dizia|vias via|foste foi|fizeste fez|disseste disse|viste viu|tiveste teve|estiveste esteve|vieste veio|
  puseste pôs|quiseste quis|soubeste soube|trouxeste trouxe|pudeste pôde|sejas seja|estejas esteja|tenhas tenha|
  vás vá|faças faça|digas diga|queiras queira|possas possa|saibas saiba|venhas venha|vejas veja|fores for|
  estiveres estiver|tiveres tiver|quiseres quiser|puderes puder|fizeres fizer|vieres vier|disseres disser|
  souberes souber|teres ter|irás irá|terás terá|serás será|poderás poderá|estarás estará|farás fará|dirás dirá|
  verás verá|terias teria|serias seria|poderias poderia|farias faria|gostarias gostaria|tivesses tivesse|fosses fosse|
  pudesses pudesse|quisesses quisesse|soubesses soubesse|estivesses estivesse|fizesses fizesse|visses visse|
  mereces merece|dirias diria|irias iria
`.trim().split(/\s*\|\s*/)) {
  const [a, b] = p.split(' ');
  FORMA.set(a, b);
}
for (const p of 'faz faça|diz diga|vem venha|tem tenha|põe ponha|vê veja|vai vá|está esteja'.split('|')) IMP.set(...p.split(' '));
const PAL = {
  rapariga: 'garota',
  raparigas: 'garotas',
  telemóvel: 'celular',
  telemóveis: 'celulares',
  autocarro: 'ônibus',
  autocarros: 'ônibus',
  connosco: 'conosco',
  facto: 'fato',
  factos: 'fatos',
  equipa: 'equipe',
  equipas: 'equipes',
  miúdo: 'garoto',
  miúda: 'garota',
  miúdos: 'garotos',
  miúdas: 'garotas',
  gajo: 'cara',
  gajos: 'caras',
  gaja: 'mulher',
  contigo: 'com você',
  ti: 'você',
  tu: 'você',
  teu: 'seu',
  teus: 'seus',
  tua: 'sua',
  tuas: 'suas',
  convosco: 'com vocês',
  registo: 'registro',
  registos: 'registros',
  controlo: 'controle',
  controlos: 'controles',
  comboio: 'trem',
  'pequeno-almoço': 'café da manhã',
  utilizador: 'usuário',
  utilizadores: 'usuários',
  ficheiro: 'arquivo',
  ficheiros: 'arquivos',
  definições: 'configurações',
  guardado: 'salvo',
  húmido: 'úmido',
  objectivo: 'objetivo',
  acção: 'ação',
  contacto: 'contato',
  óptimo: 'ótimo',
  polícias: 'policiais',
  chávena: 'xícara',
  sanita: 'privada',
  carrinha: 'van',
  fato: 'terno'
};
const L = 'A-Za-zÀ-ÖØ-öø-ÿ', I = `(?<![${L}-])`, F = `(?![${L}])`, FH = `(?![${L}-])`;
const caixa = (de, para) => de[0] !== de[0].toLowerCase() ? para[0].toUpperCase() + para.slice(1) : para;
const min = s => s.toLowerCase(), tu = v => FORMA.get(min(v)) ?? DUVIDA.get(min(v));
const re = (p, f = 'g') => new RegExp(p, f);
const R_GER = re(
  `${I}((?:est|and|fic|continu)[${L}]*)((?: (?:me|te|se|só|mesmo|já|ainda|apenas|sempre|todos|todas))*) a `
    + `(?:(me|te|se) )?([${L}]+[aeiô])r(?:-(me|te|se|lhe|nos))?${FH}`,
  'gi'
);
const R_ENC = re(`(^|[^${L}-])([${L}]{2,})-(me|te|nos)${FH}`, 'gi');
const R_TE = re(`${I}(te) ([${L}]+)${FH}`, 'gi');
const R_TU = re(`${I}(tu(?: (?:não|já|só|ainda|também|nunca|sempre))?) ([${L}]+)${FH}`, 'gi');
const R_PAL = re(`${I}(${Object.keys(PAL).join('|')})${FH}`, 'gi'), R_FORMA = re(`${I}([${L}]{2,})${FH}`, 'g');

export function br(s) {
  if (!s) return s;
  s = s.replace(
    R_GER,
    (m, v, x, p1, i, p2) => /^(leste|sul|mar|bordo)$/i.test(i + 'r')
      ? m
      : `${v}${x} ${p1 ?? p2 ? (p1 ?? p2) + ' ' : ''}${i.replace('ô', 'o')}ndo`
  );
  s = s.replace(R_ENC, (m, a, v, p, pos) => {
    const inicio = /^$|(?<!\.\.)[.!?"“(\n]\s*$/.test(s.slice(0, pos + a.length).replace(/\{[^}]*\}/g, '')), k = min(v), f = tu(v);
    if (p.toLowerCase() === 'te') {
      if (f) return a + caixa(v, inicio ? f + '-se' : 'se ' + f);           // tu afastas-te
      if (inicio && IMP.has(k)) return a + caixa(v, IMP.get(k) + '-se');     // Vira-te
    }
    const b = f ?? k;
    return a + caixa(v, `${min(p)} ${b}`);
  });
  s = s.replace(R_TE, (m, t, v) => {
    const f = tu(v);
    return f ? caixa(t, 'se') + ' ' + f : m;
  });
  s = s.replace(R_TU, (m, t, v) => {
    const f = tu(v);
    return f ? `${t} ${f}` : m;
  });
  s = s.replace(R_FORMA, m => {
    const f = FORMA.get(min(m));
    return f ? caixa(m, f) : m;
  });
  s = s.replace(R_PAL, m => caixa(m, PAL[min(m)]));
  s = s
    .replace(/\b([Pp])orque é que\b/g, '$1or que')
    .replace(/\b([Oo]) que é que(?=\s)/g, '$1 que')
    .replace(/\b([Qq]uem|[Oo]nde|[Cc]omo|[Qq]uando) é que(?=\s)/g, '$1');
  s = s.replace(/(^|[.!?…(}"“]\s*)([Pp])orque(?=(?:[^.!?]|\.\.\.)*\?)/g, '$1$2or que');
  s = s
    .replace(/\b(aquele|esse|este|um|algum) tipo(?! de)\b/gi, '$1 cara')
    .replace(/\b(aqueles|esses|estes|uns) tipos(?! de)\b/gi, '$1 caras');
  return portugal(s.replace(/\boutra vez\b/g, 'de novo').replace(/\ba sério\b/g, 'sério'));
}
