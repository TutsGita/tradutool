import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import {separa,junta,serve,lingua,emenda,fixo} from '../web/texto.js';
const M=new Set(['cor1','fim','nota']),vai=(s,f,m=M)=>{
  const p=separa(s,m);
  return junta(p,f(p.html))
};
test('colchete é fala no RPG Maker e código no Ren\'Py',()=>{
  assert.equal(vai('[Open the door.]',h=>{
    assert.equal(h,'[Open the door.]');
    return '[Abra a porta.]'
  }),'[Abra a porta.]');
  assert.equal(serve('[Restore]',M),true);
  assert.equal(serve('[mc_nome]'),false)
});
test('atalho de cor do jogo continua sendo código',()=>{
  assert.equal(vai('[cor1]Hello there',h=>{
    assert.equal(h,'Hello there');
    return 'Olá'
  }),'[cor1]Olá');
  assert.equal(serve('[cor1]',M),false)
});
test('códigos do RPG Maker voltam',()=>{
  assert.equal(vai('\\SOM[5]\\HexColor<#336699>Wait\\.\\.\\. come back!\\!\\^',h=>{
    assert.ok(!/\\|Hex/.test(h),h);
    return h.replace('Wait','Espera').replace('come back','volta')
  }),'\\SOM[5]\\HexColor<#336699>Espera\\.\\.\\. volta!\\!\\^')
});
test('itálico colado na palavra não esconde a palavra', () => {
  const r = vai('I \\fihate\\fr you', h => {
    assert.match(h, /hate/);
    return h.replace('I ', 'Eu ').replace('hate', 'odeio').replace('you', 'você');
  });
  assert.equal(r, 'Eu \\fiodeio\\fr você');
});
test(
  'valor do RPG Maker conta como palavra',
  ()=>assert.equal(
    vai('You got \\V[3] coins from \\N[1].',()=>'Você ganhou <img id=0>moedas de<img id=1>.'),
    'Você ganhou \\V[3] moedas de \\N[1].'
  )
);
test('%1 do sistema volta',()=>assert.equal(vai('%1 emerged!',h=>h.replace('emerged','apareceu')),'%1 apareceu!'));
test('linhas quebradas no meio da frase são emendadas',()=>{
  assert.equal(
    emenda('El faro está cerrado, pero desde\nla playa se ve la luz.'),
    'El faro está cerrado, pero desde la playa se ve la luz.'
  );
  assert.equal(emenda('First one.\nSecond one.'),'First one.\nSecond one.');
  assert.equal(emenda('Marina:\nah, creo que no'),'Marina:\nah, creo que no');
  assert.equal(emenda('Yes\nNo'),'Yes\nNo');
  assert.equal(emenda('La playa :3\\!\nun barco'),'La playa :3\\!\nun barco')
});
test('reconhece a língua do jogo',()=>{
  assert.equal(lingua(['¿Dónde está el barco ahora?','No veo una vela desde la playa.','Dile que el capitán preguntó por él.']),'es');
  assert.equal(lingua(['What should we do with the boat?','I have not seen a boat.']),'en');
  assert.equal(lingua(['扉が開いた','はい、そうです']),'ja');
  assert.equal(lingua(['Você não sabe o que está fazendo.','Então isso não é com a gente.']),'pt');
  assert.equal(lingua(['배가 언제 와요?','무슨 배?']),'outra')
});
test('escrita que o tradutor não conhece fica como está',()=>{
  assert.equal(serve('무슨 배?'),false);
  assert.equal(serve('Привет, друг'),false)
});
test('menu em espanhol',()=>{
  assert.equal(fixo('Nueva partida'),'Novo jogo');
  assert.equal(fixo('Guardar'),'Salvar')
});

// o encaixe dentro de um RPG Maker de mentira
function jogo(D,A={}){
  const c={console};
  vm.createContext(c);
  vm.runInContext(`
  function Bitmap(){this.width=200;this.saiu=[]} Bitmap.prototype.measureTextWidth=function(t){return t.length*10};Bitmap.prototype.drawText=function(t){this.saiu.push(t)};
  function Window_Base(){this.contents=new Bitmap()} Window_Base.prototype.resetFontSettings=function(){};Window_Base.prototype.convertEscapeCharacters=function(t){return t.replace(/\\\\/g,'\\x1b')};
  Window_Base.prototype.flushTextState=function(s){this.contents.drawText(s)};
  function Window_Help(){Window_Base.call(this)} Window_Help.prototype=Object.create(Window_Base.prototype);
  function Window_Message(){Window_Base.call(this)} Window_Message.prototype=Object.create(Window_Base.prototype);Window_Message.prototype.newLineX=function(){return 0};Window_Message.prototype.startMessage=function(){this.fala=$gameMessage._texts.join('\\n')};
  function Game_Message(){this._texts=[]} Game_Message.prototype.setChoices=function(c){this._choices=c};Game_Message.prototype.setSpeakerName=function(n){this.nome=n};
  var $gameMessage=new Game_Message(),$dataSystem={terms:{basic:['Level',null],commands:['Fight'],params:[],messages:{emerge:'%1 emerged!'}}},DataManager={onLoad:function(){}};`,c);
  const js=fs
    .readFileSync(new URL('../recursos/rpgmaker.js',import.meta.url),'utf8')
    .replace('__TEXTOS__',()=>JSON.stringify(D))
    .replace('__APELIDOS__',()=>JSON.stringify(A));
  vm.runInContext(js,c);
  return s=>vm.runInContext(s,c);
}
test('encaixe: fala inteira, escolhas e nome',()=>{
  const g=jogo({'One\nTwo':'Um e dois','Yes':'Sim','Guard':'Guarda'});
  g(
    `$gameMessage._texts=['One','Two'];var w=new Window_Message();w.startMessage();$gameMessage.setChoices(['Yes','???']);$gameMessage.setSpeakerName('Guard')`
  );
  assert.equal(g('w.fala'),'Um e dois');
  assert.equal(g('$gameMessage._choices.join()'),'Sim,???');
  assert.equal(g('$gameMessage.nome'),'Guarda')
});
test('encaixe: fala comprida quebra na largura da caixa',()=>{
  const g=jogo({'Hi':'\\C[1]uma frase bem comprida que não cabe na caixa'});
  g(`$gameMessage._texts=['Hi'];var w=new Window_Message();w.startMessage()`);
  const l=g('w.fala').split('\n');
  assert.ok(l.length>1);
  for(const x of l)assert.ok(x.replace(/\\C\[1\]/,'').length<=20,x)
});
test('encaixe: menu desenhado troca, pedaço de fala já traduzida não',()=>{
  const g=jogo({'No':'Não','Potion':'Poção'});
  g(`var w=new Window_Base();w.contents.drawText('No');w.contents.drawText(' Potion ');w.contents.drawText(25);w.flushTextState('No')`);
  assert.equal(g('w.contents.saiu.join("|")'),'Não| Poção |25|No')
});
test('encaixe: código na ponta não impede a troca',()=>{
  const g=jogo({'Potion':'Poção'});
  assert.equal(g(`new Window_Base().convertEscapeCharacters('\\\\I[5]Potion')`),'\x1bI[5]Poção')
});
test('encaixe: termos do sistema e apelido de outro idioma',()=>{
  const g=jogo({'Level':'Nível','%1 emerged!':'%1 apareceu!','What?':'O quê?'},{'뭐?':'What?'});
  g('DataManager.onLoad($dataSystem)');
  assert.equal(g('$dataSystem.terms.basic[0]'),'Nível');
  assert.equal(g('$dataSystem.terms.messages.emerge'),'%1 apareceu!');
  assert.equal(g(`new Window_Base().convertEscapeCharacters('뭐?')`),'O quê?')
});
test('caixa com várias frases: cada linha é traduzida sozinha e volta junta',async()=>{const {porLinha}=await import('../web/motor.js');
  const pedidos=[],saiu=[];
  const r=await porLinha(['[One.] \n[Two.]','[Two.]','a b\nc d'],{marcas:[]},p=>saiu.push(...p),async(l,op,cada)=>{
    pedidos.push(...l);
    const m=new Map(l.map(x=>[x,x.toUpperCase()]));
    for(const e of m)cada([e]);
    return m
  });
  assert.deepEqual(pedidos,['[Two.]','a b\nc d','[One.] ']);
  assert.equal(r.get('[One.] \n[Two.]'),'[ONE.] \n[TWO.]');
  assert.equal(r.get('a b\nc d'),'A B\nC D');
  assert.equal(saiu.length,3)});
test('encaixe: fonte desenhada sem ê e ç mostra a letra sem acento',()=>{
  const g=jogo({'Pref':'Preferência “já” ação'});
  g(
    `var b=new Bitmap();b.fontBitmap=function(){var m={'á':1,'"':1};'abcdefghijklmnopqrstuvwxyzP'.split('').forEach(function(c){m[c]=1});return {bitmaps:m}};b.drawText('Pref');var c=new Bitmap();c.drawText('Pref')`
  );
  assert.equal(g('b.saiu[0]'),'Preferencia "já" acao');
  assert.equal(g('c.saiu[0]'),'Preferência “já” ação')
});
test('parar no meio guarda quase tudo que já foi traduzido',async()=>{
  const {porLinha}=await import('../web/motor.js');
  const l=Array.from({length:2000},(_,i)=>`Line ${i} ${'x'.repeat(i%50)}.\nOther ${i} ${'y'.repeat(i*7%50)}.\nThird ${i}.`);
  let feitas=0,entregues=0;
  await porLinha(l,{marcas:[],parou:()=>feitas>=3000},p=>entregues+=p.length,async(x,op,cada)=>{
    for(const t of [...x].sort((a,b)=>a.length-b.length)){
      if(op.parou())return;
      feitas++;
      cada([[t,t]])
    }
  });
  assert.ok(entregues>=800,`só ${entregues} de 1000`)
});
test('texto curto não é confundido com espanhol',async()=>{
  const {origem}=await import('../web/motor.js');
  for(const s of ['Press Y','Del','La Rosa'])assert.equal(origem([s],{}),'auto',s);
  assert.equal(origem(Array(9).fill('¿Dónde está el barco ahora?'),{}),'es');
  assert.equal(origem(['Press Y'],{de:'es'}),'es')
});
