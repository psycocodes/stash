# Download browser prototype

Load this folder with **Load unpacked** in Chromium’s extension manager at `chrome://extensions`. Enable Developer mode, then open **Download Prototype** from the toolbar. The gear opens Settings in a full tab.

For a local preview, open [popup.html](popup.html), [Queue](popup.html#queue), [History](popup.html#history), or [options.html](options.html) directly from disk. The files need no build, server, or internet connection. Opening the HTML from disk and installing the extension use separate browser storage.

Paste one or more HTTP or HTTPS links, with or without surrounding text. Choose Video or Audio only, select a quality, and press **Download** to add simulated jobs. The sample queue has active, paused, and failed jobs for trying Pause, Resume, Retry, and Cancel. Completed and canceled jobs move to History.

Settings persist in browser-local storage and apply to new jobs. Destination takes a demo folder name or path. This extension requests zero permissions, makes zero network requests, and writes zero media files. It stores preferences and demo records including submitted links’ hostnames. Full URLs and surrounding text are discarded after submission.

The bundled photos and their licenses are listed in [CREDITS.md](CREDITS.md).
