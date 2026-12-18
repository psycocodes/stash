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
 t4:sv('<path d="M4 8h9M17 8h3M4 16h3M11 16h9"/><circle cx="15" cy="8" r="2"/><circle cx="9" cy="16" r="2"/>'),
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
/* status bar, as on the share sheet's final screens */
const SB='<div class="sb"><span>9:41</span><span>5G · 87%</span></div>';
/* site marks used on the card's tab */
const SRC={
 'youtube.com':'<svg width="18" height="14" viewBox="0 0 18 14" aria-hidden="true"><rect width="18" height="14" rx="4" fill="#E5322D"/><path d="M7 4l5 3-5 3z" fill="#fff"/></svg>',
 'instagram.com':'<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true"><defs><linearGradient id="igg" x1="0" y1="1" x2="1" y2="0"><stop offset="0" stop-color="#F9A43A"/><stop offset=".5" stop-color="#E1306C"/><stop offset="1" stop-color="#7B3FE4"/></linearGradient></defs><rect width="16" height="16" rx="4.5" fill="url(#igg)"/><rect x="3.5" y="3.5" width="9" height="9" rx="3" fill="none" stroke="#fff" stroke-width="1.4"/><circle cx="8" cy="8" r="2.1" fill="none" stroke="#fff" stroke-width="1.4"/></svg>',
 'x.com':'<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true"><rect width="16" height="16" rx="4.5" fill="#F2F2F0"/><path d="M4.5 4l7 8M11.5 4l-7 8" stroke="#0a0a0a" stroke-width="1.6" stroke-linecap="round"/></svg>',
 'soundcloud.com':'<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true"><rect width="16" height="16" rx="4.5" fill="#FF7A1A"/><path d="M3.5 10.5v-2M5.5 10.5v-3.5M7.5 10.5V6M9.5 10.5V5.5c2 0 3 1.2 3 2.6 0 1.4-1 2.4-2.4 2.4" stroke="#fff" stroke-width="1.3" stroke-linecap="round" fill="none"/></svg>',
 link:'<svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true"><path d="M6.5 9.5l3-3M7 4.5l1-1a2.8 2.8 0 014 4l-1 1M9 11.5l-1 1a2.8 2.8 0 01-4-4l1-1" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>'};
const srcIcon=s=>SRC[s]||SRC.link;
/* the card's tab shape: the same path as the share sheet */
function flap(W,tw){const x1=tw-46,x2=tw;return `<svg class="flap" width="${W}" height="50" viewBox="0 0 ${W} 50" aria-hidden="true"><path d="M0 50V18Q0 0 18 0H${x1}C${x1+28} 0 ${x2-28} 26 ${x2} 26H${W-20}Q${W} 26 ${W} 46V50Z"/></svg>`}
/* first guess from the text length, then measured in a real browser */
function flapGuess(W,chan,meta){const c=Math.max(chan.length*8.6+26,String(meta).replace(/<[^>]+>/g,'').length*7.1);return flap(W,Math.round(Math.min(W-40,16+c+14+46)))}
function fitFlaps(root){$$('.sc .body',root).forEach(b=>{const W=b.clientWidth,tx=$('.tabt',b),f=$('.flap',b);if(!W||!tx||!f)return;
 f.outerHTML=flap(W,Math.min(W-40,Math.ceil(tx.offsetLeft+tx.offsetWidth)+14+46))})}
/* the folder-tab card. o: {a, th, w, stat:{l,n,u,live}, tags, site, chan, meta, title, extra, inTh, cls, attrs} */
function sc(o){const W=o.w||328;const st=o.stat?`<div class="stat">${o.stat.l?`<span class="l">${o.stat.l}</span>`:''}<span class="n">${o.stat.live?'<span class="live"></span>':''}<span class="nv">${o.stat.n}</span>${o.stat.u?`<span class="u">${o.stat.u}</span>`:''}</span></div>`:'';
 return `<div class="sc ${o.cls||''}" style="--a:${o.a};--th:${o.th||170}px;${o.style||''}" ${o.attrs||''}><div class="th"><div class="bg"></div><div class="glass"></div><span class="si">Stand-in</span>${o.tags?`<div class="tagl">${o.tags}</div>`:''}${st}${o.inTh||''}</div><div class="body">${flapGuess(W,o.chan,o.meta)}<div class="tabt"><b>${srcIcon(o.site)}<span>${o.chan}</span></b><small>${o.meta}</small></div><div class="title">${o.title}</div>${o.extra||''}</div></div>`}
/* bottom sheet helper */
function sheetOpen(ph,html){const s=$('.sheet',ph),sm=$('.scrim',ph);s.innerHTML=`<div class="grab"><i></i></div>${html}`;sm.classList.add('on');s.classList.add('on');const close=()=>{sm.classList.remove('on');s.classList.remove('on')};sm.onclick=close;return {s,close}}
