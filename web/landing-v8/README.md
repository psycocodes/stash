# Landing v8: three refined pages from the Dec 23 grades

Private previews, not deployed. Each folder is a self-contained page (fonts bundled, OFL licences in fonts/LICENSES.txt).

- `arrow/`: One arrow (was "Arrow through the pile"). The Pile's information layout and reading order, One thread's calm colours and story.
  The real stash mark (10 squares) in 3D is the needle: it sews a red thread down a shelf of empty site folders
  (each row it passes fills with files), the three ways in, the hold-to-stash demo and the posts, and docks into
  the download button as its icon. No falling heap: only the Pile's layout was kept.

Source for each bundled `app.js` is in `src/`. Build (three from npm):

    npx esbuild src/arrow.js --bundle --minify --format=esm --target=es2020 --outfile=arrow/app.js
