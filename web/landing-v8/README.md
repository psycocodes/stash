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
