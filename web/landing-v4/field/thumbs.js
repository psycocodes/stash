// made-up thumbnails for the stash landing directions, drawn on canvas
(()=>{
const C={video:'#ff6b5e',audio:'#5fd39a',photo:'#7fa8ff',gif:'#ffc466',list:'#b08cff'};
function rr(x,X,Y,W,H,R){x.beginPath();x.moveTo(X+R,Y);x.arcTo(X+W,Y,X+W,Y+H,R);x.arcTo(X+W,Y+H,X,Y+H,R);x.arcTo(X,Y+H,X,Y,R);x.arcTo(X,Y,X+W,Y,R);x.closePath()}
function base(x,W,H,col){x.clearRect(0,0,W,H);rr(x,0,0,W,H,30);x.save();x.clip();x.fillStyle='#141414';x.fillRect(0,0,W,H);x.fillStyle=col;x.fillRect(30,0,W-60,5)}
function label(x,W,y,t,m){x.fillStyle='#F2F2F0';x.font='600 30px Geist';x.fillText(t,26,y);x.fillStyle='#8f8f8a';x.font='500 21px "Geist Mono"';x.fillText(m,26,y+32)}
function grain(x,X,Y,W,H,a){const n=900;x.fillStyle=`rgba(255,255,255,${a})`;for(let i=0;i<n;i++){x.fillRect(X+Math.random()*W,Y+Math.random()*H,1.2,1.2)}}
const DRAW={
 video:{w:512,h:400,c:C.video,kind:'video',mb:94,say:'<b>Video saved.</b> <em>stash picked the best picture, with its sound.</em>',anim:true,
  f(x,t){const W=512;base(x,W,400,C.video);
   const g=x.createLinearGradient(0,0,0,288);g.addColorStop(0,'#1a2233');g.addColorStop(.55,'#c8704c');g.addColorStop(1,'#f3b47a');x.fillStyle=g;x.fillRect(0,5,W,283);
   const sy=196-Math.sin(t*.25)*10;const sg=x.createRadialGradient(330,sy,4,330,sy,120);sg.addColorStop(0,'#fff3d6');sg.addColorStop(.2,'#ffd59a');sg.addColorStop(1,'#ffd59a00');x.fillStyle=sg;x.fillRect(0,5,W,283);
   x.fillStyle='#fff6e2';x.beginPath();x.arc(330,sy,26,0,7);x.fill();
   const hill=(o,yb,a,col,sp)=>{x.fillStyle=col;x.beginPath();x.moveTo(0,288);for(let i=0;i<=W;i+=8)x.lineTo(i,yb+Math.sin((i+t*sp)/a)*14+Math.sin((i+t*sp)/(a*.37))*5);x.lineTo(W,288);x.fill()};
   hill(0,220,70,'#5a3a36',12);hill(0,242,52,'#2c1e1c',22);
   // the city on the far hill
   x.fillStyle='#1b1413';for(let i=0;i<14;i++){const bx=40+i*30,bh=12+((i*37)%28);x.fillRect(bx,232-bh,18,bh+20)}
   hill(0,262,40,'#120d0c',36);
   // a runner, small, crossing
   const rx=((t*30)%(W+60))-30,ph=Math.sin(t*9);x.strokeStyle='#0a0707';x.lineWidth=4;x.lineCap='round';x.beginPath();x.arc(rx,232,6,0,7);x.fillStyle='#0a0707';x.fill();
   x.beginPath();x.moveTo(rx,238);x.lineTo(rx-2,256);x.moveTo(rx-2,256);x.lineTo(rx-2+ph*9,272);x.moveTo(rx-2,256);x.lineTo(rx-2-ph*9,272);x.moveTo(rx,242);x.lineTo(rx+ph*8,252);x.moveTo(rx,242);x.lineTo(rx-ph*8,250);x.stroke();
   x.fillStyle='#0008';x.beginPath();x.arc(256,140,34,0,7);x.fill();x.fillStyle='#fff';x.beginPath();x.moveTo(246,124);x.lineTo(246,156);x.lineTo(272,140);x.fill();
   const p=.43+((t*.02)%.5);x.fillStyle='#ffffff40';x.fillRect(26,268,W-52,5);x.fillStyle=C.video;x.fillRect(26,268,(W-52)*p,5);
   label(x,W,334,'Morning run, Lisbon','Video · 1080p · 4:12');x.restore()}},
 photo:{w:400,h:500,c:C.photo,kind:'photo',mb:6.2,say:'<b>Photo saved</b> <em>at full size, not a screenshot.</em>',
  f(x){const W=400;base(x,W,500,C.photo);
   const g=x.createLinearGradient(0,0,0,210);g.addColorStop(0,'#0f1a33');g.addColorStop(1,'#6a7fb0');x.fillStyle=g;x.fillRect(0,5,W,205);
   for(let i=0;i<60;i++){x.fillStyle=`rgba(255,255,255,${Math.random()*.7})`;x.fillRect(Math.random()*W,5+Math.random()*150,1.5,1.5)}
   x.fillStyle='#f4f0e6';x.beginPath();x.arc(282,88,22,0,7);x.fill();
   const s=x.createLinearGradient(0,210,0,390);s.addColorStop(0,'#2b3f66');s.addColorStop(1,'#0b1424');x.fillStyle=s;x.fillRect(0,210,W,180);
   for(let i=0;i<26;i++){const y=214+i*7,w=60-i*1.6+Math.random()*14;x.fillStyle=`rgba(244,240,230,${.55-i*.018})`;x.fillRect(282-w/2+Math.sin(i)*6,y,w,2)}
   x.fillStyle='#0a1220';x.beginPath();x.moveTo(0,330);x.quadraticCurveTo(120,300,220,350);x.quadraticCurveTo(320,390,400,360);x.lineTo(400,390);x.lineTo(0,390);x.fill();
   grain(x,0,5,W,385,.05);label(x,W,432,'Low tide','Photo · full size');x.restore()}},
 post:{w:512,h:470,c:C.gif,kind:'post',mb:3.8,say:'<b>Post saved.</b> <em>In any app, tap Share, then stash. Same result.</em>',
  f(x){const W=512;base(x,W,470,C.gif);
   const a=x.createRadialGradient(46,44,2,56,56,30);a.addColorStop(0,'#ffd9a8');a.addColorStop(.6,'#e07a52');a.addColorStop(1,'#6b2d1d');x.fillStyle=a;x.beginPath();x.arc(56,58,28,0,7);x.fill();
   x.fillStyle='#F2F2F0';x.font='600 26px Geist';x.fillText('Marisol',98,54);x.fillStyle='#8f8f8a';x.font='500 19px "Geist Mono"';x.fillText('@marisol.cooks · 2h',98,80);
   x.fillStyle='#e4e4e0';x.font='400 25px Geist';x.fillText('Tried every pasta shape so you',26,128);x.fillText("don't have to. This one wins.",26,160);
   rr(x,26,184,W-52,256,22);x.save();x.clip();const b=x.createRadialGradient(330,260,10,300,300,300);b.addColorStop(0,'#f6c66e');b.addColorStop(.5,'#c9672e');b.addColorStop(1,'#3b1c12');x.fillStyle=b;x.fillRect(26,184,W-52,256);
   // fusilli: wavy twists in a bowl
   x.fillStyle='#f3e7cf22';x.beginPath();x.ellipse(256,330,170,82,0,0,7);x.fill();
   for(let k=0;k<9;k++){const cx=150+(k%3)*100+((k/3|0)%2)*30,cy=290+(k/3|0)*34;x.strokeStyle='#ffe2a0';x.lineWidth=9;x.lineCap='round';x.beginPath();for(let i=0;i<=40;i++){const u=i/40;x.lineTo(cx-40+u*80,cy+Math.sin(u*Math.PI*4+k)*9-u*6)}x.stroke();x.strokeStyle='#d9a454';x.lineWidth=3;x.stroke()}
   x.fillStyle='#3b8f3a';for(let k=0;k<5;k++){x.beginPath();x.ellipse(190+k*38,262+(k%2)*60,9,5,k,0,7);x.fill()}
   x.restore();x.restore()}},
 gif:{w:340,h:360,c:C.gif,kind:'GIF',mb:1.1,say:'<b>GIF saved as a GIF,</b> <em>so it still loops.</em>',anim:true,
  f(x,t){const W=340;base(x,W,360,C.gif);x.fillStyle='#1d1a14';x.fillRect(0,5,W,355);
   const f=Math.floor(t*7),bob=f%8<4?0:6,blink=f%20>17,P=14,ox=58,oy=60+bob;
   const body=['......####......','....########....','...##########...','..############..','..############..','.##############.','.##############.','.##############.','.##############.','..############..','..############..','...##########...'];
   x.fillStyle='#ffc466';body.forEach((row,r)=>[...row].forEach((ch,c)=>{if(ch==='#')x.fillRect(ox+c*P,oy+r*P,P,P)}));
   x.fillStyle='#1d1a14';if(blink){x.fillRect(ox+5*P,oy+5*P,2*P,P/2);x.fillRect(ox+9*P,oy+5*P,2*P,P/2)}else{x.fillRect(ox+5*P,oy+4*P,2*P,2*P);x.fillRect(ox+9*P,oy+4*P,2*P,2*P)}
   x.fillRect(ox+7*P,oy+8*P,2*P,P);x.fillStyle='#ffffff10';x.fillRect(ox+70,oy+250,90,12);
   x.fillStyle=C.gif;rr(x,20,22,64,30,7);x.fill();x.fillStyle='#0b0b0b';x.font='700 19px "Geist Mono"';x.fillText('GIF',32,44);x.restore()}},
 song:{w:512,h:300,c:C.audio,kind:'song',mb:56.3,say:'<b>Song saved,</b> <em>and filed in Music because it is audio.</em>',anim:true,
  f(x,t){const W=512;base(x,W,300,C.audio);
   rr(x,24,30,150,150,18);x.save();x.clip();const g=x.createLinearGradient(24,30,174,180);g.addColorStop(0,'#0f3d33');g.addColorStop(1,'#071512');x.fillStyle=g;x.fillRect(24,30,150,150);
   for(let i=8;i>0;i--){x.strokeStyle=`rgba(95,211,154,${.12+i*.06})`;x.lineWidth=2;x.beginPath();x.arc(99,105,i*9+Math.sin(t*1.5+i)*2,0,7);x.stroke()}
   x.fillStyle='#5fd39a';x.beginPath();x.arc(99,105,6,0,7);x.fill();x.restore();
   x.fillStyle='#F2F2F0';x.font='600 30px Geist';x.fillText('Late set (live)',196,72);x.fillStyle='#8f8f8a';x.font='500 21px "Geist Mono"';x.fillText('Night Bus · 58:40',196,104);
   const n=36,p=.38+((t*.01)%.4);for(let i=0;i<n;i++){const h=10+Math.abs(Math.sin(i*1.7+t*3*(i<n*p?1:0))*34+Math.sin(i*.43)*16);x.fillStyle=i<n*p?C.audio:'#3a3a3a';rr(x,196+i*8.4,148-h/2,5,h,2.5);x.fill()}
   x.fillStyle='#8f8f8a';x.font='500 19px "Geist Mono"';x.fillText('Audio · m4a',26,232);x.fillText('22:14',W-90,232);
   x.fillStyle='#ffffff18';x.fillRect(26,256,W-52,4);x.fillStyle=C.audio;x.fillRect(26,256,(W-52)*p,4);x.restore()}},
 list:{w:512,h:450,c:C.list,kind:'playlist',mb:612,say:'<b>All 12 videos queued.</b> <em>Three download at a time.</em>',
  f(x){const W=512;base(x,W,450,C.list);
   const covers=[['#7b62c4','#241b40'],['#c45f9a','#2a1028'],['#4f7be0','#121c3a'],['#3fb59c','#0c2a25']];
   covers.forEach(([a,b],i)=>{const cx=26+(i%2)*236,cy=26+(i/2|0)*134;rr(x,cx,cy,224,124,14);x.save();x.clip();const g=x.createLinearGradient(cx,cy,cx+224,cy+124);g.addColorStop(0,a);g.addColorStop(1,b);x.fillStyle=g;x.fillRect(cx,cy,224,124);
    x.strokeStyle='#ffffff55';x.lineWidth=3;x.beginPath();for(let k=0;k<=56;k++){const u=k/56;x.lineTo(cx+u*224,cy+70+Math.sin(u*Math.PI*(2+i))*24*(i%2?1:-1))}x.stroke();
    x.fillStyle='#000a';rr(x,cx+174,cy+92,40,24,6);x.fill();x.fillStyle='#fff';x.font='500 16px "Geist Mono"';x.fillText(['8:02','11:40','6:15','9:58'][i],cx+178,cy+109);x.restore()});
   x.fillStyle='#000c';rr(x,W-98,256,72,32,9);x.fill();x.fillStyle='#fff';x.font='600 20px "Geist Mono"';x.fillText('+8',W-78,279);
   label(x,W,350,'Synth basics','Playlist · 12 videos');x.fillStyle='#8f8f8a';x.font='400 21px Geist';x.fillText('A course in twelve short parts',26,420);x.restore()}},
};

window.THUMBS={DRAW,C,rr};
})();
