# stash from an iPhone to your computer

Share a link on the iPhone, tap **stash**, and your own computer downloads it with the `download`
command-line tool. The phone only sends the link; the media is saved on the computer.

> **Status.** The server side (`download serve`) is tested on Linux by sending it the same requests
> the Shortcut sends. **The Shortcut has not been run on an iPhone yet**, so the action names and
> what iOS shows are from Apple's Shortcuts, not from a test (see "Tested so far").

## How it works

```
iPhone Shortcut "stash" ──HTTPS over your tailnet──▶ tailscale serve (on the computer)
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

In a terminal it shows:

```
  Token, shown once. Paste it in the phone, the browser or the extension:

3f9c…(64 hex characters)…a1

  listening   http://127.0.0.1:8765
  saving to   ~/Videos/Download
  Ctrl-C stops it
```

Copy the token now, and get it to the phone (Universal Clipboard, a password manager, or a message
to yourself that you delete). It is shown once: the data folder keeps only its hash, in
`~/.local/share/download/serve-token` (mode 0600). When the output is piped, the lines are
`token <token>` and `listening http://…` instead.

**Rotating the token.** Run `download serve --pair` again. A new token is printed and the old one
stops working at once. Do this if the Shortcut was shared, or a phone is lost. Then paste the new
token into the Shortcut (step 3, the Authorization header).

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

## 3. Build the Shortcut on the iPhone

In the Shortcuts app, tap **+**, rename it **stash**, tap **ⓘ** and turn on **Show in Share Sheet**
(share sheet types: URLs, Safari web pages, Text; if there is no input: **Get Clipboard**). Then add,
in this order:

| # | Action | Set it to |
| --- | --- | --- |
| 1 | **Text** | *Shortcut Input* |
| 2 | **Get Contents of URL** | see below |
| 3 | **Get Dictionary Value** | value for `error` in *Contents of URL* |
| 4 | **If** | *Dictionary Value* **has any value** |
| 5 | **Show Notification** (inside the If) | `Not stashed: ` *Dictionary Value* |
| 6 | **Get Dictionary Value** (inside *Otherwise*) | value for `jobs` in *Contents of URL* |
| 7 | **Count** (inside *Otherwise*) | *Items* in *Dictionary Value* |
| 8 | **Show Notification** (inside *Otherwise*) | `Stashed ` *Count* |

For action 2:

- URL: `https://your-computer.your-tailnet.ts.net/v1/downloads`
- Method: **POST**
- Headers: `Authorization` with the value `Bearer <token>` (the word Bearer, a space, the token)
- Request Body: **JSON**, one field: `text` (Text) = *Text*

That is all. Quality and video or audio follow the computer's `download prefs`. To fix them in the
Shortcut instead, add the fields `mode` (`video` or `audio`) and `max_height` (`1080`, or `best`).

**Test it** from Safari on any video page: share button, **stash**. The first time, iOS asks to
allow the Shortcut to connect to your computer.

### Why it is built this way

- The whole shared text goes in one request. The computer finds the links in it, takes each once and
  leaves out the ones it does not support, so the Shortcut needs no loop.
- Words around the links count as options, as in `download "… as audio 720p"`.
- Text with no link at all gets the error "No link found in the text", which action 5 shows. `Stashed 0`
  means there were links, but none that stash supports.

### If something is wrong

| You see | Cause and fix |
| --- | --- |
| `Not stashed: missing or wrong token …` | The header must be `Bearer`, a space, the token. After `--pair`, paste the new token |
| `Not stashed: No link found in the text` | What was shared has no web address |
| `Stashed 0` | stash does not support the shared link |
| `Not stashed: not found` | The URL must end in `/v1/downloads` |
| `Not stashed: the queue is full …` | 200 downloads are already waiting |
| Shortcuts' own "could not connect" error | The computer is asleep, `download serve` is not running, or Tailscale is off on the phone |
| `Stashed …`, but no file | The link was taken and then failed. `download history` on the computer says why |

On the computer, the `download serve` terminal shows one line per request and per saved file:

```
  09:14  phone     stashed 1   youtube.com/watch?v=dQw4w9WgXcQ
  09:15  phone     refused     wrong token
  09:21  saved     Never Gonna Give You Up.mp4
```

For a status Shortcut, **Get Contents of URL** with GET, the same header and URL, then **Show
Result**: the 20 newest jobs with state, progress and saved file names (never folder paths).

## API reference

| Request | Reply |
|---|---|
| `POST /v1/downloads` with `{"text" or "url", "mode", "max_height", "subtitles", "compat", "playlist", "folder"}` | `201 {"job": {…}, "jobs": [ … ], "skipped": [{"url", "reason"}]}`; `200` with `"job": null` when every link was skipped |
| `GET /v1/downloads` | `200 {"jobs": [ …newest 20 ]}` |
| `GET /v1/downloads/<id>` | `200 {"job": {…}}` |

Fields: `text` any text with links in it, or `url` one http(s) link of at most 2048 characters; one of
the two. `folder` a path below the `--out` folder. `mode` `"video"` or `"audio"`.
`max_height` a number such as `720`, text such as `"720"`/`"720p"`, or `"best"`. `subtitles`,
`compat`, `playlist` booleans. Unknown fields are refused, so nothing from the network becomes a
command-line flag or a path.

A job: `id`, `state` (`queued`, `running`, `paused`, `done`, `failed`, `canceled`), `url`, `title`,
`site`, `progress` (0 to 1), `bytes`, `live`, `stage`, `error`, `error_code`, `attempts`, `thumbnail`, `files` (file names only), `options`,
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
| 411 / 413 / 415 / 431 | no length, body over 64 KiB, not JSON, headers over 8 KiB |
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
- **Small, typed input.** Links and typed options only; sizes and time are capped.
  Replies carry file names, never folder paths (error messages from tools such as ffprobe have local
  paths cut down to the file name).
- **One owner of the data folder.** `download serve` holds the data-folder lock. Another
  `download <link>` or `download prefs …` waits and then exits 75; queue controls are passed to the
  server instead.

## Tested so far

On Linux, against this build (`cargo test -p download-cli`, and `curl` sending what the Shortcut
sends):

- A text with several links, one twice and one unsupported: 201, each taken once and the other in `skipped`.
- One link as `url`, with and without `mode` and `max_height` (text or number): 201, and a real YouTube video
  saved in `--out` with its captions.
- A caption or two links in `url`: 400 "send one link, without spaces". Both `url` and `text`: 400.
- Empty, `hello`, or a link without `https://`: 400 "not a link". `ftp://`: 400.
- A page with no media: 201, and the job fails afterwards on the computer.
- Wrong token, or the header without `Bearer`: 401. A wrong path: 404. A form body: 415.
- `--pair` again: the old token gets 401. `--listen` refuses `0.0.0.0`, `::`, public addresses, and a
  LAN address without `--plain-http`.

Not tested:

- **The Shortcut on an iPhone**: the action names, notifications, the connection error, and whether
  *Shortcut Input* inside **Text** gives the address of a shared Safari page.
- `tailscale serve` itself. The command and its flags are from Tailscale's documentation.

## No ready-made Shortcut file

There is none, and it cannot be made here: iOS imports only signed `.shortcut` files, and signing is
done by Apple's `shortcuts sign` tool on a Mac. It would also have to contain your computer's address
and token. Once the Shortcut works on a phone, it can be shared from that phone as an iCloud link,
with the token removed first.

A native share extension would look nicer and keep the token in the Keychain, but needs an Apple
developer account, signing and review, and share extensions are too short-lived for long downloads
([Apple forums](https://developer.apple.com/forums/thread/76659)), so it would still hand work to a
host.
