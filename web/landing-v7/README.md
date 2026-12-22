# Landing v7: two final pages

- `portal/` "The internet forgets": a dark horizon with a square opening of light. Things from the web drift down; what stash keeps falls in, the rest burns away. Cites Pew Research Center, "When Online Content Disappears" (May 2024).
- `object/` "One place": a glossy black folder on a light hairline grid; things from every site orbit it and fly in. Drag to turn.

Each folder is self-contained (open `index.html` from a static server). `app.js` is a bundle of `src/*.js` with three.js 0.188 (MIT):

    npx esbuild src/portal.js --bundle --minify --format=esm --target=es2020 --outfile=portal/app.js
    npx esbuild src/object.js --bundle --minify --format=esm --target=es2020 --outfile=object/app.js

Fonts are OFL (licences in each `fonts/`). Pictures are made by code. Launch blockers are the same as in ../landing-v6/LAUNCH-TODO.md.
