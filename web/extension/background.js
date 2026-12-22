// The right-click menu and the toolbar badge. A failed or partly skipped send is kept for the next popup
// (storage.session: it goes when the browser closes).
import { send, selection, linksFrom } from './api.js';
const api = globalThis.browser || globalThis.chrome;

const WEB = ['http://*/*', 'https://*/*'];
function menus() {
  api.contextMenus.removeAll(() => {
    api.contextMenus.create({ id: 'link', title: 'stash link', contexts: ['link'] });
    api.contextMenus.create({ id: 'selection', title: 'stash selected links', contexts: ['selection'] });
    api.contextMenus.create({ id: 'page', title: 'stash page', contexts: ['page'], documentUrlPatterns: WEB });
  });
}
api.runtime.onInstalled.addListener(menus);
api.runtime.onStartup.addListener(menus);

const TIPS = { unpaired: 'not connected', down: 'not running', token: 'needs a new token', refused: "can't use this link", nolink: 'no link in the selection', error: 'something went wrong' };

let clearing;
function badge(text, background, colour) {
  api.action.setBadgeBackgroundColor({ color: background });
  api.action.setBadgeTextColor({ color: colour });
  api.action.setBadgeText({ text });
  clearTimeout(clearing);
  clearing = setTimeout(() => api.action.setBadgeText({ text: '' }), 4000);
}
const sent = count => { badge(String(count), '#2b2b2b', '#F2F2F0'); api.action.setTitle({ title: 'stash' }) };

async function report(outcome, request) {
  if (outcome.state === 'sent') sent(outcome.count);
  else {
    badge('!', '#FF8A80', '#0e0e0e');
    api.action.setTitle({ title: 'stash: ' + TIPS[outcome.state] });
  }
  if (outcome.state !== 'sent' || outcome.skipped.length) await api.storage.session.set({ last: { outcome, request } });
}

api.contextMenus.onClicked.addListener(async (click, tab) => {
  let target;
  if (click.menuItemId === 'link') target = { links: [click.linkUrl] };
  else if (click.menuItemId === 'page') target = { links: [click.pageUrl] };
  else if (click.menuItemId === 'selection') {
    const found = await selection(tab.id, click.frameId);
    if (!found) target = { text: click.selectionText };
    else {
      const links = linksFrom(found, click.frameUrl || click.pageUrl);
      if (!links.length) return report({ state: 'nolink', skipped: [] });
      target = { links };
    }
  } else return;
  const request = { target };
  await report(await send(request), request);
});

// The popup sends on its own and only asks for the badge, which must outlive it.
api.runtime.onMessage.addListener(message => { if (message?.sent) sent(message.sent) });
