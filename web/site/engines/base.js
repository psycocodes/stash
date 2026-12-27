/* Helpers the hero and folder bundles share. The page's own words are in app/facts.ts. */
(function(){
const S={};
S.RM=matchMedia('(prefers-reduced-motion: reduce)').matches;
S.ARW=[[2,0],[2,1],[2,2],[0,3],[2,3],[4,3],[1,4],[2,4],[3,4],[2,5]];
S.device=()=>{const u=navigator.userAgent;
 if(/Android/i.test(u))return{build:'android',label:'Android'};
 if(/iPhone|iPad|iPod/i.test(u))return{build:'ios',label:'iPhone',note:'There is no iPhone app. The Shortcut sends links to your own computer, which saves them.'};
 if(/Windows/i.test(u))return{build:'cli-win',label:'Windows',note:'On Windows, stash is the command line for now.'};
 if(/Mac OS X|Macintosh/i.test(u))return{build:null,label:'Mac',note:'There is no Mac build yet. The Android app and the Linux and Windows builds are ready to try.'};
 if(/Linux|X11|CrOS/i.test(u))return{build:'linux',label:'Linux'};
 return{build:'android',label:'Android'}};
S.ctaLabel=()=>{const d=S.device();return d.build?`Get stash for ${d.label}`:'Get stash'};
// placeholders until the first public release
S.notLive='Downloads open with the first public release.';
S.toast=()=>{let t=document.getElementById('stash-toast');if(!t){t=document.createElement('div');t.id='stash-toast';t.setAttribute('role','status');t.setAttribute('aria-live','polite');document.body.appendChild(t)}
 t.textContent=S.notLive;t.classList.add('on');clearTimeout(t._t);t._t=setTimeout(()=>t.classList.remove('on'),2600)};
S.wireGets=()=>document.querySelectorAll('[data-get]').forEach(b=>b.addEventListener('click',e=>{e.preventDefault();S.toast()}));
// pause work when a thing is off screen or the tab is hidden
S.whenVisible=(el,start,stop)=>{let vis=false;const io=new IntersectionObserver(es=>{es.forEach(e=>{const v=e.isIntersecting&&!document.hidden;if(v!==vis){vis=v;v?start():stop()}})},{threshold:0});io.observe(el);
 document.addEventListener('visibilitychange',()=>{const r=el.getBoundingClientRect();const on=!document.hidden&&r.bottom>0&&r.top<innerHeight;if(on!==vis){vis=on;on?start():stop()}})};
window.STASH=S;
})();
