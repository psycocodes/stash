// What the page says about stash. Comes from the repo (README, docs/) and the 2026-12-20 private test builds.
export const RULES = [
  { src: "youtu.be", folder: "YouTube", img: "ocean" },
  { src: "instagr.am", folder: "Instagram", img: "glass" },
  { src: "pin.it", folder: "Pinterest", img: "forest" },
  { src: "any audio", folder: "Music", img: "aurora" },
];

export const BUILDS = [
  { id: "android", name: "Android", file: "APK", size: "24 MB" },
  { id: "linux", name: "Linux", file: "tar.gz", size: "13.3 MB" },
  { id: "cli-linux", name: "Linux terminal", file: "binary", size: "8.5 MB" },
  { id: "cli-win", name: "Windows terminal", file: ".exe", size: "7.5 MB" },
  { id: "ext", name: "Browser", file: "needs a computer running stash", size: "" },
  { id: "ios", name: "iPhone Shortcut", file: "needs a computer running stash", size: "" },
];

export const FAQ = [
  ["Account?", "None."],
  ["Sites?", "100+"],
  ["Files go?", "Your device."],
  ["iPhone app?", "A Shortcut."],
  ["Mac?", "Not yet."],
  ["Ready?", "In testing."],
];
