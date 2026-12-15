# Frontend prototypes

Open the [gallery](index.html) directly in a browser for offline screen review. The selectors launch initial screens and the gallery URL remembers both choices for bookmarks and back/forward navigation. They do not track navigation inside a prototype. Screens use sample data and do not transfer files or connect to the Rust backend.

For the browser, open the [popup](extension/popup.html#new) or [settings](extension/options.html). Follow the [unpacked extension instructions](extension/README.md) to try the toolbar in Chromium.

For iOS, start at [Downloads](ios/index.html#home) or open the [link preview](ios/index.html#share), [file preview](ios/index.html#file) or [viewer](ios/index.html#viewer). These screens simulate iOS in HTML. The viewer plays [bundled samples](ios/CREDITS.md). The folder picker, share sheet and transfer queue operate on demo data.

Both prototypes keep preferences and demo jobs, including submitted hostnames, in browser storage. Storage for local files varies by browser. Use the unpacked extension to share settings reliably between its popup and options page.

## Visual tokens

| Token | Value |
| --- | --- |
| Background / surface / control | `#111413` / `#191D1C` / `#222827` |
| Text / muted / line | `#E3E8E6` / `#A9B3B0` / `#3A4341` |
| Action background / on-accent text / error | `#7FD3CC` / `#00302D` / `#F2B8B5` |
| Type | System sans with 13px tabular metadata. Popup title and body use 22px and 15px. iOS title and inputs use 34px and 17px. |
| Spacing | 4, 8, 12, 16, 20, 24, 32px |
| Corners | 8px thumbnails, 12px controls and primary actions, 22px sheets |
| Primary action | Minimum height of 48px in the popup and 52px on iOS |
| Queue progress | 2px bottom rule, teal for active, muted for paused and pink for failed. Text also names the state. |
| Motion | 180ms ease-out, with reduced motion respected |
