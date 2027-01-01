import test from 'node:test';
import assert from 'node:assert/strict';
import { br } from '../web/br.js';

const muda = [
  ['Fui à casa de banho.', 'Fui ao banheiro.'],
  ['Ele está na casa de banho.', 'Ele está no banheiro.'],
  ['A casa de banho está ocupada.', 'O banheiro está ocupado.'],
  ['Havia uma casa de banho pequena e suja no fundo.', 'Havia um banheiro pequeno e sujo no fundo.'],
  ['As casas de banho públicas fecharam.', 'Os banheiros públicos fecharam.'],
  ['Limpa a tua casa de banho!', 'Limpa o seu banheiro!'],
  ['Na casa de banho nada funciona.', 'No banheiro nada funciona.'],
  ['Ela saiu da casa de banho molhada.', 'Ela saiu do banheiro molhada.'],
  ['Aquela casa de banho é muito pequena.', 'Aquele banheiro é muito pequeno.'],
  ['Foi até à casa de banho.', 'Foi até o banheiro.'],
  ['ECRÃ INTEIRO', 'TELA INTEIRA'],
  ['Ele partilhou o ecrã.', 'Ele compartilhou a tela.'],
  ['O ecrã ficou preto.', 'A tela ficou preta.'],
  ['Olha para este ecrã partido.', 'Olha para esta tela partida.'],
  ['Há dois ecrãs novos na sala.', 'Há duas telas novas na sala.'],
  ['O frigorífico está vazio.', 'A geladeira está vazia.'],
  ['Está no frigorífico.', 'Está na geladeira.'],
  ['Apanha a chave.', 'Pega a chave.'],
  ['Apanhei o autocarro.', 'Peguei o ônibus.'],
  ['Temos de apanhar o último comboio.', 'Temos de pegar o último trem.'],
  ['Consegui apanhá-lo.', 'Consegui pegá-lo.'],
  ['Carrega no botão.', 'Aperta o botão.'],
  ['Carregue na tecla vermelha.', 'Aperte a tecla vermelha.'],
  ['Carreguei num botão qualquer.', 'Apertei um botão qualquer.'],
  ['Carrega em Enter.', 'Aperta Enter.'],
  ['Partilha isso comigo.', 'Compartilha isso comigo.'],
  ['Queres partilhar a comida?', 'Quer compartilhar a comida?'],
];
const fica = [
  'O banheiro está ocupado e a tela ficou preta.',
  'Ele apanhou do irmão.',
  'Você vai apanhar!',
  'Ele apanhou uma surra.',
  'Ela carrega o filho no colo.',
  'Ela carrega no peito uma dor antiga.',
  'A partilha da herança demorou.',
  'Ele já compartilhou a tela.',
  'A casa da praia está vazia.',
];
for (const [de, para] of muda) test(de, () => assert.equal(br(de), para));
for (const frase of fica) test('fica igual: ' + frase, () => assert.equal(br(frase), frase));
