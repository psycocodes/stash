# Landing v8: three refined pages from the Dec 23 grades

Private previews, not deployed. Each folder is a self-contained page (fonts bundled, OFL licences in fonts/LICENSES.txt).

- `arrow/`: One arrow (was "Arrow through the pile"). The Pile's information layout and reading order, One thread's calm colours and story.
  The real stash mark (10 squares) in 3D is the needle: it sews a red thread down a shelf of empty site folders
  (each row it passes fills with files), the three ways in, the hold-to-stash demo and the posts, and docks into
  the download button as its icon. No falling heap: only the Pile's layout was kept.

Source for each bundled `app.js` is in `src/`. Build (three from npm):

    npx esbuild src/arrow.js --bundle --minify --format=esm --target=es2020 --outfile=arrow/app.js
- `oneplace/`: One place, threaded. One place's big type and glossy black folder with calmer 3D (no drag, no orbit):
  six red threads, one per site, reach in from the edges of the screen and draw files into the folder. A red thread
  also weaves behind the giant "stash" at the end. Build: `npx esbuild src/oneplace.js --bundle --minify --format=esm --target=es2020 --outfile=oneplace/app.js`
- `techy/`: Clean and techy. Globe's hairline grid and layout without the globe. Opens with a two-second full-screen
  flight through a dotted tunnel (from the Dec 18 Tunnel page, without its end morph) that settles into the hero panel;
  no long scroll. Blocky progress bars in the Into the Vault log; halftone mark at the end.
  Build: `npx esbuild src/techy.js --bundle --minify --format=esm --target=es2020 --outfile=techy/app.js`

## Dark iterations of One arrow (Dec 22)

- `pillows/` Through the pillows (dark A): a short film opens the page by itself. The 3D arrow starts close up, whips round, and threads a red line through five coloured pillows (one per site); each leaves a saved thing on the thread. It comes straight at the viewer, then the camera pulls back to rest. Replay button. Below the hero, One arrow's sections in the dark.
- `film/` The long shot (dark B): one scroll-driven camera move, pinned for about six screens. Close up on the arrow, pull back to a row of six separate downloader sites, a whip round, the arrow goes through each one (it leaves its own shape in them), the scene becomes a thin-line drawing with boxes at the corners, then the arrow turns and fills the screen. Without motion, a still of the drawing and the words in order.
- Shared source: `src/cine.js` (3D parts), `src/lower.js` (the page below the hero), `src/pillows.js`, `src/film.js`.
- `onething/` One thread, one place: One thread's story (the 3D arrow sews a red thread through the things you keep, the old downloader sites, the ways in and the Vault) told in One place's Archivo type and hairline rails. The glossy black 3D folder appears three times: it takes in what the opening thread brings, fans its tabs in the Vault, and at the end shuts on the arrow, which becomes the logo on its front. Source `src/onething.js`; the thread is `src/lower.js` in its light theme.

## Clean and techy, two more (Dec 23)
- techy2/ "steer it": Globe grid, Mona Sans type, a tunnel you steer with mouse, touch or arrow keys; hold to speed up, click a link to stash it. Steers itself if left alone.
- techy3/ "the arrow leads": dark opening where the stash arrow, drawn in white lines, turns and flies into the tunnel past links lying along its walls; the page turns light and the solid arrow leads a red thread down the whole page to the last Get stash button. Archivo and Azeret Mono, red accent.
- Sources in src/ (techy2.js, techy3.js; lower.js now has S.AUTO.ready and S.THREAD_FRONT).
- techy4/ "the arrow leads, dark": dark all the way; the white-line arrow drops into a lane down one side of the tunnel with a third-person chase camera; links travel one way down a spiral on the walls toward the vault, with short red trails. The thread starts where the arrow ends up and the arrow lands as the icon of the last Get stash button. lower.js: at the bottom of the page the thread now finishes (it could stop short of a button placed low on the page).
- techy5/ "the arrow goes in": first page only. White, inked opening (arrow drawn in ink lines with comic speed lines) at the mouth of a tunnel, per the user's perspective sketch. Scrolling the pinned hero sends the arrow along an arc into the far end; the tunnel bends with light trails (motion inspired by the Hyperspeed background, no code reused); ink floods the screen and it turns black; the arrow comes back as the stash mark with the CTA. All camera numbers are in CAM at the top of src/techy5.js.
