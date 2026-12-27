// What the page says about stash. Comes from the repo (README, docs/) and the 2026-12-20 private test builds.
export const WHY = {
  short: "Saving one thing shouldn't start with a search.",
  wants: ["A green screen clip for an edit.", "A song you're free to use.", "A meme for the group chat."],
  pain: "Each one meant finding a different downloader: one for YouTube, another for X, another for Pinterest. The files ended up wherever they ended up.",
  turn: "stash is one place for every link. Share it on your phone, or hand it to the command line on your computer, and it works out the rest and files it where you will find it.",
};

export const WAYS = [
  { name: "Share", line: "Tap Share in any app and pick stash.", where: "Android" },
  { name: "Paste", line: "Paste a link into stash and it starts.", where: "Android, desktop, web" },
  { name: "Terminal", line: 'download "link" as music', where: "Linux, Windows", code: true },
  { name: "Browser", line: "Right-click a page, a video or a link and send it to stash.", where: "Chromium, Firefox" },
  { name: "iPhone", line: "Share to the stash Shortcut; your computer does the saving.", where: "iPhone + computer" },
];

export const RULES = [
  { src: "youtu.be/…", type: "video", folder: "YouTube" },
  { src: "music.youtube.com/…", type: "audio", folder: "YouTube / Podcasts" },
  { src: "instagr.am/…", type: "photo", folder: "Instagram" },
  { src: "any site", type: "audio", folder: "Music" },
];

export const BUILDS = [
  { id: "android", name: "Android", what: "The app for phones and tablets", file: "APK", size: "24 MB" },
  { id: "linux", name: "Linux desktop", what: "A native app for your computer", file: "tar.gz", size: "13.3 MB" },
  { id: "cli-linux", name: "Command line, Linux", what: "The download command, and download serve for your other devices", file: "binary", size: "8.5 MB" },
  { id: "cli-win", name: "Command line, Windows", what: "The download command, and download serve for your other devices", file: ".exe", size: "7.5 MB" },
  { id: "ext", name: "Browser extension", what: "Chromium and Firefox. Sends links to a computer running download serve", file: "zip", size: "0.2 MB" },
  { id: "ios", name: "iPhone Shortcut", what: "Share a link on an iPhone and your computer saves it", file: "Shortcut", size: "" },
];

export const FAQ = [
  ["Do I need an account?", "No. There is no stash server and no account. The work happens on your own device."],
  ["Which sites work?", "More than a hundred, from YouTube, Instagram, Reddit and X to podcasts and Bandcamp. In a terminal, download sites lists what each one supports."],
  ["Where do the files go?", "Into your Vault, a set of folders under Downloads/Stash. A folder named after a site or a kind of file fills itself."],
  ["Is there an iPhone app?", "No. An iPhone Shortcut sends the link to your own computer running download serve, and the computer saves the file. The Shortcut is still being tested."],
  ["Is it ready?", "Not quite. These are private test builds. The download links open with the first public release."],
  ["What about a Mac?", "There is no Mac build yet."],
];
