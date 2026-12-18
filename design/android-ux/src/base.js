/* Shared helpers for the Stash design pages. */
const $=(s,r=document)=>r.querySelector(s),$$=(s,r=document)=>[...r.querySelectorAll(s)];
const E='cubic-bezier(.2,.8,.2,1)';
const RM=matchMedia('(prefers-reduced-motion: reduce)').matches;
/* animate, or jump straight to the end state when reduced motion is on */
function an(el,kf,o){if(!el)return {finished:Promise.resolve(),cancel(){}};if(RM)o={...o,duration:1,delay:0};return el.animate(kf,o)}
const sv=(p,w=20,sw=1.8)=>`<svg width="${w}" height="${w}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="${sw}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${p}</svg>`;
const IC={
 t1:sv('<path d="M12 4v11M7 10.5l5 5 5-5M5 19.5h14"/>'),
 t2:sv('<path d="M5 7h14M5 12h14M5 17h9"/>'),
 t3:sv('<rect x="4" y="4" width="7" height="7" rx="2"/><rect x="13" y="4" width="7" height="7" rx="2"/><rect x="4" y="13" width="7" height="7" rx="2"/><rect x="13" y="13" width="7" height="7" rx="2"/>'),
 t4:sv('<path d="M18.92 10.40 L21.48 10.50 L21.48 13.50 L18.92 13.60 L18.02 15.76 L19.77 17.64 L17.64 19.77 L15.76 18.02 L13.60 18.92 L13.50 21.48 L10.50 21.48 L10.40 18.92 L8.24 18.02 L6.36 19.77 L4.23 17.64 L5.98 15.76 L5.08 13.60 L2.52 13.50 L2.52 10.50 L5.08 10.40 L5.98 8.24 L4.23 6.36 L6.36 4.23 L8.24 5.98 L10.40 5.08 L10.50 2.52 L13.50 2.52 L13.60 5.08 L15.76 5.98 L17.64 4.23 L19.77 6.36 L18.02 8.24Z"/><circle cx="12" cy="12" r="2.8"/>'),
 back:sv('<path d="M14.5 5 8 12l6.5 7"/>',22,2),
 more:sv('<circle cx="5.5" cy="12" r="1.3" fill="currentColor"/><circle cx="12" cy="12" r="1.3" fill="currentColor"/><circle cx="18.5" cy="12" r="1.3" fill="currentColor"/>'),
 bolt:sv('<path d="M13 3 5 13.5h6L10 21l8-10.5h-6z" fill="currentColor" stroke="none"/>',16),
 pause:sv('<path d="M8 5.5v13M16 5.5v13"/>',20,2.4),
 play:sv('<path d="M7.5 5.5v13l11-6.5z" fill="currentColor"/>',20,1.6),
 retry:sv('<path d="M4.5 12a7.5 7.5 0 1 0 2.2-5.3"/><path d="M4.5 4.5v4h4"/>',20,2),
 x:sv('<path d="M6.5 6.5l11 11M17.5 6.5l-11 11"/>',20,2),
 check:sv('<path d="M5 12.5l4.5 4.5L19 7.5"/>',20,2.4),
 alert:sv('<path d="M12 4 2.8 19.5h18.4z"/><path d="M12 10v4.5"/><circle cx="12" cy="17" r=".6" fill="currentColor"/>',18,1.8),
 wifi:sv('<path d="M3 9a13 13 0 0 1 18 0M6 12.5a8.5 8.5 0 0 1 12 0M9 16a4 4 0 0 1 6 0"/><circle cx="12" cy="19" r=".8" fill="currentColor"/>',18,1.8),
 music:sv('<path d="M9 17V6l10-2v11"/><circle cx="7" cy="17" r="2.5"/><circle cx="17" cy="15" r="2.5"/>',18),
 list:sv('<path d="M4 6h11M4 11h11M4 16h7"/><path d="M16 14v6l5-3z" fill="currentColor"/>',18),
 rec:'<svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true"><circle cx="6" cy="6" r="4" fill="currentColor"/></svg>',
 open:sv('<path d="M14 5h5v5M19 5l-8 8M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4"/>',18),
 share:sv('<circle cx="6" cy="12" r="2.5"/><circle cx="17" cy="6" r="2.5"/><circle cx="17" cy="18" r="2.5"/><path d="m8.2 10.8 6.6-3.6M8.2 13.2l6.6 3.6"/>',18),
 copy:sv('<rect x="8" y="8" width="12" height="12" rx="3"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/>',18),
 search:sv('<circle cx="11" cy="11" r="6"/><path d="m15.5 15.5 3.5 3.5"/>'),
 org:sv('<path d="M4 8h9M17 8h3M4 16h3M11 16h9"/><circle cx="15" cy="8" r="2"/><circle cx="9" cy="16" r="2"/>'),
 plus:sv('<path d="M12 5.5v13M5.5 12h13"/>',18,2),
 stop:sv('<rect x="6.5" y="6.5" width="11" height="11" rx="2.5" fill="currentColor" stroke="none"/>',18),
 folder:sv('<path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v7.5a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>',18)
};
/* Original stand-in art: layered gradients picked from a seed. Not real thumbnails. */
const PAL=[['#ff6b4a','#7a1f3d','#ffd166'],['#3a7bd5','#0b1f3a','#9be7ff'],['#2fd6a0','#0f3b3a','#e8ff8a'],['#c66bff','#2b0f45','#ff9ad5'],['#ffb347','#3d1f0b','#fff0b3'],['#5ee7df','#16324f','#b490ca'],['#ff5e62','#1c1c3c','#ff9966'],['#8bc34a','#1b2e12','#ffeb3b']];
function art(seed){const p=PAL[seed%PAL.length],a=(seed*47)%360,x=20+(seed*37)%60,y=20+(seed*53)%60;
 return `radial-gradient(circle at ${x}% ${y}%,${p[2]} 0 9%,transparent 30%),radial-gradient(ellipse at ${100-x}% ${100-y}%,${p[0]}cc,transparent 60%),linear-gradient(${a}deg,${p[0]},${p[1]})`}
function snack(ph,t,act){const s=$('.snk',ph);if(!s)return;s.innerHTML=`<span>${t}</span>${act?`<button>${act[0]}</button>`:''}`;if(act)$('button',s).onclick=()=>{s.classList.remove('on');act[1]()};s.classList.add('on');clearTimeout(s._t);s._t=setTimeout(()=>s.classList.remove('on'),act?4200:2400)}
function tabsHTML(on,q=0,v=0){return `<nav class="tabs" aria-label="Tabs">${[['t1','Stash'],['t2','Queue'],['t3','Vault'],['t4','Settings']].map(([k,n],i)=>`<button class="${i==on?'on':''}" aria-label="${n}">${IC[k]}${i==1&&q?`<em>${q}</em>`:''}${i==2&&v?`<em class="lib">${v}</em>`:''}</button>`).join('')}</nav>`}
function seg(el,cb){$$('button',el).forEach(b=>b.onclick=()=>{$$('button',el).forEach(x=>x.classList.toggle('on',x==b));cb(b.dataset.k)})}
