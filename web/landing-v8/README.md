# Landing v8: three refined pages from the Dec 23 grades

Private previews, not deployed. Each folder is a self-contained page (fonts bundled, OFL licences in fonts/LICENSES.txt).

- `arrow/`: Arrow through the pile. The Pile's layout and reading order, One thread's calm colours and story.
  The real stash mark (10 squares) in 3D is the needle: it sews a red thread through the heap of download
  buttons (each row it passes becomes files on a shelf), the three ways in, the hold-to-stash demo and the posts,
  and docks into the download button as its icon.

Source for each bundled `app.js` is in `src/`. Build (three, matter-js from npm):

    npx esbuild src/arrow.js --bundle --minify --format=esm --target=es2020 --outfile=arrow/app.js
