// Builds the self-contained design pages: inlines src/base.css and src/base.js into each page.
// Usage: node build.mjs  ->  out/queue.html, out/vault.html, out/detail.html
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
const here=new URL('.',import.meta.url),rd=p=>readFileSync(new URL(p,here),'utf8');
const css=rd('src/base.css'),js=rd('src/base.js');
mkdirSync(new URL('out/',here),{recursive:true});
for(const n of ['queue','vault','detail','loader']){
  const html=rd(`src/${n}.html`).replace('/*@base.css*/',()=>css).replace('//@base.js',()=>js);
  writeFileSync(new URL(`out/${n}.html`,here),html);
  console.log(`out/${n}.html`,html.length,'bytes');
}
