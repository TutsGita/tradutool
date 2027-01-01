// Cenas inventadas, desenhadas por codigo: nenhuma arte de jogo nem imagem de terceiros.
function rnd(s){return()=>((s=Math.imul(s^s>>>15,s|1),s^=s+Math.imul(s^s>>>7,s|61),(s^s>>>14)>>>0)/4294967296)}
const W=1600,H=900;
function ceu(c,cs){const g=c.createLinearGradient(0,0,0,H);
  cs.forEach((x,i)=>g.addColorStop(i/(cs.length-1),x));
  c.fillStyle=g;
  c.fillRect(0,0,W,H)}
function luz(c,x,y,r,cor,a=1){const g=c.createRadialGradient(x,y,0,x,y,r);
  g.addColorStop(0,cor);
  g.addColorStop(1,'transparent');
  c.globalAlpha=a;
  c.fillStyle=g;
  c.fillRect(0,0,W,H);
  c.globalAlpha=1}
function monte(c,R,y,amp,cor,k=5){let p=Array.from({length:k*2+1},()=>R()),n=p.length-1;
  c.fillStyle=cor;
  c.beginPath();
  c.moveTo(0,H);
  for(let x=0;x<=W;x+=4){let t=x/W*n,
      i=Math.min(n-1,t|0),
      f=t-i,
      s=f*f*(3-2*f),
      v=p[i]+(p[i+1]-p[i])*s+Math.sin(x*.021+y)*.05+Math.sin(x*.06)*.025;
    c.lineTo(x,y-v*amp)}
  c.lineTo(W,H);
  c.fill()}
function estrelas(c,R,n,ate){for(let i=0;i<n;i++){c.globalAlpha=.25+R()*.75;
  c.fillStyle='#fff';
  c.beginPath();
  c.arc(R()*W,R()*ate,.5+R()*1.5,0,7);
  c.fill()}
  c.globalAlpha=1}
function pinho(c,x,y,h,cor){c.fillStyle=cor;
  c.beginPath();
  for(let i=0;i<5;i++){const t=y-h+h*i*.17,l=h*(.07+i*.045);
    c.moveTo(x,t-h*.05);
    c.lineTo(x-l,t+h*.24);
    c.lineTo(x+l,t+h*.24)}
  c.fill();
  c.fillRect(x-h*.014,y-h*.1,h*.028,h*.12)}
function grao(c,R){const d=c.getImageData(0,0,W,H);
  for(let i=0;i<d.data.length;i+=4){const n=(R()-.5)*9;
    d.data[i]+=n;
    d.data[i+1]+=n;
    d.data[i+2]+=n}
  c.putImageData(d,0,0)}
const CENAS={
  farol(c,R){ceu(c,['#0b1638','#21316b','#5d4f93','#e08a86','#f7c491']);
    estrelas(c,R,190,380);
    luz(c,1060,560,620,'#ffb98a',.55);
    c.fillStyle='#fff3d8';
    c.beginPath();
    c.arc(1120,250,66,0,7);
    c.fill();
    luz(c,1120,250,330,'#ffe9c4',.45);
    monte(c,R,600,90,'#54487f',4);
    monte(c,R,625,60,'#3a3568',5);
    const g=c.createLinearGradient(0,620,0,H);
    g.addColorStop(0,'#b0718a');
    g.addColorStop(.3,'#4a4380');
    g.addColorStop(1,'#0d1433');
    c.fillStyle=g;
    c.fillRect(0,620,W,280);
    for(let i=0;i<170;i++){const y=626+R()*R()*260,s=(y-600)/60;
      c.globalAlpha=.1+R()*.35;
      c.fillStyle='#ffe2bd';
      c.fillRect(1120+(R()-.5)*(130+s*90),y,18+R()*50*s*.4,1+s*.5)}
    c.globalAlpha=1;
    c.fillStyle='#0c1230';
    c.beginPath();
    c.moveTo(W,560);
    c.bezierCurveTo(1500,560,1440,600,1380,640);
    c.bezierCurveTo(1300,690,1230,720,1120,790);
    c.lineTo(1040,H);
    c.lineTo(W,H);
    c.fill();
    c.fillStyle='#101738';
    c.beginPath();
    c.moveTo(1428,610);
    c.lineTo(1446,390);
    c.lineTo(1490,390);
    c.lineTo(1508,610);
    c.fill();
    c.fillStyle='#e7c9b2';
    c.fillRect(1439,470,58,26);
    c.fillRect(1433,545,70,26);
    c.fillStyle='#101738';
    c.fillRect(1438,380,60,12);
    c.fillStyle='#fff1c2';
    c.fillRect(1450,350,36,30);
    c.fillStyle='#101738';
    c.beginPath();
    c.moveTo(1442,350);
    c.lineTo(1468,322);
    c.lineTo(1494,350);
    c.fill();
    luz(c,1468,365,260,'#ffe7a3',.75);
    c.globalAlpha=.34;
    {const b=c.createLinearGradient(1450,0,420,0);
      b.addColorStop(0,'#fff0bd');
      b.addColorStop(1,'transparent');
      c.fillStyle=b}
    ;
    c.beginPath();
    c.moveTo(1450,362);
    c.lineTo(300,250);
    c.lineTo(300,420);
    c.lineTo(1450,370);
    c.fill();
    c.globalAlpha=1},
  bosque(c,R){ceu(c,['#d8f0c9','#7cc2a0','#2f7d74','#123f46']);
    luz(c,960,190,720,'#fffbd6',.95);
    for(let k=0;k<5;k++){const cor=['#6fb39a','#4a917f','#2d6e66','#174a4b','#0a2a2f'][k];
      for(let i=0;i<26-k*4;i++)pinho(c,R()*W,620+k*75,260+k*90+R()*130,cor);
      c.globalAlpha=.28-k*.04;
      c.fillStyle='#e9ffe2';
      c.fillRect(0,480+k*70,W,90);
      c.globalAlpha=1;
      monte(c,R,650+k*62,40,cor,6)}
    c.globalCompositeOperation='screen';
    for(let i=0;i<7;i++){c.globalAlpha=.10;
      c.fillStyle='#fdffd8';
      c.beginPath();
      c.moveTo(930+i*14,120);
      c.lineTo(300+i*190,H);
      c.lineTo(390+i*190,H);
      c.lineTo(960+i*14,120);
      c.fill()}
    c.globalCompositeOperation='source-over';
    c.globalAlpha=1;
    for(let i=0;i<60;i++)luz(c,R()*W,380+R()*480,5+R()*9,'#f7ffb0',.8)},
  cidade(c,R){ceu(c,['#120a2c','#3a1560','#a02f86','#ff7d7a']);
    luz(c,900,640,700,'#ff6fae',.5);
    estrelas(c,R,70,260);
    for(let k=0;k<4;k++){const cor=['#5a2377','#3d1862','#25104a','#0f0828'][k];
      let x=-20;
      while(x<W){const l=50+R()*95+k*12,h=170+R()*330-k*18;
        c.fillStyle=cor;
        c.fillRect(x,720-h+k*22,l,H);
        if(k>0)for(let a=720-h+k*22+14;a<720;a+=17)for(let b=x+9;b<x+l-10;b+=15)if(R()<.34){c.globalAlpha=.5+R()*.5;
          c.fillStyle=['#ffd27a','#7af0ff','#ff8ad8','#fff2c9'][R()*4|0];
          c.fillRect(b,a,6,8)}
        c.globalAlpha=1;
        x+=l+R()*14}}
    const g=c.createLinearGradient(0,720,0,H);
    g.addColorStop(0,'#2b0f4d');
    g.addColorStop(1,'#08041a');
    c.fillStyle=g;
    c.fillRect(0,740,W,200);
    for(let i=0;i<150;i++){c.globalAlpha=.12+R()*.3;
      c.fillStyle=['#ff8ad8','#7af0ff','#ffd27a'][R()*3|0];
      const x=R()*W;
      c.fillRect(x,744,3+R()*6,20+R()*130)}
    c.globalAlpha=1;
    c.fillStyle='#0a0520';
    c.fillRect(0,690,W,16);
    c.fillStyle='#16093a';
    c.fillRect(980,632,330,58);
    for(let i=0;i<7;i++){c.fillStyle='#ffe9a8';
      c.fillRect(996+i*44,645,32,22)}
    luz(c,1310,668,200,'#fff0b8',.7)},
  duna(c,R){ceu(c,['#3c1f4e','#b2485a','#f28a4b','#ffd489']);
    luz(c,1080,390,520,'#fff0c0',.8);
    c.fillStyle='#fff3cf';
    c.beginPath();
    c.arc(1080,390,96,0,7);
    c.fill();
    ['#c9624f','#a4434b','#742d44','#451b38'].forEach((x,k)=>monte(c,R,610+k*85,150-k*14,x,2+k));
    c.fillStyle='#2a1029';
    for(let i=0;i<4;i++){const x=850+i*58,y=600+i*4;
      c.beginPath();
      c.ellipse(x,y,17,10,0,0,7);
      c.fill();
      c.fillRect(x-12,y,3,26);
      c.fillRect(x+9,y,3,26);
      c.fillRect(x+12,y-24,5,22);
      c.beginPath();
      c.arc(x,y-14,8,0,7);
      c.fill()}},
  fundo(c,R){ceu(c,['#a4f4ee','#2fb5cf','#0d5f9a','#06214f']);
    luz(c,800,-40,700,'#f2fffb',.9);
    c.globalCompositeOperation='screen';
    for(let i=0;i<10;i++){c.globalAlpha=.13;
      c.fillStyle='#d9fffb';
      const x=420+i*85;
      c.beginPath();
      c.moveTo(x,0);
      c.lineTo(x-260+i*58,H);
      c.lineTo(x-170+i*58,H);
      c.lineTo(x+34,0);
      c.fill()}
    c.globalCompositeOperation='source-over';
    c.globalAlpha=1;
    monte(c,R,760,170,'#0a4a7f',4);
    monte(c,R,830,140,'#07305f',5);
    for(let i=0;i<46;i++){c.strokeStyle='#04173b';
      c.lineWidth=5;
      const x=R()*W,h=90+R()*210;
      c.beginPath();
      c.moveTo(x,H);
      c.bezierCurveTo(x+40,H-h*.4,x-40,H-h*.7,x+20,H-h);
      c.stroke()}
    c.fillStyle='#07284f';
    for(let i=0;i<22;i++){const x=950+R()*330,y=300+R()*170,s=7+R()*9;
      c.beginPath();
      c.ellipse(x,y,s*1.9,s*.7,0,0,7);
      c.fill();
      c.beginPath();
      c.moveTo(x-s*1.7,y);
      c.lineTo(x-s*2.8,y-s*.8);
      c.lineTo(x-s*2.8,y+s*.8);
      c.fill()}},
  norte(c,R){ceu(c,['#06131f','#0c2f3f','#1e6a6a','#9be0c0']);
    estrelas(c,R,260,520);
    c.globalCompositeOperation='screen';
    for(let k=0;k<3;k++)for(let x=0;x<W;x+=3){const y=170+k*70+Math.sin(x*.004+k)*85+Math.sin(x*.011)*28,
        h=180+Math.sin(x*.02+k*2)*60,
        g=c.createLinearGradient(0,y-h,0,y);
      g.addColorStop(0,'transparent');
      g.addColorStop(1,['#39ffb0','#54d6ff','#a06bff'][k]);
      c.globalAlpha=.20;
      c.fillStyle=g;
      c.fillRect(x,y-h,3,h)}
    c.globalCompositeOperation='source-over';
    c.globalAlpha=1;
    monte(c,R,660,300,'#3a7f88',5);
    monte(c,R,720,210,'#215763',6);
    monte(c,R,790,70,'#dff5f0',3);
    for(let i=0;i<30;i++)pinho(c,R()*W,815+R()*50,70+R()*110,'#0b2a33')},
  colina(c,R){ceu(c,['#1a0f2e','#4b2a63','#9c5b86','#e8a7a0']);
    luz(c,1000,300,520,'#ffd9e2',.5);
    c.fillStyle='#ffe9ec';
    c.beginPath();
    c.arc(1000,290,112,0,7);
    c.fill();
    monte(c,R,640,110,'#7a4674',4);
    c.fillStyle='#27133a';
    c.beginPath();
    c.moveTo(380,H);
    c.bezierCurveTo(700,820,820,560,1010,555);
    c.bezierCurveTo(1210,560,1300,800,W,850);
    c.lineTo(W,H);
    c.fill();
    c.fillStyle='#180a27';
    c.fillRect(940,430,130,130);
    c.fillRect(1060,470,70,90);
    c.beginPath();
    c.moveTo(922,436);
    c.lineTo(1005,345);
    c.lineTo(1088,436);
    c.fill();
    c.beginPath();
    c.moveTo(1050,474);
    c.lineTo(1096,425);
    c.lineTo(1146,474);
    c.fill();
    c.fillRect(1040,360,16,50);
    c.fillStyle='#ffcf7d';
    c.fillRect(968,462,22,32);
    c.fillRect(1020,462,22,32);
    c.fillRect(1086,496,20,26);
    luz(c,1000,478,150,'#ffcf7d',.55);
    monte(c,R,880,80,'#120720',5)},
  orbita(c,R){ceu(c,['#04040e','#0c0d2a','#1c1a4a']);
    estrelas(c,R,520,H);
    luz(c,420,260,640,'#6a3bd0',.5);
    luz(c,1300,700,520,'#1a8ecf',.35);
    const g=c.createRadialGradient(960,360,40,1080,470,330);
    g.addColorStop(0,'#ffe0b0');
    g.addColorStop(.45,'#e07a5c');
    g.addColorStop(1,'#2b1036');
    c.fillStyle=g;
    c.beginPath();
    c.arc(1080,470,270,0,7);
    c.fill();
    c.save();
    c.beginPath();
    c.arc(1080,470,270,0,7);
    c.clip();
    for(let i=0;i<15;i++){c.globalAlpha=.14;
      c.fillStyle=i%2?'#fff1d8':'#5c2145';
      c.fillRect(780,220+i*36+R()*12,620,10+R()*16)}
    c.restore();
    c.globalAlpha=1;
    c.strokeStyle='#f3d3b6';
    [30,16,7].forEach((l,i)=>{
      c.globalAlpha=.5-i*.1;
      c.lineWidth=l;
      c.beginPath();
      c.ellipse(1080,470,420+i*44,82+i*9,-.28,-.35,Math.PI+.35);
      c.stroke()
    });
    c.globalAlpha=1}};
export const LISTA=[
  ['farol','The Last Harbor',"600 20px Georgia",'Traduzido'],
  ['bosque','Glass Woods',"italic 600 20px Constantia",''],
  ['cidade','Neon Tram',"700 20px Bahnschrift",''],
  ['duna','Salt & Sand',"700 20px Cambria",'Traduzindo 42%'],
  ['fundo','Below the Blue',"600 20px Corbel",''],
  ['norte','Silent North',"300 20px 'Segoe UI'",'Novo'],
  ['colina','House on the Hill',"italic 700 20px Georgia",''],
  ['orbita','Orbit Nine',"700 20px Bahnschrift",'Pela tela']
];
/** Cena larga em JPEG, como a tela de titulo que o programa acha nos arquivos de um jogo. */
export async function cena(id) {
  const i = LISTA.findIndex(x => x[0] === id);
  const a = document.createElement('canvas');
  a.width = W;
  a.height = H;
  const c = a.getContext('2d'), R = rnd(77 + i * 131);
  CENAS[id](c, R);
  grao(c, R);
  return (await new Promise(r => a.toBlob(r, 'image/jpeg', .9))).arrayBuffer();
}
