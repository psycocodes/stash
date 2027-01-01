// What the page says about stash. Comes from the repo (README, docs/).
// each folder shows three files out of the tunnel: a picture and its title. Reels and pins are square, videos are wide
export const FOLDERS = [
  { name: "YouTube", files: [["/hero/media/yt7", "Me at the zoo"], ["/hero/media/yt26", "Glitter Bomb 1.0"], ["/hero/media/yt23", "Nyan Cat"]] },
  { name: "Instagram", square: true, files: [["/img/vault/reel0", "Red panda"], ["/img/vault/reel1", "Latte art"], ["/img/vault/reel2", "Kickflip"]] },
  { name: "Pinterest", square: true, files: [["/img/vault/pin0", "Sea turtle"], ["/img/vault/pin1", "Lemon cake"], ["/img/vault/pin2", "Amalfi"]] },
  { name: "Music", files: [["/hero/media/yt16", "Despacito"], ["/hero/media/yt20", "Gangnam Style"], ["/hero/media/yt32", "All Star"]] },
];

export const COFFEE = "https://buymeacoffee.com/mohikshit";
export const SOURCE = "https://github.com/psycocodes/stash";
export const ME = [
  { id: "github", name: "GitHub", to: "https://github.com/psycocodes" },
  { id: "linkedin", name: "LinkedIn", to: "https://www.linkedin.com/in/mohikshitghorai" },
  { id: "x", name: "Twitter", to: "https://x.com/mohikshitghorai" },
];

// how a link gets in on each device; id picks the icon
export const WAYS = [
  { id: "android", name: "Android", say: "On Android, *share* it or *paste* it." },
  { id: "linux", name: "Linux", say: "On Linux, *paste* it or *type* it." },
  { id: "windows", name: "Windows", say: "On Windows, *type* it or *click* it." },
  { id: "ext", name: "Browser", say: "In a browser, right *click* it." },
  { id: "ios", name: "iPhone", say: "On iPhone, *hand* it to your computer." },
  { id: "terminal", name: "Terminal", say: "In a terminal, *type* stash and the link." },
];

// files are assets of the newest GitHub release, named by .github/workflows/release.yml. `code` in a step is set as code
export type Build = { id: string; name: string; size?: string; files?: [label: string, file: string][]; steps: string[]; lines?: [label: string, line: string][]; guide?: string; stuck?: [title: string, say: string, steps: string[], more: [label: string, to: string]] };
export const SITE = "https://stash-anything.vercel.app";
export const file = (name: string) => `${SOURCE}/releases/latest/download/${name}`;
const sh = (what: string) => `curl -fsSL ${SITE}/install.sh | sh -s -- ${what}`, ps = (what: string) => `& ([scriptblock]::Create((irm ${SITE}/install.ps1))) ${what}`;
export const BUILDS: Build[] = [
  { id: "android", name: "Android", size: "APK, 23 MB", files: [["Get stash for Android", "stash-android.apk"]], steps: ["Open the file and press *Install*.", "If Android asks, allow your browser to install apps.", "In any app, press Share and pick stash."],
    // Google's wait for apps from unregistered developers, checked 2027-01-01. The same steps are in docs/INSTALL.md
    stuck: ["Blocked, or asked to wait 24 hours?", "Google is adding a 24-hour wait, once per phone, for apps whose developer is not registered with it. stash is not. It reaches more phones during 2027. Your download is fine, so start the wait now and come back tomorrow.", [
      "In *Settings*, *About phone*, tap *Build number* seven times. On Samsung it is under *Software information*.",
      "In *Settings*, *System*, *Developer options*, open *Apps from unverified developers* and turn on *Allow apps from unverified developers*.",
      "Unlock, confirm that nobody is pressing you to do this, and restart the phone when it asks.",
      "Wait 24 hours.",
      "Go back to the same setting and choose seven days or indefinitely. Updates need it on too.",
      "Open the stash file again and press *Install anyway*.",
    ], ["Google\u2019s own guide", "https://support.google.com/android/answer/17588095"]] },
  { id: "windows", name: "Windows", size: "Program, 21 MB", files: [["Get stash for Windows", "stash-desktop-windows-x64.exe"]], steps: ["Open the file. There is no installer.", "If Windows warns you, press *More info*, then *Run anyway*.", "Get FFmpeg, which joins video with sound: `winget install Gyan.FFmpeg`"], lines: [["Or let PowerShell do it", ps("all")]] },
  { id: "mac", name: "Mac", size: "Apple silicon and Intel, 16 MB", files: [["Get stash for Mac", "stash-desktop-macos.tar.gz"]], steps: ["Open the file and move stash to Applications.", "The first time, allow it in *System Settings*, *Privacy & Security*.", "Get FFmpeg, which joins video with sound: `brew install ffmpeg`"], lines: [["Or let the terminal do it", sh("all")]] },
  { id: "linux", name: "Linux", size: "64-bit x86, 14 MB", files: [["Get stash for Linux", "stash-desktop-linux-x64.tar.gz"]], steps: ["Unpack the file and open `stash-desktop`.", "Get FFmpeg from your package manager. It joins video with sound."], lines: [["Or let the terminal do it, app menu included", sh("all")]] },
  { id: "terminal", name: "Terminal", size: "One ready program, nothing to build", steps: ["Paste the line for your system. No password needed.", "Then type `stash` and a link."], lines: [["Linux and Mac", sh("cli")], ["Windows PowerShell", ps("cli")]] },
  { id: "ext", name: "Browser", size: "Needs the terminal version on the same computer", files: [["For Chrome, Edge, Brave", "stash-extension-chromium.zip"], ["For Firefox", "stash-extension-firefox.zip"]], steps: ["Run `stash serve --pair` and copy the token it shows.", "Chrome: unpack the file, open `chrome://extensions`, turn on *Developer mode*, press *Load unpacked*.", "Firefox: open `about:debugging`, *This Firefox*, *Load Temporary Add-on*.", "Paste the token in the extension's options."] },
  { id: "ios", name: "iPhone", size: "A Shortcut that sends links to your computer", steps: ["Install the terminal version on your computer.", "Make the Shortcut with the guide.", "On the iPhone, press Share and pick stash."], guide: `${SOURCE}/blob/main/docs/IOS-SHORTCUT.md` },
];

// Round 3 of docs/BENCHMARK.md, 2026-12-16, worked out from rust/bench/round3-28258f9.jsonl: medians of three downloads (five
// for reading a link). yt-dlp gets the better of its default and -N 4 every time. Memory is the peak of the downloader itself in
// MB (the file has MiB). All eight downloads where both tools saved a matching file are here, including the one stash lost.
type Pair = [stash: number, ytdlp: number];
export const YOUTUBE: [name: string, less: string, what: string, unit: string, pair: Pair][] = [
  ["Memory", "7.7×", "less memory", "MB", [16, 126]],
  ["Processor", "7×", "less processor time", "s", [0.8, 5.9]],
  ["Reading", "4.6×", "quicker to read the link", "s", [1.9, 8.5]],
  ["Saving", "1.9×", "quicker to save it", "s", [7.9, 14.8]],
];
export const RUNS: [site: string, memory: Pair, processor: Pair, time: Pair][] = [
  ["YouTube", [16, 126], [0.8, 5.9], [7.9, 14.8]],
  ["Instagram", [15, 89], [0.4, 1.5], [2.2, 4.4]],
  ["Twitch clip", [16, 91], [0.4, 1.8], [3.5, 4.8]],
  ["Odysee", [16, 92], [1.4, 2.4], [33.0, 31.9]],
  ["Internet Archive", [17, 90], [0.7, 2.0], [50.6, 59.9]],
  ["Bilibili", [16, 88], [0.6, 1.8], [6.4, 7.4]],
  ["Kick clip", [19, 90], [1.3, 3.1], [15.4, 16.7]],
  ["Niconico", [39, 83], [1.1, 5.6], [8.6, 17.1]],
];

export const FAQ = [
  ["Do I need an account?", "No. Paste a link and stash saves the file."],
  ["Which sites work?", "More than 100, including YouTube, Instagram, TikTok, Reddit and Pinterest. Not posts that need you to sign in, or anything with copy protection."],
  ["Where do my files go?", "Straight to your own device. There is no stash server."],
  ["Is there an iPhone app?", "No. A Shortcut sends links from the iPhone to your own computer running stash."],
  ["What does it cost?", "Nothing. The code is on GitHub."],
];
