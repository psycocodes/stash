'use strict';

const Demo = (() => {
  const settingsKey = 'download-prototype.settings.v1';
  const jobsKey = 'download-prototype.jobs.v1';
  const temporary = new Map();
  const defaults = { format: 'video', quality: 'source', captions: true, folder: 'Downloads' };
  const qualities = {
    video: [['source', 'Best available'], ['1080', 'Up to 1080p'], ['720', 'Up to 720p'], ['480', 'Up to 480p']],
    audio: [['source', 'Best available'], ['320', 'Up to 320 kbps'], ['192', 'Up to 192 kbps'], ['128', 'Up to 128 kbps']],
  };
  const paths = {
    download: 'M12 3v12m-4-4 4 4 4-4M5 20h14',
    settings: 'M10 3h4l.55 2.29 1.88 1.09 2.25-.68 2 3.46-1.7 1.61v2.46l1.7 1.61-2 3.46-2.25-.68-1.88 1.09L14 21h-4l-.55-2.29-1.88-1.09-2.25.68-2-3.46 1.7-1.61v-2.46l-1.7-1.61 2-3.46 2.25.68 1.88-1.09L10 3Z M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z',
    link: 'M10 13a4 4 0 0 0 5.7.2l3.5-3.5a4 4 0 0 0-5.7-5.7L11.7 5.8m2.3 5.2a4 4 0 0 0-5.7-.2l-3.5 3.5a4 4 0 0 0 5.7 5.7l1.8-1.8',
    folder: 'M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z',
    'chevron-right': 'm9 6 6 6-6 6',
    'chevron-down': 'm6 9 6 6 6-6',
    'arrow-right': 'M4 12h15m-6-6 6 6-6 6',
    'arrow-left': 'M20 12H5m6-6-6 6 6 6',
    video: 'M4 5h16v14H4z M10 9l5 3-5 3z',
    audio: 'M9 17V6l10-2v11M9 17a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0Zm10-2a2.5 2.5 0 1 1-5 0 2.5 2.5 0 0 1 5 0Z',
    pause: 'M9 5v14m6-14v14',
    play: 'M8 5v14l12-7-12-7Z',
    retry: 'M20 5v5h-5m5 0a8 8 0 1 0-.8 7',
    cancel: 'm6 6 12 12M18 6 6 18',
    check: 'm5 12 4 4L19 6',
    info: 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-9-1v5m0-8h.01',
    queue: 'M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01',
    history: 'M3 12a9 9 0 1 1 2.7 6.4M3 12V7m0 5h5m4-5v5l3 2',
    sliders: 'M4 7h5m4 0h7M4 17h9m4 0h3M9 4v6m4 4v6',
  };

  function icon(name) {
    const ns = 'http://www.w3.org/2000/svg';
    const svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('fill', 'none');
    svg.setAttribute('stroke', 'currentColor');
    svg.setAttribute('stroke-width', '1.65');
    svg.setAttribute('stroke-linecap', 'round');
    svg.setAttribute('stroke-linejoin', 'round');
    svg.setAttribute('aria-hidden', 'true');
    const path = document.createElementNS(ns, 'path');
    path.setAttribute('d', paths[name]);
    svg.append(path);
    return svg;
  }

  for (const slot of document.querySelectorAll('[data-icon]')) {
    slot.append(icon(slot.dataset.icon));
  }

  function read(key) {
    if (temporary.has(key)) return JSON.parse(temporary.get(key));
    try {
      return JSON.parse(localStorage.getItem(key));
    } catch {
      return null;
    }
  }

  function write(key, value) {
    const serialized = JSON.stringify(value);
    try {
      localStorage.setItem(key, serialized);
      temporary.delete(key);
      return true;
    } catch {
      temporary.set(key, serialized);
      return false;
    }
  }

  function settings() {
    return { ...defaults, ...read(settingsKey) };
  }

  function setQualityOptions(select, format, value) {
    select.replaceChildren(...qualities[format].map(([key, label]) => new Option(label, key)));
    select.value = qualities[format].some(([key]) => key === value) ? value : 'source';
  }

  function seedJobs() {
    const now = Date.now();
    return [
      { id: 'coast', title: 'Along the coast', cover: 'coast', format: 'video', quality: '1080', state: 'active', progress: 64, startedAt: now + 8000 },
      { id: 'radio', title: 'Midnight radio', cover: 'radio', format: 'audio', quality: '192', state: 'paused', progress: 28 },
      { id: 'field', title: 'Field notes', format: 'video', quality: '720', state: 'failed', progress: 42 },
      { id: 'alpine', title: 'Alpine light', cover: 'alpine', format: 'video', quality: '1080', state: 'complete', progress: 100, endedAt: now - 3600000 },
      { id: 'night', title: 'Night drive', format: 'video', quality: '720', state: 'canceled', progress: 18, endedAt: now - 86400000 },
    ];
  }

  function jobs() {
    const saved = read(jobsKey);
    if (Array.isArray(saved)) return saved;
    const samples = seedJobs();
    write(jobsKey, samples);
    return samples;
  }

  function progress(job, now) {
    if (job.state !== 'active') return job.progress;
    const interval = job.id === 'coast' ? 1500 : 280;
    const elapsed = Math.max(0, now - job.startedAt);
    return Math.min(job.progress + Math.floor(elapsed / interval), 100);
  }

  function advance(now) {
    const list = jobs();
    let completed = false;
    for (const job of list) {
      if (job.state === 'active' && progress(job, now) === 100) {
        Object.assign(job, { state: 'complete', progress: 100, endedAt: now });
        completed = true;
      }
    }
    if (completed) write(jobsKey, list);
    return { list, completed };
  }

  function extractLinks(input) {
    const urls = new Set();
    const candidates = input.match(/(?<![\w:/])https?:\/\/[^\s<>"'`]+/gi) ?? [];
    for (const candidate of candidates) {
      let address = candidate.replace(/[.,;:!?]+$/, '');
      for (const [open, close] of [['(', ')'], ['[', ']'], ['{', '}']]) {
        while (address.endsWith(close) && address.split(close).length > address.split(open).length) {
          address = address.slice(0, -1);
        }
      }
      try {
        const url = new URL(address);
        if (url.username || url.password) continue;
        url.hash = '';
        urls.add(url.href);
      } catch {
        // Invalid candidates are ignored when surrounding text contains other links.
      }
    }
    return [...urls];
  }

  return { icon, settingsKey, jobsKey, settings, setQualityOptions, write, progress, advance, extractLinks };
})();
