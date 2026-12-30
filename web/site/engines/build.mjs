// Bundles the drawing engines so the page and the hero frame share one copy of three.js.
// Every file is named by its content, so browsers can keep it for good. Runs before `next dev` and `next build`.
import { build, transform } from "esbuild";
import { mkdir, readFile, rm, writeFile } from "node:fs/promises";

const here = new URL("./", import.meta.url), site = new URL("../", here);
const read = (f) => readFile(new URL(f, site), "utf8");
const min = async (code, loader) => (await transform(code, { loader, minify: true })).code.trim();
await rm(new URL("public/engine", site), { recursive: true, force: true });

const { metafile } = await build({
  absWorkingDir: decodeURIComponent(site.pathname),
  entryPoints: ["page", "thread", "wall", "folder", "hero"].map((n) => `engines/${n}.js`),
  outdir: "public/engine",
  entryNames: "[name]-[hash]",
  chunkNames: "[name]-[hash]",
  bundle: true, splitting: true, format: "esm", minify: true, target: "es2022", metafile: true, legalComments: "eof",
});
const url = (f) => "/" + f.replace("public/", "");
const urls = {};
for (const [file, o] of Object.entries(metafile.outputs)) {
  if (!o.entryPoint) continue;
  const name = o.entryPoint.match(/(\w+)\.js$/)[1];
  urls[name] = [url(file), ...o.imports.map((i) => url(i.path))]; // the entry, then what it needs
}
await writeFile(new URL("app/engines.json", site), JSON.stringify(urls, null, 2) + "\n");

let html = await read("engines/hero.html");
const put = (from, to) => {
  if (html.split(from).length !== 2) throw new Error(`hero.html: expected one ${from}`);
  html = html.replace(from, () => to);
};
put('<link rel="stylesheet" href="/base.css">', `<style>${await min(await read("app/base.css"), "css")}</style>`);
put('<script src="/scripts/base.js"></script>', `<script>${await min(await read("engines/base.js"), "js")}</script>`);
put("<!-- engine -->", urls.hero.map((u) => `<link rel="modulepreload" href="${u}">`).join(""));
put('src="hero.js"', `src="${urls.hero[0]}"`);
const css = html.match(/<style>\n([\s\S]*?)<\/style>/)[1];
html = html.replace(css, () => css.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\n+/g, "\n"));
await mkdir(new URL("public/hero", site), { recursive: true });
await writeFile(new URL("public/hero/index.html", site), html);
