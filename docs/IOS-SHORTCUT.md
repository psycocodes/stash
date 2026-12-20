# Send links from an iPhone to your computer

Share a link on the iPhone, tap **Save with Download**, and your own computer downloads it with the
`download` command-line tool. Nothing runs on the phone except a Shortcut that sends the link; the
media is saved on the computer.

> **Status.** The server side (`download serve`) is built and tested on Linux in this branch,
> including a full download through the API. **The Shortcut has not been tested on an iPhone yet.**
> The steps below follow Apple's current Shortcuts actions and Tailscale's current `serve` command,
> but the first real run on a phone is still to do (see "Tested so far").

## How it works

```
iPhone Shortcut ──HTTPS over your tailnet──▶ tailscale serve (on the computer)
                                               │ proxies to
                                               ▼
                                     download serve on 127.0.0.1:8765
                                               │ queues the link
                                               ▼
                                     the same engine as `download <link>`
                                               │
                                               ▼
                                     file saved in the --out folder on the computer
```

- `download serve` listens on `127.0.0.1` by default, so only the computer itself can reach it.
- [Tailscale Serve](https://tailscale.com/docs/reference/tailscale-cli/serve) puts it on your private
  tailnet over HTTPS with a certificate Tailscale provides. It is never on the public internet
  (that would be Tailscale Funnel, which this recipe does not use).
- Every request carries a pairing token. The computer keeps only a SHA-256 hash of it.

## What you need

- The computer that should save the files, with `download` built from this repo and `ffmpeg` installed.
- [Tailscale](https://tailscale.com/) on that computer and on the iPhone, signed in to the same tailnet.
- The Shortcuts app on the iPhone (built in).

## 1. Pair: make the token

On the computer:

```sh
download serve --pair --out ~/Videos/Download
```

The first lines on screen:

```
token 3f9c…(64 hex characters)…a1
listening http://127.0.0.1:8765
  shown once: put it in the Shortcut as the header  Authorization: Bearer <token>
  `download serve --pair` makes a new one and the old one stops working
  saving to /home/you/Videos/Download · Ctrl-C stops
```

Copy the token now. It is shown once: the data folder keeps only its hash, in
`~/.local/share/download/serve-token` (mode 0600).

**Rotating the token.** Run `download serve --pair` again. A new token is printed and the old one
stops working at once. Do this if the Shortcut was shared, or a phone is lost. Then paste the new
token into the Shortcut (step 4, the Authorization header).

Later runs need no `--pair`:

```sh
download serve --out ~/Videos/Download
```

Leave it running (a terminal tab, `tmux`, or a user service). Ctrl-C stops it; anything half
downloaded continues the next time `download serve` or `download run` starts. While it runs,
`download queue`, `download history` and `download pause|resume|retry|cancel|remove` work from another
terminal (they ask the running server to do it).

## 2. Put it on your tailnet with HTTPS

On the computer, in another terminal:

```sh
tailscale serve --bg 127.0.0.1:8765
```

`--bg` keeps it running after the terminal closes, and HTTPS on port 443 is the default. Tailscale
prints the address, which looks like `https://your-computer.your-tailnet.ts.net/`. If Tailscale says
HTTPS certificates are not enabled for your tailnet, follow the link it prints to turn them on.

Check or stop it:

```sh
tailscale serve status
tailscale serve --https=443 off
```

Test from the computer (or any device on the tailnet):

```sh
curl -s https://your-computer.your-tailnet.ts.net/v1/downloads \
  -H "Authorization: Bearer <token>"
# {"jobs":[...]}
```

### Other ways to reach it (instead of step 2)

- **Directly on the Tailscale address**, without `tailscale serve`:
  `download serve --listen 100.x.y.z`. Tailscale's WireGuard tunnel encrypts the traffic, so plain
  HTTP is acceptable here. The Shortcut URL becomes `http://100.x.y.z:8765/v1/downloads`.
- **Home Wi-Fi only**, no Tailscale: `download serve --listen 192.168.1.20 --plain-http`. The server
  refuses a LAN address without `--plain-http`, because anyone on that network can read the token in
  plain HTTP. Use this only on a network you trust.
- Public addresses and `0.0.0.0` / `::` are always refused.

## 3. What the phone sends

One request per link:

```
POST /v1/downloads
Authorization: Bearer <token>
Content-Type: application/json

{"url": "https://…", "mode": "video", "max_height": 1080}
```

Only `url` is required. Anything left out uses the computer's saved preferences (`download prefs`).

## 4. Build the Shortcut on the iPhone

In the Shortcuts app, tap **+** and build these actions in order. Names are as they appear in the
Shortcuts action search.

1. Tap the **ⓘ** (Details) and turn on **Show in Share Sheet**. Under share sheet types, keep
   **URLs**, **Safari web pages** and **Text**. Name the Shortcut **Save with Download**.
   Set "If there's no input" to **Get Clipboard**, so running it from the Shortcuts app uses a copied link.
2. **Get URLs from Input** with *Shortcut Input*. This pulls the link out of shared text, such as a
   post's caption.
3. **Get Item from List**: *First Item* of *URLs*.
4. **Get Contents of URL**:
   - URL: `https://your-computer.your-tailnet.ts.net/v1/downloads`
   - Method: **POST**
   - Headers: add `Authorization` with the value `Bearer <token>` (the word Bearer, a space, the token)
   - Request Body: **JSON**, with fields:
     - `url` (Text): the *Item from List* variable
     - `mode` (Text): `video` (or `audio`)
     - `max_height` (Text or Number): `1080`, optional; `best` or leaving it out also works
5. **Get Dictionary Value**: get the value for `error` in *Contents of URL*.
6. **If** *Dictionary Value* **has any value**:
   - **Show Notification**: `Not saved: ` then *Dictionary Value*
7. **Otherwise**:
   - **Get Dictionary Value**: value for `job` in *Contents of URL*
   - **Get Dictionary Value**: value for `id` in that dictionary
   - **Show Notification**: `Saving on your computer (#` *Dictionary Value* `)`
8. **End If**.

Optional: put a **Choose from Menu** with *Video* and *Music* before step 4 and set `mode` to
`video` or `audio` in each branch, so the share sheet asks each time.

The server answers every request, success or failure, with a small JSON object, so steps 5 to 8
always have something to read.

### What you see on the phone

- Share a link, tap **Save with Download**: after a second or two a notification says
  "Saving on your computer (#12)". The download itself happens on the computer; the phone can go back
  to sleep.
- If something is wrong you get "Not saved: …" with the reason, for example
  "missing or wrong token (Authorization: Bearer <token>)" or "only http and https links are accepted".
- If the computer is asleep or `download serve` is not running, Shortcuts shows its own error that
  it could not connect.

### What happens on the computer

- The terminal running `download serve` prints one line per request and per finished job:
  ```
  100.101.102.103  201  POST /v1/downloads  queued #12 https://…
  ```
- The file is saved in the `--out` folder, named after the media title, exactly as
  `download <link>` would save it. `download history` lists it.

### A second Shortcut for status (optional)

**Get Contents of URL** with GET, the same Authorization header, and the URL
`https://your-computer.your-tailnet.ts.net/v1/downloads`, then **Show Result**. It lists the 20 newest
jobs with their state, progress and saved file names (never folder paths).

## API reference

| Request | Reply |
|---|---|
| `POST /v1/downloads` with `{"url", "mode", "max_height", "subtitles", "compat", "playlist"}` | `201 {"job": {…}}` |
| `GET /v1/downloads` | `200 {"jobs": [ …newest 20 ]}` |
| `GET /v1/downloads/<id>` | `200 {"job": {…}}` |

Fields: `url` http(s) only, at most 2048 characters. `mode` `"video"` or `"audio"`.
`max_height` a number such as `720`, text such as `"720"`/`"720p"`, or `"best"`. `subtitles`,
`compat`, `playlist` booleans. Unknown fields are refused, so nothing from the network becomes a
command-line flag or a path.

A job: `id`, `state` (`queued`, `running`, `paused`, `done`, `failed`, `canceled`), `url`, `title`,
`site`, `progress` (0 to 1), `bytes`, `live`, `error`, `files` (file names only), `options`,
`created`, `updated`, and for playlists `items` `{total, saved, failed}`.

Errors are `{"error": "…"}`:

| Code | When |
|---|---|
| 400 | bad JSON, unknown field, not an http(s) link, bad option |
| 401 | missing or wrong token |
| 403 | the request came from a web page (`Origin` or `Sec-Fetch-*` header) |
| 404 | no such job or path |
| 405 | wrong method |
| 408 | the request did not arrive within 5 seconds |
| 411 / 413 / 415 / 431 | no length, body over 4 KiB, not JSON, headers over 8 KiB |
| 429 | 200 jobs already waiting or running |

## Security

- **Listens on 127.0.0.1 by default.** `--listen` takes one address; every-interface and public
  addresses are refused. A LAN address needs `--plain-http` and prints a warning.
- **Encrypted on the way.** The recommended route is HTTPS through `tailscale serve`, or Tailscale's
  own address (WireGuard). Plain HTTP over Wi-Fi is opt-in only.
- **Token.** 32 random bytes, shown once, stored as a SHA-256 hash with mode 0600, compared in
  constant time. `--pair` rotates it.
- **The Shortcut holds the token.** Anyone who has your copy of the Shortcut can send links to your
  computer. Do not share it after adding the token; if you did, run `download serve --pair`.
- **No browser access.** Requests with `Origin` or `Sec-Fetch-*` headers are refused, so a web page
  open on the phone or computer cannot use the server.
- **Small, typed input.** One link and typed options per request; sizes and time are capped.
  Replies carry file names, never folder paths (error messages from tools such as ffprobe have local
  paths cut down to the file name).
- **One owner of the data folder.** `download serve` holds the data-folder lock. Another
  `download <link>` or `download prefs …` waits and then exits 75; queue controls are passed to the
  server instead.

## Tested so far

Run on Linux in the cloud workspace for this branch (`cargo test -p download-cli`, plus by hand):

- Pairing prints the token once; the stored file is a 64-character hash with mode 0600.
- `--pair` again: the old token gets 401 and the new one 200.
- Wrong or missing token 401, `Origin` header 403, `file://` link 400, unknown field 400,
  body over 4 KiB 413, slow request 408.
- A full download through `POST /v1/downloads` from a local test server: job `done`, `files`
  `["clip.mp4"]`, file on disk in `--out`. A broken file fails with a reason and no local path in the reply.
- `download pause|resume|cancel` from a second terminal reach the running server.
- `--listen` refuses `0.0.0.0`, `::` and public addresses, and a LAN address without `--plain-http`.

Not tested yet:

- **The Shortcut on an iPhone**, including how Shortcuts shows the notification and errors.
- `tailscale serve` itself (no tailnet in the cloud workspace). The command and its flags are from
  Tailscale's current documentation.
- Downloads from real sites through the server (the cloud workspace blocks most outside sites; the
  same engine handles them as `download <link>` does).

## Why a Shortcut and not an app, for now

| | Shortcut + `download serve` (this) | Android app / desktop app | Native iOS share extension (future) |
|---|---|---|---|
| Where the download runs | Your computer | The device itself | The phone, or hand-off to a computer |
| Needs on the phone | Shortcuts (built in) and Tailscale | — | An App Store or TestFlight app |
| Setup | Pair once, paste token, build 8 actions | Install | Install |
| Works when the computer is off | No | Yes | Depends |
| Limits | The computer must be on and reachable | — | Share extensions are short-lived and memory-limited, so long downloads would need a background transfer session or a server anyway ([Apple forums](https://developer.apple.com/forums/thread/76659)) |

A native share extension would look nicer in the share sheet and could keep the token in the
Keychain, but it needs an Apple developer account, signing and review, and for long or many downloads
it ends up handing work to a host anyway. The Shortcut route gets the same "share, tap, saved" flow
today with no app to ship.

## An importable Shortcut file

Not included. A `.shortcut` file that iOS will import has to be signed on a Mac
(`shortcuts sign`), and it would have to carry your computer's address and your token, which should
not be in this repository. The eight steps above build the same thing in a few minutes. Once it works
on a phone, the Shortcut can be shared from the phone *without* the token as an iCloud link and the
token added after import.
