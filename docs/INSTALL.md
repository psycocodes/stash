# Installing stash

Every file below is on the [releases page](https://github.com/psycocodes/stash/releases).

| You want | Take | Runs on |
| --- | --- | --- |
| The Android app | [`stash-android.apk`](#android) | Android 10 or newer, phones and tablets |
| The desktop app | [`stash-desktop-…`](#desktop-app-and-command-line) | Windows 10 or newer, macOS 11 or newer, Linux with Vulkan |
| The command line | [`stash-cli-…`](#desktop-app-and-command-line) | The same |
| stash in a browser, or a button in the browser | [Web app and extension](#web-app-and-browser-extension) | A computer running `stash serve` |
| stash on an iPhone | [iPhone](#iphone) | A computer running `stash serve` |

**While this repository is private**, downloads need a GitHub account that can see it. Install
[GitHub's `gh`](https://cli.github.com) and run `gh auth login` once; the scripts use it by themselves.

## Desktop app and command line

The scripts install for your user only, ask for no password, and check every download against `SHA256SUMS`.
Say `cli`, `desktop` or `all`. Run the same line again to update.

### Linux and macOS

```sh
gh api repos/psycocodes/stash/contents/install/install.sh -H "Accept: application/vnd.github.raw" | sh -s -- all
```

Once the repository is public, this works without `gh`:

```sh
curl -fsSL https://raw.githubusercontent.com/psycocodes/stash/main/install/install.sh | sh -s -- all
```

- The `stash` command goes to `~/.local/bin`. The script says so when that is not on your `PATH`.
- Linux: the desktop app is in your app menu as **stash**. There is a build for x86_64 only.
- macOS: the desktop app is `~/Applications/stash.app`, for Apple silicon and Intel.

### Windows

In PowerShell:

```powershell
& ([scriptblock]::Create((gh api repos/psycocodes/stash/contents/install/install.ps1 -H "Accept: application/vnd.github.raw" | Out-String))) all
```

Once the repository is public, this works without `gh`:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/psycocodes/stash/main/install/install.ps1))) all
```

Both programs go to `%LOCALAPPDATA%\Programs\stash`. The desktop app is in the Start menu; the `stash` command works in
a new terminal.

### Without a script

| System | Desktop app | Command line |
| --- | --- | --- |
| Windows | Download `stash-desktop-windows-x64.exe` and open it. There is no installer | Rename `stash-cli-windows-x64.exe` to `stash.exe` and put it in a folder on your `PATH` |
| macOS | Unpack `stash-desktop-macos.tar.gz`, move `stash.app` to Applications | Unpack `stash-cli-macos.tar.gz`, move `stash` to a folder on your `PATH` |
| Linux | Unpack `stash-desktop-linux-x64.tar.gz`, run `./stash-desktop` | Unpack `stash-cli-linux-x64.tar.gz`, move `stash` to a folder on your `PATH` |

The programs are not signed with a paid certificate, so a file from a browser gets a warning the first time:

- **Windows:** "Windows protected your PC". Press **More info**, then **Run anyway**.
- **macOS:** open it once, then **System Settings > Privacy & Security > Open Anyway**.

### FFmpeg

stash uses FFmpeg to join video with sound, to cut a part, and to make GIFs.

| System | Command |
| --- | --- |
| Windows | `winget install Gyan.FFmpeg` |
| macOS | `brew install ffmpeg` |
| Debian, Ubuntu | `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Arch | `sudo pacman -S ffmpeg` |

The Android app does not need it.

### Try it

```sh
stash "https://www.youtube.com/watch?v=jNQXAC9IVRw"
stash --help
```

### Remove it

Use the same line with `uninstall` in place of `all`. Your downloads and settings stay.

## Android

1. Download `stash-android.apk` on the phone and open it.
2. Android asks whether your browser or file manager may install apps. Allow it, go back, press **Install**.
3. Open stash. It asks for notifications and shows where saves go.

From a computer with USB debugging on: `adb install -r stash-android.apk`.

To save from another app, press **Share** there and pick **stash**. A newer APK installs over the old one and keeps your
Vault. If Android says the app conflicts with an existing one, that copy was signed with another key: remove it first.
Files already in `Downloads/stash` stay.

## Web app and browser extension

Both send links to a computer that runs `stash serve`. The files are saved on that computer.

1. Install the command line. Download `stash-web.zip` and unpack it into a folder named `stash-web`.
2. Run this and keep it open. It prints a token once, and the address of the web app:

   ```sh
   stash serve --pair --web stash-web
   ```

3. Open the address and paste the token. Next time, leave `--pair` out: it makes a new token and the old one stops working.

The extension:

- **Chrome, Edge, Brave:** unpack `stash-extension-chromium.zip`. Open `chrome://extensions`, turn on **Developer mode**,
  press **Load unpacked** and pick the folder.
- **Firefox:** open `about:debugging#/runtime/this-firefox`, press **Load Temporary Add-on** and pick
  `stash-extension-firefox.zip`. Firefox forgets it on restart, because it is not signed yet.

Then open the extension's options, paste the token and press **Connect**.

## iPhone

There is no iPhone app. A Shortcut in the share sheet sends the link to your computer:
[set up the iOS Shortcut](IOS-SHORTCUT.md).

## From source

See [Building](../README.md#building).

## Making a release

1. Raise `version` in `rust/Cargo.toml`, and `versionCode` and `versionName` in `app/build.gradle.kts`. Push.
2. `gh workflow run release.yml -f tag=v0.3.0` builds Linux, macOS and Windows, tries both install scripts, and makes the release.
3. Build the APK on the computer that holds the signing key, then `gh release upload v0.3.0 stash-android.apk`.
   Android refuses an update signed with any other key.
