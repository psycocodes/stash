/* Helpers the hero and folder bundles share. The page's own words are in app/facts.ts. */
(function(){
const S={};
S.RM=matchMedia('(prefers-reduced-motion: reduce)').matches;
S.ARW=[[2,0],[2,1],[2,2],[0,3],[2,3],[4,3],[1,4],[2,4],[3,4],[2,5]];
// build is an id in app/facts.ts
S.device=()=>{const u=navigator.userAgent;
 const [build,label]=/Android/i.test(u)?['android','Android']
 :/iPhone|iPad|iPod/i.test(u)||(/Macintosh/.test(u)&&navigator.maxTouchPoints>1)?['ios','iPhone'] // an iPad says it is a Mac
 :/Windows/i.test(u)?['windows','Windows']:/Macintosh/i.test(u)?['mac','Mac']:/Linux|X11|CrOS/i.test(u)?['linux','Linux']:['android','Android'];
 return{build,label}};
S.ctaLabel=()=>`Get stash for ${S.device().label}`;
// pause work when a thing is off screen or the tab is hidden
S.whenVisible=(el,start,stop)=>{let vis=false;const io=new IntersectionObserver(es=>{es.forEach(e=>{const v=e.isIntersecting&&!document.hidden;if(v!==vis){vis=v;v?start():stop()}})},{threshold:0});io.observe(el);
 document.addEventListener('visibilitychange',()=>{const r=el.getBoundingClientRect();const on=!document.hidden&&r.bottom>0&&r.top<innerHeight;if(on!==vis){vis=on;on?start():stop()}})};
window.STASH=S;
})();
