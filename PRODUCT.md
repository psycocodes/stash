# Product

Inferred on 2026-12-15 from the confirmed brief in [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md). The user asked for autonomous work, so there was no interview. Every point below is an assumption until the user confirms it.

- **What it is:** Download, a personal on-device downloader. Paste or share a link and get the media file. Share any file and it is saved to a chosen folder.
- **Who uses it:** one owner on an Android phone (Android 10+) and an Arch Linux or Windows desktop. They are technical but want no fiddling.
- **Usage scene:** short, interrupt-driven moments. The user shares from another app, taps once, and goes back. Later they open the app to check the queue or to view a file. Lighting is anything from daylight to a dark room, so the app follows the system light or dark theme.
- **Mode:** Operate on every surface: the main queue, the share sheet, settings and viewers.
- **Tone:** quiet, utilitarian and trustworthy. One primary action per screen (Download or Save). Status words are plain and errors are honest ("Unsupported link…", "YouTube says: …").
- **Visual world (Android):** the platform DeviceDefault DayNight theme with a restrained palette. It uses the wallpaper accent on Android 12+ and a fixed ink-teal accent otherwise. Text uses the system sans in sp sizes, and every touch target is at least 48 dp.
  - **Signature move:** each queue row carries a hairline progress rule along its bottom edge, in the accent colour. Failure turns it to the error colour.
- **Not in v1:** sign-in connectors, LLM commands, channel monitoring, LAN MCP.
