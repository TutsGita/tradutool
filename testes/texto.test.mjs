import test from 'node:test';
import assert from 'node:assert/strict';
import {poucoJapones,cargo,umIdioma,quebra,separa,junta,serve,idioma,fixo,repetido} from '../web/texto.js';
const vai=(s,f)=>{
  const p=separa(s);
  return junta(p,f(p.html))
};
test(
  'códigos das pontas voltam no lugar',
  ()=>assert.equal(vai('{sc=1}{color=#fff}Hello there.{/color}{w}',()=>'Olá.'),'{sc=1}{color=#fff}Olá.{/color}{w}')
);
test('código do meio vira marca e volta',()=>assert.equal(vai('Hi{cps=20} friend',h=>{
  assert.match(h,/<img id="?\d/);
  return h.replace('Hi','Oi').replace('friend','amigo')
}),'Oi{cps=20} amigo'));
test('código perdido pelo tradutor não some',()=>assert.equal(vai('Hi{w=0.5} friend',()=>'Oi amigo'),'Oi amigo{w=0.5}'));
test(
  'variável do jogo volta igual',
  ()=>assert.equal(vai('Come here, [mc_nome].',h=>h.replace('Come here','Venha cá')),'Venha cá, [mc_nome].')
);
test('sinais de html não quebram',()=>assert.equal(vai('A < B & C',h=>{
  assert.ok(!/ < /.test(h));
  return h
}),'A < B & C'));
test('quebra de linha volta',()=>assert.equal(vai('One\nTwo',h=>h.replace('One','Um').replace('Two','Dois')),'Um\nDois'));
test(
  'porcentagem do Python volta',
  ()=>assert.equal(vai('You have %(n)s coins',h=>h.replace('You have','Você tem').replace('coins','moedas')),'Você tem %(n)s moedas')
);
for(const s of [
  '',
  '...',
  '123',
  'x2',
  '???',
  '[mc_nome]',
  '{w=0.2}',
  'InimigoA_029',
  'images/a.png',
  'PlayerController',
  'https://a.com'
]) test('não traduz: '+s,()=>assert.equal(serve(s),false));
for(const s of ['Yes','Game Over','はい','I am here','GetStarted now']) test('traduz: '+s,()=>assert.equal(serve(s),true));
test('idioma',()=>{
  assert.equal(idioma('はい、そうです'),'ja');
  assert.equal(idioma('Hello'),'en')
});
test('menu fixo',()=>{
  assert.equal(fixo('Save'),'Salvar');
  assert.equal(fixo('LOAD'),'CARREGAR');
  assert.equal(fixo('{b}Yes{/b}'),undefined);
  assert.equal(fixo('セーブしますか？'),'Deseja salvar?')
});
test('repetição sem fim é cortada',()=>{
  assert.equal(repetido('Ah'+'ah'.repeat(60),'Ahh'),true);
  assert.equal(repetido('Muito, muito obrigado','Thank you so much'),false)
});
test('espaço ao lado da variável',()=>{
  assert.equal(vai('Bye, [nome] my dear.',()=>'Tchau, <img id=0>minha querida.'),'Tchau, [nome] minha querida.');
  assert.equal(vai('We move [obj]...',()=>'Vamos mudar<img id=0>...'),'Vamos mudar [obj]...')
});
test('gaguejo não vai para o tradutor',()=>{
  assert.equal(separa('T-That was close...').html,'That was close...');
  assert.equal(separa('(I-Is that rain?)').html,'(Is that rain?)');
  assert.equal(separa('Send an e-mail, X-ray 2').html,'Send an e-mail, X-ray 2')
});
test('cargo é traduzido, nome próprio não',()=>{
  for(const n of ['Doctor','Customer 2','Captain','The Ghost','Old man'])assert.ok(cargo(n),n);
  for(const n of ['Carol','Marina','Guide: Tomas R.','???','Bento'])assert.ok(!cargo(n),n)
});
test('aviso bilíngue fica só com o inglês',()=>{
  assert.equal(umIdioma('  名前を入れてください。\nType your name.'),'Type your name.');
  assert.equal(umIdioma('こんにちは。\n元気？'),'こんにちは。\n元気？');
  assert.equal(umIdioma('Hello there my friend.'),'Hello there my friend.')
});
test('quebra de linha volta em partes parecidas',()=>{
  assert.equal(quebra('uma frase bem comprida aqui','a long\nsentence').split('\n').length,2);
  assert.equal(quebra('uma frase','a phrase'),'uma frase');
  assert.equal(quebra('oi [nome] tudo bem com você','hi [nome]\nhow are'),'oi [nome] tudo bem com você')
});
test('um nome em japonês não liga o modelo de japonês',()=>{
  const en=Array(100).fill('Hello there');
  assert.ok(poucoJapones([...en,'花子_AB']));
  assert.ok(!poucoJapones(en));
  assert.ok(!poucoJapones(['設定','Start']));
  assert.ok(!poucoJapones(Array(100).fill('扉が開いた')))
});
