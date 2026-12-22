#!/usr/bin/env node
// Builds the stash browser extension for Chromium and Firefox from this one folder, and zips the web app.
//   node web/extension/build.mjs <outDir>      (keep outDir outside the repo: builds are never committed)
// The two manifests differ only in how the background runs: Chromium takes a service worker, Firefox
// takes an event page plus its add-on id. outDir gets a folder to load and a zip for each.
import { readFileSync, writeFileSync, mkdirSync, mkdtempSync, cpSync, rmSync } from 'node:fs';
import { join, dirname, resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..', '..');
if (!process.argv[2]) { console.error('usage: node web/extension/build.mjs <outDir>'); process.exit(2) }
const out = resolve(process.argv[2]);
const gradle = readFileSync(join(root, 'app', 'build.gradle.kts'), 'utf8');
const version = (gradle.match(/versionName\s*=\s*"([0-9.]+)"/) || [])[1];
if (!version) throw new Error('versionName not found in app/build.gradle.kts');

const FILES = ['api.js', 'background.js', 'popup.html', 'popup.css', 'popup.js', 'options.html', 'options.css', 'options.js', 'icons', 'fonts'];
const base = {
  manifest_version: 3,
  name: 'stash',
  short_name: 'stash',
  version,
  description: 'Stash away the internet: send a page or links to stash on this computer.',
  icons: { 16: 'icons/icon-16.png', 32: 'icons/icon-32.png', 48: 'icons/icon-48.png', 128: 'icons/icon-128.png' },
  action: { default_title: 'stash', default_popup: 'popup.html', default_icon: { 16: 'icons/icon-16.png', 32: 'icons/icon-32.png' } },
  options_ui: { page: 'options.html', open_in_tab: true },
  permissions: ['activeTab', 'contextMenus', 'scripting', 'storage'],
  host_permissions: ['http://127.0.0.1/*', 'http://localhost/*'],
};
const targets = {
  chromium: { ...base, background: { service_worker: 'background.js', type: 'module' }, minimum_chrome_version: '116' },
  firefox: {
    ...base,
    background: { scripts: ['background.js'], type: 'module' },
    browser_specific_settings: { gecko: { id: 'stash@psycocodes', strict_min_version: '115.0', data_collection_permissions: { required: ['none'] } } },
  },
};

function zip(dir, file) {
  rmSync(file, { force: true });
  execFileSync('zip', ['-q', '-r', '-X', '-9', file, '.'], { cwd: dir, stdio: 'inherit' });
}
mkdirSync(out, { recursive: true });
const tmp = mkdtempSync(join(tmpdir(), 'stash-ext-'));
try {
  for (const [name, manifest] of Object.entries(targets)) {
    const dir = join(out, `stash-extension-${name}`);
    rmSync(dir, { recursive: true, force: true });
    mkdirSync(dir);
    for (const f of FILES) cpSync(join(here, f), join(dir, f), { recursive: true });
    writeFileSync(join(dir, 'manifest.json'), JSON.stringify(manifest, null, 2) + '\n');
    const file = join(out, `stash-extension-${name}-${version}.zip`);
    zip(dir, file);
    console.log(dir);
    console.log(file);
  }
  // The web app: everything under web/app except notes (*.md).
  const app = join(root, 'web', 'app'), dir = join(tmp, 'web');
  cpSync(app, dir, { recursive: true, filter: s => !s.endsWith('.md') });
  const file = join(out, `stash-web-${version}.zip`);
  zip(dir, file);
  console.log(file);
} finally { rmSync(tmp, { recursive: true, force: true }) }
