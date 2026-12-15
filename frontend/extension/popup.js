'use strict';

const form = document.querySelector('#download-form');
const links = document.querySelector('#links');
const format = document.querySelector('#format');
const quality = document.querySelector('#quality');
const formStatus = document.querySelector('#form-status');
const queueStatus = document.querySelector('#queue-status');
const queueList = document.querySelector('#queue-list');
const queuePreview = document.querySelector('#queue-preview');
const historyList = document.querySelector('#history-list');
const views = ['new', 'queue', 'history'];
const captions = document.querySelector('#caption-summary');
const folder = document.querySelector('#folder-summary');
const statusLabels = {
  active: 'Downloading',
  paused: 'Paused',
  failed: 'Simulated failure',
  complete: 'Complete',
  canceled: 'Canceled',
};
const actions = {
  active: ['pause', 'cancel'],
  paused: ['play', 'cancel'],
  failed: ['retry', 'cancel'],
};
const transitions = {
  pause: { next: 'paused', label: 'Pause', message: 'Paused.' },
  play: { next: 'active', label: 'Resume', message: 'Simulation resumed.' },
  retry: { next: 'active', label: 'Retry', message: 'Simulation restarted.' },
  cancel: { next: 'canceled', label: 'Cancel', message: 'Canceled and moved to history.' },
};
const timeFormat = new Intl.DateTimeFormat(undefined, { month: 'short', day: 'numeric' });

function element(tag, className, label) {
  const node = document.createElement(tag);
  node.className = className;
  if (label !== undefined) node.textContent = label;
  return node;
}

function refreshDefaults() {
  const settings = Demo.settings();
  format.value = settings.format;
  Demo.setQualityOptions(quality, format.value, settings.quality);
  folder.textContent = settings.folder;
  folder.title = settings.folder;
  captions.textContent = settings.captions ? 'Keep available captions' : 'Skip captions';
}

function mediaSpec(job) {
  const type = job.format === 'audio' ? 'Audio' : 'Video';
  if (job.quality === 'source') return `${type} · Best available`;
  return `${type} · ${job.quality}${job.format === 'audio' ? ' kbps' : 'p'}`;
}

function mediaThumbnail(job) {
  if (job.cover) {
    const image = element('img', 'media-thumb');
    image.src = `media/${job.cover}.webp`;
    image.alt = '';
    image.width = 52;
    image.height = 40;
    return image;
  }
  const thumbnail = element('span', 'media-thumb');
  thumbnail.append(Demo.icon(job.format));
  return thumbnail;
}

function updateRowProgress(row, job, now) {
  const bar = row.querySelector('progress');
  if (!bar) return;
  const percentage = Demo.progress(job, now);
  const number = row.querySelector('.progress-number');
  if (number.textContent !== `${percentage}%`) {
    number.textContent = `${percentage}%`;
    bar.value = percentage;
  }
}

function mediaActions(job) {
  const group = element('div', 'media-actions');
  for (const action of actions[job.state]) {
    const label = transitions[action].label;
    const button = element('button', action === 'cancel' ? 'icon-button' : 'icon-button main-action');
    button.type = 'button';
    button.title = label;
    button.setAttribute('aria-label', `${label} ${job.title}`);
    button.dataset.action = action;
    button.append(Demo.icon(action));
    group.append(button);
  }
  return group;
}

function mediaRow(job, kind, now) {
  const isQueued = Boolean(actions[job.state]);
  const row = element('li', isQueued ? 'media-row has-progress' : 'media-row');
  row.dataset.jobId = job.id;
  row.dataset.state = job.state;

  const details = element('div', 'media-details');
  const title = element('span', 'media-title', job.title);
  title.title = job.title;
  details.append(title, element('span', 'meta', mediaSpec(job)));

  if (kind !== 'preview') {
    const state = statusLabels[job.state];
    const metadata = isQueued ? `${state} · ` : `${state} · ${timeFormat.format(job.endedAt)}`;
    details.append(element('span', 'media-status meta', metadata));
  }
  row.append(mediaThumbnail(job), details);

  if (isQueued) {
    const number = element('span', 'progress-number meta');
    const bar = element('progress', 'media-progress');
    bar.max = 100;
    bar.setAttribute('aria-label', `Simulated progress for ${job.title}`);
    if (kind === 'preview') {
      row.append(number, bar);
    } else {
      // Keep progress next to its state and leave the control targets clear.
      details.lastElementChild.append(number);
      row.append(mediaActions(job), bar);
    }
    updateRowProgress(row, job, now);
  } else {
    const marker = element('span', 'media-status');
    marker.append(Demo.icon(job.state === 'complete' ? 'check' : 'cancel'));
    row.append(marker);
  }
  return row;
}

function renderLists(list, now) {
  const active = list.filter(job => actions[job.state]);
  const history = list.filter(job => !actions[job.state]).sort((a, b) => b.endedAt - a.endedAt);
  const preview = active.find(job => job.state === 'active') ?? active[0];
  const previouslyFocused = document.activeElement?.closest('button[data-action]');
  const previousRow = previouslyFocused?.closest('[data-job-id]');
  const previousIndex = Array.from(queueList.children).indexOf(previousRow);
  const focusIndex = active.findIndex(job => job.id === previousRow?.dataset.jobId);

  queuePreview.replaceChildren(...(preview ? [mediaRow(preview, 'preview', now)] : []));
  queueList.replaceChildren(...active.map(job => mediaRow(job, 'queue', now)));
  historyList.replaceChildren(...history.map(job => mediaRow(job, 'history', now)));
  document.querySelector('#preview-empty').hidden = Boolean(preview);
  document.querySelector('#queue-empty').hidden = active.length > 0;
  document.querySelector('#history-empty').hidden = history.length > 0;
  document.querySelector('#queue-count').textContent = `${active.length} ${active.length === 1 ? 'item' : 'items'}`;
  document.querySelector('#history-count').textContent = `${history.length} ${history.length === 1 ? 'item' : 'items'}`;

  if (previouslyFocused) {
    const fallback = Math.min(previousIndex, queueList.children.length - 1);
    const row = queueList.children[focusIndex >= 0 ? focusIndex : fallback];
    const button = row?.querySelector(`[data-action="${previouslyFocused.dataset.action}"]`) ?? row?.querySelector('button');
    (button ?? document.querySelector('#queue-title')).focus();
  }
}

function refreshJobs() {
  const now = Date.now();
  renderLists(Demo.advance(now).list, now);
}

function showView(moveFocus = false) {
  const requested = location.hash.slice(1);
  const view = views.includes(requested) ? requested : 'new';
  const focusWasInPanel = document.activeElement.closest('main section[id]');
  for (const value of views) {
    document.getElementById(value).hidden = value !== view;
  }
  for (const link of document.querySelectorAll('[data-view-link]')) {
    if (link.dataset.viewLink === view) link.setAttribute('aria-current', 'page');
    else link.removeAttribute('aria-current');
  }
  if (moveFocus && focusWasInPanel?.hidden) {
    const target = view === 'new' ? links : document.getElementById(`${view}-title`);
    target.focus();
  }
  document.querySelector('.popup-shell').scrollTop = 0;
}

function announce(message, error = false) {
  formStatus.dataset.tone = error ? 'error' : 'success';
  formStatus.textContent = message;
}

format.addEventListener('change', () => Demo.setQualityOptions(quality, format.value, quality.value));

links.addEventListener('input', () => {
  links.removeAttribute('aria-invalid');
  announce('');
});

form.addEventListener('submit', event => {
  event.preventDefault();
  const urls = Demo.extractLinks(links.value);
  if (urls.length === 0) {
    links.setAttribute('aria-invalid', 'true');
    announce('Enter at least one valid HTTP or HTTPS link.', true);
    links.focus();
    return;
  }

  const now = Date.now();
  const settings = Demo.settings();
  const newJobs = urls.map(url => ({
    id: crypto.randomUUID(),
    title: new URL(url).hostname,
    format: format.value,
    quality: quality.value,
    folder: settings.folder,
    captions: settings.captions,
    state: 'active',
    progress: 0,
    startedAt: now,
  }));
  const stored = Demo.write(Demo.jobsKey, [...newJobs, ...Demo.advance(now).list]);
  links.value = '';
  links.removeAttribute('aria-invalid');
  const result = urls.length === 1 ? '1 link added to the demo queue.' : `${urls.length} links added to the demo queue.`;
  announce(stored ? result : `${result} Available in this tab only.`);
  refreshJobs();
});

queueList.addEventListener('click', event => {
  const button = event.target.closest('button[data-action]');
  if (!button) return;

  const action = button.dataset.action;
  const id = button.closest('[data-job-id]').dataset.jobId;
  const now = Date.now();
  const { list } = Demo.advance(now);
  const job = list.find(item => item.id === id);
  if (!job || !actions[job.state]?.includes(action)) {
    renderLists(list, now);
    return;
  }

  const change = transitions[action];
  job.progress = action === 'retry' ? 0 : Demo.progress(job, now);
  job.state = change.next;
  if (job.state === 'active') job.startedAt = now;
  if (job.state === 'canceled') job.endedAt = now;
  Demo.write(Demo.jobsKey, list);
  renderLists(list, now);
  queueStatus.textContent = change.message;
});

window.addEventListener('hashchange', () => {
  queueStatus.textContent = '';
  showView(true);
});

window.addEventListener('storage', event => {
  if (event.key === Demo.settingsKey || event.key === null) refreshDefaults();
  if (event.key === Demo.jobsKey || event.key === null) refreshJobs();
});

refreshDefaults();
showView();
refreshJobs();

window.setInterval(() => {
  const now = Date.now();
  const { list, completed } = Demo.advance(now);
  if (completed) {
    renderLists(list, now);
    return;
  }
  const jobsById = new Map(list.map(job => [job.id, job]));
  for (const row of document.querySelectorAll('[data-state="active"]')) {
    const job = jobsById.get(row.dataset.jobId);
    if (job) updateRowProgress(row, job, now);
  }
}, 500);
