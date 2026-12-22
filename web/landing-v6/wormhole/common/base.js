/* stash landing pages: shared facts and small helpers. Facts come from the repo (README, docs/BUILD-REQUIREMENTS.md,
   docs/CLI-SCREENS.md, docs/RULES.md) and the 2026-12-20 private test builds. Each page draws them in its own way. */
(function(){
const S={};
S.RM=matchMedia('(prefers-reduced-motion: reduce)').matches;
S.ARW=[[2,0],[2,1],[2,2],[0,3],[2,3],[4,3],[1,4],[2,4],[3,4],[2,5]];
S.markSVG=(fill='#9FF0E4',r=1.75)=>`<svg viewBox="0 0 22 26" aria-hidden="true" focusable="false">${S.ARW.map(([c,y])=>`<circle cx="${3+c*4}" cy="${3+y*4}" r="${r}" fill="${fill}"/>`).join('')}</svg>`;
// what you can install today (private test builds, 0.2.0)
S.BUILDS=[
 {id:'android',name:'Android',what:'The app for phones and tablets',file:'APK',size:'24 MB'},
 {id:'linux',name:'Linux desktop',what:'A native app for your computer',file:'tar.gz',size:'13.3 MB'},
 {id:'cli-linux',name:'Command line, Linux',what:'The download command, and download serve for your other devices',file:'binary',size:'8.5 MB'},
 {id:'cli-win',name:'Command line, Windows',what:'The download command, and download serve for your other devices',file:'.exe',size:'7.5 MB'},
 {id:'ext',name:'Browser extension',what:'Chromium and Firefox. Sends links to a computer running download serve',file:'zip',size:'0.2 MB'},
 {id:'ios',name:'iPhone Shortcut',what:'Share a link on an iPhone and your computer saves it',file:'Shortcut',size:''}];
S.device=()=>{const u=navigator.userAgent;
 if(/Android/i.test(u))return{build:'android',label:'Android'};
 if(/iPhone|iPad|iPod/i.test(u))return{build:'ios',label:'iPhone',note:'There is no iPhone app. The Shortcut sends links to your own computer, which saves them.'};
 if(/Windows/i.test(u))return{build:'cli-win',label:'Windows',note:'On Windows, stash is the command line for now.'};
 if(/Mac OS X|Macintosh/i.test(u))return{build:null,label:'Mac',note:'There is no Mac build yet. The Android app and the Linux and Windows builds are ready to try.'};
 if(/Linux|X11|CrOS/i.test(u))return{build:'linux',label:'Linux'};
 return{build:'android',label:'Android'}};
S.ctaLabel=()=>{const d=S.device();const b=S.BUILDS.find(x=>x.id===d.build);return b?`Get stash for ${d.label}`:'Get stash'};
S.ctaSize=()=>{const d=S.device();const b=S.BUILDS.find(x=>x.id===d.build);return b&&b.size?b.size:''};
// placeholders until the first public release
S.notLive='Downloads open with the first public release.';
S.toast=(msg)=>{let t=document.getElementById('stash-toast');if(!t){t=document.createElement('div');t.id='stash-toast';t.setAttribute('role','status');t.setAttribute('aria-live','polite');document.body.appendChild(t)}
 t.textContent=msg||S.notLive;t.classList.add('on');clearTimeout(t._t);t._t=setTimeout(()=>t.classList.remove('on'),2600)};
S.wireGets=()=>document.querySelectorAll('[data-get]').forEach(b=>b.addEventListener('click',e=>{e.preventDefault();S.toast()}));
S.WAYS=[
 {id:'share',name:'Share',line:'Tap Share in any app and pick stash.',where:'Android'},
 {id:'paste',name:'Paste',line:'Paste a link into stash and it starts.',where:'Android, desktop, web'},
 {id:'term',name:'Terminal',line:'download "link" as music',where:'Linux, Windows',code:true},
 {id:'ext',name:'Browser',line:'Right-click a page, a video or a link and send it to stash.',where:'Chromium, Firefox'},
 {id:'ios',name:'iPhone',line:'Share to the stash Shortcut; your computer does the saving.',where:'iPhone + computer'}];
S.SITES=['YouTube','Instagram','Reddit','X','TikTok','Vimeo','SoundCloud','Bandcamp','Twitch','Bluesky','Tumblr','Pinterest','Imgur','Giphy','Dailymotion','Mixcloud','TED','Internet Archive','Apple Podcasts','Bilibili'];
S.RULES=[
 {src:'youtu.be/…',type:'video',folder:'YouTube',why:'named YouTube, so it takes youtube.com'},
 {src:'music.youtube.com/…',type:'audio',folder:'YouTube / Podcasts',why:'the deeper folder that takes audio wins'},
 {src:'instagr.am/…',type:'photo',folder:'Instagram',why:'short links count as the full site'},
 {src:'any site',type:'audio',folder:'Music',why:'named Music, so it takes audio from anywhere'}];
S.FAQ=[
 ['Do I need an account?','No. There is no stash server and no account. The work happens on your own device.'],
 ['Which sites work?','More than a hundred, from YouTube, Instagram, Reddit and X to podcasts and Bandcamp. In a terminal, download sites lists what each one supports.'],
 ['Where do the files go?','Into your Vault, a set of folders under Downloads/Stash. A folder named after a site or a kind of file fills itself.'],
 ['Is there an iPhone app?','No. An iPhone Shortcut sends the link to your own computer running download serve, and the computer saves the file. The Shortcut is still being tested.'],
 ['Is it ready?','Not quite. These are private test builds. The download links open with the first public release.'],
 ['What about a Mac?','There is no Mac build yet.']];
// why it exists: from the owner's own telling, 22 Dec 2026
S.WHY={title:'Every site had its own way. Now there\'s one.',
 short:'Saving one thing shouldn\'t start with a search.',
 wants:['A green screen clip for an edit.','A song you\'re free to use.','A meme for the group chat.'],
 pain:'Each one meant finding a different downloader: one for YouTube, another for X, another for Pinterest. The files ended up wherever they ended up.',
 turn:'stash is one place for every link. Share it on your phone, or hand it to the command line on your computer, and it works out the rest and files it where you will find it.',
 light:'It is written in Rust, so it stays light: about 12 MB of memory to read a link in our tests. And it shows you what it is doing while it works.'};
// pause work when a thing is off screen or the tab is hidden
S.whenVisible=(el,start,stop)=>{let vis=false;const io=new IntersectionObserver(es=>{es.forEach(e=>{const v=e.isIntersecting&&!document.hidden;if(v!==vis){vis=v;v?start():stop()}})},{threshold:0});io.observe(el);
 document.addEventListener('visibilitychange',()=>{const r=el.getBoundingClientRect();const on=!document.hidden&&r.bottom>0&&r.top<innerHeight;if(on!==vis){vis=on;on?start():stop()}})};
S.reveal=(sel='[data-reveal]')=>{const els=document.querySelectorAll(sel);if(S.RM||!('IntersectionObserver'in window)){els.forEach(e=>e.classList.add('in'));return}
 const io=new IntersectionObserver(es=>es.forEach(e=>{if(e.isIntersecting){e.target.classList.add('in');io.unobserve(e.target)}}),{rootMargin:'0px 0px -12% 0px'});els.forEach(e=>io.observe(e))};
S.webgl=()=>{try{const c=document.createElement('canvas');return!!(c.getContext('webgl2')||c.getContext('webgl'))}catch(e){return false}};
window.STASH=S;
})();
// put the four vertex squares in every .cell
STASH.vertices=(root=document)=>root.querySelectorAll('.cell').forEach(c=>{if(c.querySelector(':scope>.v'))return;['tl','tr','bl','br'].forEach(k=>{const v=document.createElement('i');v.className='v '+k;v.setAttribute('aria-hidden','true');c.prepend(v)})});
