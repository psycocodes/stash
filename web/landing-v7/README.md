# Landing v7: two final pages

- `portal/` "The internet forgets": a dark horizon with a square opening of light. Things from the web drift down; what stash keeps falls in, the rest burns away. Cites Pew Research Center, "When Online Content Disappears" (May 2024).
- `object/` "One place": a glossy black folder on a light hairline grid; things from every site orbit it and fly in. Drag to turn.

Each folder is self-contained (open `index.html` from a static server). `app.js` is a bundle of `src/*.js` with three.js 0.188 (MIT):

    npx esbuild src/portal.js --bundle --minify --format=esm --target=es2020 --outfile=portal/app.js
    npx esbuild src/object.js --bundle --minify --format=esm --target=es2020 --outfile=object/app.js

Fonts are OFL (licences in each `fonts/`). Pictures are made by code. Launch blockers are the same as in ../landing-v6/LAUNCH-TODO.md.

- `pile/` "The pile": every site's download button falls into a heap (matter-js, MIT, drag to throw on a computer), then stash sorts the heap into files on shelves by site. Optional sound, off until asked. A "try a link" box guesses the folder from an address.

    npx esbuild src/pile.js --bundle --minify --format=esm --target=es2020 --outfile=pile/app.js

- `thread/` "One thread": a needle sews one red thread through everything you keep, down the whole page: over each thing and back under it, tangled through the old downloaders, stitched through the Vault, knotted at the download button. Pull the thread and let go; optional plucked-string sound. Plain JS, no build step.
