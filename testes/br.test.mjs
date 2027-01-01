import test from 'node:test';
import assert from 'node:assert/strict';
import {br} from '../web/br.js';
const casos=[
  ['O velho tem um ar triste e fecha a janela.','O velho tem um ar triste e fecha a janela.'],
  ['Ela deixa-te entrar, mas continua a observar-te.','Ela te deixa entrar, mas continua te observando.'],
  [
    'Não te preocupes com o barco, capitão. Ele está só a fazer o seu caminho.',
    'Não se preocupe com o barco, capitão. Ele está só fazendo o seu caminho.'
  ],
  ['Vira-te.','Vire-se.'],['Acalma-te!','Acalme-se!'],['Diverte-te, marinheiro.','Divirta-se, marinheiro.'],
  ['Você ouviu-me.','Você me ouviu.'],['Tu... perdeste-te?','Você... se perdeu?'],
  ['Ele abre a porta e tu afastas-te.','Ele abre a porta e você se afasta.'],
  ['Então, deves-me duas moedas.','Então, me deve duas moedas.'],
  ['Onde... deixaste isso? Para quem o levaste?','Onde... deixou isso? Para quem o levou?'],
  ['Podia trazer-te um mapa se me tivesses dado o endereço!','Podia te trazer um mapa se me tivesse dado o endereço!'],
  ['Estás mesmo a falar a sério, capitão?','Está mesmo falando sério, capitão?'],
  ['Avisa-me se precisares de uma corda!','Me avisa se precisar de uma corda!'],
  ['Porque é que aquele tipo me venderia um mapa?','Por que aquele cara me venderia um mapa?'],
  ['Porque... estás a cantar?','Por que... está cantando?'],
  ['Eu vim porque quis. Entendeu?','Eu vim porque quis. Entendeu?'],
  ['A rapariga esqueceu o mapa no autocarro.','A garota esqueceu o mapa no ônibus.'],
  ['Eu lembro-me, ajudaste o capitão.','Eu me lembro, ajudou o capitão.'],
  ['Mais duas mulheres, três lugares e dois vales.','Mais duas mulheres, três lugares e dois vales.'],
  ['Este teste existe no nordeste, celeste.','Este teste existe no nordeste, celeste.'],
  ['As ondas e as falas das amas.','As ondas e as falas das amas.'],
  ['Dois deveres e muitos prazeres para vários militares.','Dois deveres e muitos prazeres para vários militares.'],
  ['Um tipo de arma.','Um tipo de arma.'],['Esses tipos são loucos?','Esses caras são loucos?'],
  ['O que é que queres?','O que quer?'],['Comi o pequeno-almoço contigo.','Comi o café da manhã com você.'],
  ['Peça-lhe para sair','Peça-lhe para sair'],['Se tu fores, eu vou.','Se você for, eu vou.'],
  ['Sabias que ele voltaria?','Sabia que ele voltaria?'],['As palavras sábias.','As palavras sábias.'],
  [
    'Ele ficou a olhar para a porta.',
    'Ele ficou olhando para a porta.'
  ],['Ele está a leste.','Ele está a leste.'],['Ela vai a pé.','Ela vai a pé.'],
  ['O teu nome e a tua casa.','O seu nome e a sua casa.'],['Ainda não viste nada.','Ainda não viu nada.'],
];
for(const [a,b] of casos) test(a,()=>assert.equal(br(a),b));
