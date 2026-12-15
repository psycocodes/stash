"use strict";

const screen = document.querySelector("#screen");
const tabArea = document.querySelector("#tab-area");
const shareSheet = document.querySelector("#share-sheet");
const optionSheet = document.querySelector("#option-sheet");
const toast = document.querySelector("#toast");
const announcement = document.querySelector("#announcement");
const routes = ["home", "queue", "history", "share", "file", "viewer"];

const preferenceKey = "download-ios-preferences-v1";
const jobsKey = "download-ios-jobs-v1";
const sampleNotes = "Field notes\n\nStart at the north overlook, then follow the trail to the water.\n\nBring a wind layer for the walk back.\n";
const notesSize = `${new TextEncoder().encode(sampleNotes).length} bytes`;
const folders = ["Downloads", "On My iPhone", "iCloud Drive"];
const qualityOptions = {
  video: {
    source: ["Original", "Preserve the source quality"],
    compatible: ["Compatible", "Prefer MP4"],
    "1080": ["1080p", "Up to 1080p"],
    "720": ["720p", "Up to 720p"],
  },
  audio: {
    source: ["Original", "Preserve the source quality"],
    compatible: ["Compatible", "Prefer AAC"],
  },
};

const defaults = {
  format: "video",
  videoQuality: "source",
  audioQuality: "source",
  folder: "Downloads",
  captions: true,
  playlist: false,
};

const clips = {
  coast: { title: "Along the coast", photo: "coast", duration: "0:06" },
  radio: { title: "Midnight radio", photo: "radio", duration: "0:12" },
  alpine: { title: "Alpine light", photo: "alpine", duration: "0:06" },
  city: { title: "City at dusk", photo: "city", duration: "0:06" },
  notes: { title: "Field notes", photo: "", duration: "" },
};

const initialJobs = [
  { id: "coast", sample: "coast", title: clips.coast.title, format: "video", status: "active", progress: 64, folder: "Downloads" },
  { id: "radio", sample: "radio", title: clips.radio.title, format: "audio", status: "paused", progress: 28, folder: "Downloads" },
  { id: "alpine", sample: "alpine", title: clips.alpine.title, format: "video", status: "complete", progress: 100, folder: "Downloads", group: "Today" },
  { id: "city", sample: "city", title: clips.city.title, format: "video", status: "failed", progress: 42, folder: "Downloads" },
  { id: "notes", sample: "notes", title: clips.notes.title, format: "file", status: "complete", progress: 100, folder: "Downloads", group: "Earlier" },
];

function readStorage(key, fallback) {
  try {
    const value = JSON.parse(localStorage.getItem(key));
    return value ?? fallback;
  } catch {
    return fallback;
  }
}

function writeStorage(key, value) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Current-session state works when the browser disables file URL storage.
  }
}

const preferences = { ...defaults, ...readStorage(preferenceKey, {}) };
let jobs = readStorage(jobsKey, initialJobs);
const started = new Map(jobs.filter(job => job.status === "active").map(job => [job.id, Date.now() + 8000]));
let draft = "";
let validationMessage = "";
let viewerId = "";
let viewerFrom = "history";
let shareFrom = "home";
let toastTimeout;
let sequence = 0;

function icon(name, className = "") {
  return `<svg class="icon ${className}" aria-hidden="true"><use href="#i-${name}"></use></svg>`;
}

function escapeText(value) {
  return String(value).replace(/[&<>"']/g, character => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
  })[character]);
}

function route() {
  const hash = location.hash.slice(1);
  return routes.includes(hash) ? hash : "home";
}

function go(page) {
  if (location.hash === `#${page}`) {
    renderRoute();
  } else {
    location.hash = page;
  }
}

function setPreference(key, value) {
  preferences[key] = value;
  writeStorage(preferenceKey, preferences);
}

function qualityKey() {
  return preferences.format === "audio" ? "audioQuality" : "videoQuality";
}

function qualityLabel() {
  return qualityOptions[preferences.format][preferences[qualityKey()]][0];
}

function segment() {
  return `
    <div class="segment" role="group" aria-label="Media format">
      <button type="button" data-format="video" aria-pressed="${preferences.format === "video"}">
        ${icon("video", "small")} Video
      </button>
      <button type="button" data-format="audio" aria-pressed="${preferences.format === "audio"}">
        ${icon("audio", "small")} Audio only
      </button>
    </div>`;
}

function field(label, value, action, glyph = "") {
  return `<button class="field" type="button" data-action="${action}" aria-haspopup="dialog">
    ${glyph ? icon(glyph, "small") : ""}<span>${label}</span><span class="field-value">${escapeText(value)}</span>${icon("chevron")}
  </button>`;
}

function toggle(key, label) {
  return `<button type="button" class="field toggle" role="switch" aria-checked="${preferences[key]}" data-toggle="${key}">
    <span>${label}</span><span class="switch" aria-hidden="true"></span>
  </button>`;
}

function homeMarkup() {
  return `<div class="page">
    <header class="page-heading">
      <h1 tabindex="-1">Downloads</h1>
      <button type="button" class="icon-button" data-action="folder" aria-label="Choose destination folder" aria-haspopup="dialog">${icon("folder")}</button>
    </header>
    <form id="composer" class="composer" novalidate>
      <label class="sr-only" for="link-input">Link or shared text</label>
      <div class="input-wrap">
        ${icon("link", "small")}
        <input id="link-input" name="link" type="text" inputmode="url" autocapitalize="off" spellcheck="false" autocomplete="off"
          placeholder="Paste a link or text" value="${escapeText(draft)}" aria-describedby="link-error" aria-invalid="${Boolean(validationMessage)}">
        <button type="button" class="text-button" data-action="paste">Paste</button>
      </div>
      <p id="link-error" class="input-error" ${validationMessage ? "" : "hidden"}>${escapeText(validationMessage)}</p>
      ${segment()}
      ${field("Quality", qualityLabel(), "quality", "quality")}
      <button class="primary" type="submit">${icon("download")} Download</button>
    </form>
    <section class="recent" aria-labelledby="recent-heading">
      <div class="section-heading">
        <h2 id="recent-heading">Recent</h2>
        <a href="#queue" class="text-button">View queue ${icon("chevron", "small")}</a>
      </div>
      <div id="transfers">${recentMarkup()}</div>
    </section>
    <nav class="example-links" aria-label="Share examples">
      <a href="#share" class="text-button">${icon("share", "small")} Share a link</a>
      <a href="#file" class="text-button">${icon("file", "small")} Share a file</a>
    </nav>
    <p class="prototype-note">Transfers are simulated.</p>
  </div>`;
}

function statusText(job) {
  const kind = { video: "Video", audio: "Audio", file: "Text document" }[job.format];
  switch (job.status) {
    case "active": return `Downloading · ${job.progress}%`;
    case "paused": return `Paused · ${job.progress}%`;
    case "failed": return "Failed · Connection lost";
    case "canceled": return "Canceled";
    case "complete": return `${job.format === "file" ? "Saved" : "Complete"} · ${kind}`;
    default: return "";
  }
}

function rowAction(job, action, glyph, label) {
  return `<button type="button" class="row-action" data-action="${action}" data-id="${job.id}"
    aria-label="${escapeText(`${label} ${job.title}`)}" ${action === "job-options" ? 'aria-haspopup="dialog"' : ""}>${icon(glyph)}</button>`;
}

function transferRow(job, inQueue = false) {
  const clip = clips[job.sample];
  const thumb = clip.photo
    ? `<img class="thumbnail" src="media/${clip.photo}.jpg" alt="">`
    : `<span class="thumbnail file-tile">${icon("file")}</span>`;
  const rowContent = `${thumb}<span class="row-copy">
    <span class="row-name">${escapeText(job.title)}</span>
    <span class="row-status">${statusText(job)}</span>
  </span>`;
  const directAction = {
    active: ["pause", "pause", "Pause"],
    paused: ["resume", "play", "Resume"],
    failed: ["retry", "retry", "Retry"],
    canceled: ["retry", "retry", "Retry"],
  }[job.status];
  return `<li class="transfer-row" data-job="${job.id}" data-status="${job.status}">
    ${job.status === "complete"
      ? `<a class="row-main" href="#viewer" data-view="${job.id}">${rowContent}</a>`
      : `<button type="button" class="row-main" data-action="job-options" data-id="${job.id}" aria-haspopup="dialog" aria-label="${escapeText(`Options for ${job.title}, ${statusText(job)}`)}">${rowContent}</button>`}
    <div class="row-actions">
      ${directAction ? rowAction(job, ...directAction) : `<a class="row-action" href="#viewer" data-view="${job.id}" aria-label="${escapeText(`Open ${job.title}`)}">${icon("chevron")}</a>`}
      ${inQueue && ["active", "paused", "failed"].includes(job.status) ? rowAction(job, "job-options", "more", "Options for") : ""}
    </div>
    ${["active", "paused"].includes(job.status) ? `<progress aria-label="${escapeText(`${job.title} progress`)}" value="${job.progress}" max="100"></progress>` : ""}
  </li>`;
}

function recentMarkup() {
  return `<ul>${jobs.slice(0, 3).map(job => transferRow(job)).join("")}</ul>`;
}

function queueRows() {
  const queued = jobs.filter(job => job.status !== "complete");
  return queued.length
    ? `<ul>${queued.map(job => transferRow(job, true)).join("")}</ul>`
    : `<div class="empty"><p>Your queue is clear.</p><a class="text-button" href="#home">Add a link</a></div>`;
}

function historyRows() {
  const complete = jobs.filter(job => job.status === "complete");
  return ["Today", "Earlier"].map(group => {
    const entries = complete.filter(job => job.group === group);
    if (!entries.length) return "";
    return `<section class="history-group" aria-label="${group}"><h2>${group}</h2><ul>${entries.map(job => transferRow(job)).join("")}</ul></section>`;
  }).join("") || '<p class="empty">Completed transfers appear here.</p>';
}

function queueSummary() {
  const count = jobs.filter(job => job.status === "active").length;
  return count === 1 ? "1 active demo transfer" : `${count} active demo transfers`;
}

function listMarkup(page) {
  const queue = page === "queue";
  return `<div class="page list-page">
    <header class="page-heading">
      <h1 tabindex="-1">${queue ? "Queue" : "History"}</h1>
      <a class="icon-button" href="${queue ? "#history" : "#home"}" aria-label="${queue ? "Open history" : "New download"}">
        ${icon(queue ? "history" : "download")}
      </a>
    </header>
    <p class="subheading" id="list-note">${queue ? queueSummary() : "Completed demo transfers"}</p>
    <div id="transfers">${queue ? queueRows() : historyRows()}</div>
  </div>`;
}

function tabsMarkup(page) {
  const links = [["home", "download", "Downloads"], ["queue", "list", "Queue"], ["history", "history", "History"]];
  return `<nav class="tab-bar" aria-label="Main navigation">${links.map(([key, glyph, label]) => `
    <a href="#${key}" ${page === key ? 'aria-current="page"' : ""}>${icon(glyph)}${label}</a>`).join("")}
  </nav><div class="home-indicator" aria-hidden="true"></div>`;
}

function documentMarkup() {
  const [title, ...paragraphs] = sampleNotes.trim().split("\n\n");
  return `<article class="document">
    <h2>${title}</h2>
    ${paragraphs.map(paragraph => `<p>${paragraph}</p>`).join("")}
  </article>`;
}

function sourceMarkup(file) {
  if (file) {
    return `<div class="source">
      <div class="source-bar">${icon("folder", "small")} Files · Recents</div>
      <div class="source-document">${documentMarkup()}</div>
    </div>`;
  }
  return `<div class="source">
    <div class="source-bar">${icon("link", "small")} example.com</div>
    <img class="source-art" src="media/coast.jpg" alt="A wave breaking near the shore">
    <div class="source-copy"><h1>Along the coast</h1><p>Three short clips from the shoreline.</p></div>
  </div>`;
}

function sheetHeading(title, id, action) {
  return `<div class="grabber" aria-hidden="true"></div>
    <header class="sheet-heading">
      <h1 id="${id}" tabindex="-1" autofocus>${escapeText(title)}</h1>
      <button type="button" class="icon-button" data-action="${action}" aria-label="Close">${icon("close", "small")}</button>
    </header>`;
}

function shareMarkup(file) {
  const locationField = field("Destination", preferences.folder, "folder", "folder");
  if (file) {
    return `<div class="file-preview">
      ${sheetHeading("Save shared file", "share-title", "close-share")}
      <div class="preview">
        <span class="file-tile">${icon("file")}</span>
        <div class="preview-copy"><span class="preview-name">Field notes.txt</span><span class="preview-meta">Demo file · ${notesSize}</span></div>
      </div>
      ${documentMarkup()}
      <div class="sheet-options"><div class="sheet-fields">${locationField}</div></div>
      <button type="button" class="primary" data-action="save-file">${icon("download")} Save</button>
      <div class="home-indicator" aria-hidden="true"></div>
    </div>`;
  }
  return `${sheetHeading("Download media", "share-title", "close-share")}
    <div class="preview">
      <img src="media/coast.jpg" alt="Sunlit blue water and a breaking wave">
      <div class="preview-copy"><span class="preview-name">Along the coast</span><span class="preview-meta">Demo playlist · 3 clips</span></div>
    </div>
    <div class="sheet-options">
      ${segment()}
      <div class="sheet-fields">
        ${field("Quality", qualityLabel(), "quality", "quality")}
        ${toggle("captions", "Include available captions")}
        ${toggle("playlist", "Download entire playlist")}
        ${locationField}
      </div>
    </div>
    <button class="primary" type="button" data-action="download-share">${icon("download")} Download</button>
    <div class="home-indicator" aria-hidden="true"></div>`;
}

function viewerJob() {
  return jobs.find(job => job.id === viewerId && job.status === "complete")
    ?? jobs.find(job => job.id === "alpine");
}

function playerControls(duration) {
  return `<div class="player-controls">
    <button class="icon-button" type="button" aria-label="Play preview">${icon("play", "small")}</button>
    <input type="range" min="0" max="1" step="0.05" value="0" aria-label="Playback position" aria-valuetext="0:00 of ${duration}">
    <span class="playback-time" aria-hidden="true">0:00 / ${duration}</span>
  </div>`;
}

function viewerMarkup() {
  const job = viewerJob();
  const clip = clips[job.sample];
  const file = job.format === "file";
  const audio = job.format === "audio";
  const format = file ? "Plain text" : (audio ? "Audio" : "Video");
  const sampleText = job.title === clip.title ? "Bundled preview" : `Bundled preview · ${clip.title}`;
  const backTitle = { home: "Downloads", queue: "Queue", history: "History" }[viewerFrom];
  let media = documentMarkup();
  if (audio) {
    media = `<figure class="viewer-media">
      <img src="media/radio.jpg" alt="">
      <audio src="media/radio.m4a" preload="metadata"></audio>
      ${playerControls(clips.radio.duration)}
      <figcaption class="viewer-note">${sampleText}</figcaption>
    </figure>`;
  } else if (!file) {
    media = `<figure class="viewer-media">
      <video src="media/${clip.photo}.mp4" poster="media/${clip.photo}.jpg" playsinline preload="metadata"></video>
      ${playerControls(clip.duration)}
      <figcaption class="viewer-note">${sampleText}</figcaption>
    </figure>`;
  }
  return `<div class="page viewer-page">
    <nav class="viewer-nav" aria-label="Viewer navigation">
      <a href="#${viewerFrom}" class="text-button">${icon("back")} ${backTitle}</a>
    </nav>
    <div class="viewer-content">
      <h1 tabindex="-1">${escapeText(job.title)}</h1>
      <p class="subheading">${format} · ${file ? notesSize : (audio ? clips.radio.duration : clip.duration)}</p>
      ${media}
      <div class="viewer-location"><strong>Destination</strong><span>${escapeText(job.folder)}</span></div>
    </div>
  </div>`;
}

function initPlayer() {
  const media = screen.querySelector(".viewer-media video, .viewer-media audio");
  if (!media) return;
  const control = screen.querySelector(".player-controls button");
  const timeline = screen.querySelector(".player-controls input");
  const readout = screen.querySelector(".playback-time");
  function timeLabel(seconds) {
    const wholeSeconds = Math.floor(seconds);
    return `${Math.floor(wholeSeconds / 60)}:${String(wholeSeconds % 60).padStart(2, "0")}`;
  }
  function updateTime() {
    if (!Number.isFinite(media.duration)) return;
    const current = timeLabel(media.currentTime);
    const duration = timeLabel(media.duration);
    timeline.max = media.duration;
    timeline.value = media.currentTime;
    timeline.setAttribute("aria-valuetext", `${current} of ${duration}`);
    readout.textContent = `${current} / ${duration}`;
  }
  function updatePlayButton() {
    control.innerHTML = icon(media.paused ? "play" : "pause", "small");
    control.setAttribute("aria-label", media.paused ? "Play preview" : "Pause preview");
  }
  control.addEventListener("click", () => {
    if (media.paused) {
      void media.play().catch(() => notify("This browser couldn’t play the local preview"));
    } else {
      media.pause();
    }
  });
  timeline.addEventListener("input", () => {
    if (Number.isFinite(media.duration)) media.currentTime = Number(timeline.value);
  });
  media.addEventListener("loadedmetadata", updateTime);
  media.addEventListener("timeupdate", updateTime);
  media.addEventListener("play", updatePlayButton);
  media.addEventListener("pause", updatePlayButton);
}

function renderRoute(moveFocus = false) {
  optionSheet.close();
  shareSheet.close();
  optionSheet.replaceChildren();
  shareSheet.replaceChildren();
  const page = route();
  const sharing = page === "share" || page === "file";
  const minimal = sharing || page === "viewer";
  const markup = {
    home: homeMarkup,
    queue: () => listMarkup("queue"),
    history: () => listMarkup("history"),
    share: () => sourceMarkup(false),
    file: () => sourceMarkup(true),
    viewer: viewerMarkup,
  };
  screen.innerHTML = markup[page]();
  if (page === "viewer") initPlayer();
  screen.scrollTop = 0;
  tabArea.classList.toggle("minimal", minimal);
  tabArea.innerHTML = minimal ? '<div class="home-indicator" aria-hidden="true"></div>' : tabsMarkup(page);
  if (sharing) {
    shareSheet.innerHTML = shareMarkup(page === "file");
    shareSheet.showModal();
  } else if (moveFocus) {
    screen.querySelector("h1")?.focus({ preventScroll: true });
  }
}

function renderTransfers() {
  const transfers = document.querySelector("#transfers");
  if (!transfers) return;
  const focused = document.activeElement?.closest(".transfer-row");
  const activeElement = document.activeElement;
  const content = { home: recentMarkup, queue: queueRows, history: historyRows };
  transfers.innerHTML = content[route()]();
  if (route() === "queue") {
    document.querySelector("#list-note").textContent = queueSummary();
  }
  if (!focused) return;
  const replacement = transfers.querySelector(`[data-job="${focused.dataset.job}"]`);
  const activeClass = activeElement.classList.contains("row-action") ? ".row-action" : ".row-main";
  (replacement?.querySelector(activeClass) ?? screen.querySelector("h1"))?.focus({ preventScroll: true });
}

function notify(message) {
  announcement.textContent = message;
  toast.textContent = message;
  toast.hidden = false;
  clearTimeout(toastTimeout);
  toastTimeout = setTimeout(() => {
    toast.hidden = true;
    announcement.textContent = "";
  }, 3200);
}

function choiceMarkup(label, explanation, selected, key, value) {
  return `<button class="field" type="button" data-choice="${key}" data-value="${escapeText(value)}" aria-pressed="${selected}">
    <span class="option-detail">${escapeText(label)}${explanation ? `<span class="file-caption">${explanation}</span>` : ""}</span>
    ${selected ? icon("check", "selected-mark small") : ""}
  </button>`;
}

function openPicker(type) {
  const folder = type === "folder";
  const key = folder ? "folder" : qualityKey();
  const title = folder ? "Destination" : "Quality";
  const choices = folder
    ? folders.map(name => choiceMarkup(name, "", preferences.folder === name, key, name))
    : Object.entries(qualityOptions[preferences.format]).map(([value, [label, blurb]]) =>
      choiceMarkup(label, blurb, preferences[key] === value, key, value));
  optionSheet.innerHTML = `${sheetHeading(title, "option-title", "close-option")}
    <div class="sheet-fields option-list" role="group" aria-label="${title}">${choices.join("")}</div>
    ${folder ? '<p class="file-caption">Folder selection is simulated.</p>' : ""}
    <div class="home-indicator" aria-hidden="true"></div>`;
  optionSheet.showModal();
}

function pickOption(button) {
  setPreference(button.dataset.choice, button.dataset.value);
  optionSheet.close();
  const container = shareSheet.open ? shareSheet : screen;
  container.querySelector('[data-action="quality"] .field-value')?.replaceChildren(qualityLabel());
  container.querySelector('[data-action="folder"] .field-value')?.replaceChildren(preferences.folder);
}

function setFormat(format) {
  setPreference("format", format);
  const container = shareSheet.open ? shareSheet : screen;
  for (const button of container.querySelectorAll("[data-format]")) {
    button.setAttribute("aria-pressed", String(button.dataset.format === format));
  }
  container.querySelector('[data-action="quality"] .field-value').textContent = qualityLabel();
}

function jobOptions(job) {
  const actions = {
    active: [["pause", "Pause", "pause"], ["cancel", "Cancel transfer", "close"]],
    paused: [["resume", "Resume", "play"], ["cancel", "Cancel transfer", "close"]],
    failed: [["retry", "Retry", "retry"], ["cancel", "Cancel transfer", "close"]],
    canceled: [["retry", "Retry", "retry"]],
  }[job.status];
  if (!actions) return;
  const buttons = actions.map(([action, label, glyph]) => `
    <button type="button" class="field ${action === "cancel" ? "error" : ""}" data-action="${action}" data-id="${job.id}">
      ${icon(glyph, "small")} <span>${label}</span>
    </button>`);
  optionSheet.innerHTML = `${sheetHeading(job.title, "option-title", "close-option")}
    <div class="sheet-fields option-list">${buttons.join("")}</div>
    <div class="home-indicator" aria-hidden="true"></div>`;
  optionSheet.showModal();
}

function updateJob(job, action) {
  const state = { pause: "paused", resume: "active", retry: "active", cancel: "canceled" };
  const messages = {
    pause: "Transfer paused",
    resume: "Simulation resumed",
    retry: "Simulation restarted",
    cancel: "Transfer canceled",
  };
  job.status = state[action];
  if (action === "retry") job.progress = 0;
  if (job.status === "active") {
    started.set(job.id, Date.now());
  } else {
    started.delete(job.id);
  }
  writeStorage(jobsKey, jobs);
  optionSheet.close();
  renderTransfers();
  notify(messages[action]);
}

function findLinks(value) {
  const matches = value.match(/(?:https?:\/\/|\bwww\.)[^\s<>"`]+/gi) ?? [];
  const unique = new Map();
  for (const match of matches) {
    try {
      const trimmed = match.replace(/[.,!?;:)\]}'’”]+$/, "");
      const url = new URL(/^www\./i.test(trimmed) ? `https://${trimmed}` : trimmed);
      if (!url.hostname.includes(".") || url.username || url.password) continue;
      unique.set(url.href, url);
    } catch {
      // Continue through shared text that contains malformed URLs.
    }
  }
  return Array.from(unique.values());
}

function setLinkError(message) {
  validationMessage = message;
  const input = document.querySelector("#link-input");
  const error = document.querySelector("#link-error");
  input.setAttribute("aria-invalid", String(Boolean(message)));
  error.textContent = message;
  error.hidden = !message;
}

function applyPaste(input, value) {
  const text = value.replace(/\s+/g, " ").trim();
  const start = input.selectionStart ?? input.value.length;
  const end = input.selectionEnd ?? start;
  input.setRangeText(text, start, end, "end");
  draft = input.value;
  setLinkError("");
}

async function paste() {
  const input = document.querySelector("#link-input");
  input.focus();
  try {
    const value = await navigator.clipboard.readText();
    if (!input.isConnected) return;
    if (!value.trim()) {
      notify("The clipboard is empty");
      return;
    }
    applyPaste(input, value);
  } catch {
    if (input.isConnected) notify("Use your browser’s Paste command");
  }
}

function queueJob(title, sample) {
  const id = `job-${Date.now()}-${sequence++}`;
  const job = {
    id, title, sample,
    status: "active",
    progress: 0,
    format: preferences.format,
    folder: preferences.folder,
    quality: preferences[qualityKey()],
    captions: preferences.captions,
    inPlaylist: preferences.playlist,
  };
  jobs.unshift(job);
  started.set(id, Date.now() + 1500);
}

function submitLink() {
  const links = findLinks(draft);
  if (!links.length) {
    setLinkError("Paste a valid web link to continue.");
    document.querySelector("#link-input").focus();
    return;
  }
  for (const url of links.reverse()) {
    const hostname = url.hostname.replace(/^www\./i, "");
    queueJob(hostname === "example.com" && url.pathname === "/coast" ? clips.coast.title : hostname, "coast");
  }
  writeStorage(jobsKey, jobs);
  draft = "";
  validationMessage = "";
  go("queue");
  notify(links.length === 1 ? "Simulated download queued" : `${links.length} simulated downloads queued`);
}

function downloadShared() {
  if (preferences.playlist) {
    for (const sample of ["city", "alpine", "coast"]) {
      queueJob(clips[sample].title, sample);
    }
  } else {
    queueJob(clips.coast.title, "coast");
  }
  writeStorage(jobsKey, jobs);
  go("queue");
  notify(preferences.playlist ? "3 simulated downloads queued" : "Simulated download queued");
}

function saveShared() {
  const existing = jobs.filter(job => job.sample === "notes").length;
  jobs.unshift({
    id: `file-${Date.now()}-${sequence++}`,
    sample: "notes",
    title: `${clips.notes.title}${existing ? ` (${existing + 1})` : ""}`,
    status: "complete",
    progress: 100,
    format: "file",
    folder: preferences.folder,
    group: "Today",
  });
  writeStorage(jobsKey, jobs);
  go("history");
  notify(`Simulated save to ${preferences.folder}`);
}

function tickTransfers() {
  let changed = false;
  let completed = false;
  for (const job of jobs) {
    if (job.status !== "active" || Date.now() < started.get(job.id)) continue;
    changed = true;
    job.progress = Math.min(100, job.progress + 4);
    if (job.progress === 100) {
      job.status = "complete";
      job.group = "Today";
      completed = true;
      started.delete(job.id);
      continue;
    }
    const row = document.querySelector(`[data-job="${job.id}"]`);
    if (row) {
      row.querySelector("progress").value = job.progress;
      row.querySelector(".row-status").textContent = statusText(job);
      row.querySelector(".row-main").setAttribute("aria-label", `Options for ${job.title}, ${statusText(job)}`);
    }
  }
  if (changed) writeStorage(jobsKey, jobs);
  if (completed) {
    if (optionSheet.open && Array.from(optionSheet.querySelectorAll("[data-id]")).some(button =>
      jobs.find(job => job.id === button.dataset.id)?.status === "complete"
    )) optionSheet.close();
    renderTransfers();
    notify("Simulated transfer complete");
  }
}

document.addEventListener("click", event => {
  const target = event.target.closest("button, a");
  if (!target) return;
  if (target.matches('a[href="#share"], a[href="#file"]')) shareFrom = route();
  if (target.dataset.view) {
    viewerFrom = route();
    viewerId = target.dataset.view;
  }
  if (target.dataset.format) setFormat(target.dataset.format);
  if (target.dataset.toggle) {
    const key = target.dataset.toggle;
    setPreference(key, !preferences[key]);
    target.setAttribute("aria-checked", String(preferences[key]));
  }
  if (target.dataset.choice) pickOption(target);
  const { action, id } = target.dataset;
  const job = id ? jobs.find(entry => entry.id === id) : null;
  switch (action) {
    case "folder":
    case "quality": openPicker(action); break;
    case "close-option": optionSheet.close(); break;
    case "close-share": go(shareFrom); break;
    case "paste": void paste(); break;
    case "download-share": downloadShared(); break;
    case "save-file": saveShared(); break;
    case "job-options": if (job) jobOptions(job); break;
    case "pause":
    case "resume":
    case "retry":
    case "cancel": if (job && job.status !== "complete") updateJob(job, action); break;
  }
});

screen.addEventListener("submit", event => {
  if (event.target.id !== "composer") return;
  event.preventDefault();
  submitLink();
});
screen.addEventListener("input", event => {
  if (event.target.id !== "link-input") return;
  draft = event.target.value;
  if (validationMessage) setLinkError("");
});
screen.addEventListener("paste", event => {
  if (event.target.id !== "link-input" || !event.clipboardData) return;
  event.preventDefault();
  applyPaste(event.target, event.clipboardData.getData("text"));
});
shareSheet.addEventListener("cancel", event => {
  event.preventDefault();
  go(shareFrom);
});

window.addEventListener("hashchange", () => renderRoute(true));
renderRoute();
setInterval(tickTransfers, 1300);
