// node --test web/test
import test from 'node:test';
import assert from 'node:assert/strict';
import { layoutOf, goLabel, videoInList, tabAt, pillShape, approach, failure, captionsNote, playlistRow, transitions, messageFor, sounder, stageText } from '../app/src/logic.js';

test('layout classes from the UX guide sizes', () => {
  const at = (w, h) => { const l = layoutOf(w, h); return l.cls + (l.rail ? ' rail' : ' bar') };
  assert.equal(at(378, 820), 'phone bar');
  assert.equal(at(820, 378), 'short rail');
  assert.equal(at(915, 412), 'short rail');
  assert.equal(at(600, 960), 'medium bar');
  assert.equal(at(720, 1280), 'medium bar');
  assert.equal(at(800, 1280), 'medium bar');
  assert.equal(at(673, 841), 'medium bar');
  assert.equal(at(839, 600), 'medium rail');
  assert.equal(at(840, 1180), 'wide rail');
  assert.equal(at(1024, 600), 'wide rail');
  assert.equal(at(1280, 800), 'wide rail');
});

test('the button counts links, and knows a video inside a list', () => {
  assert.equal(goLabel(0), 'stash');
  assert.equal(goLabel(1), 'stash');
  assert.equal(goLabel(2), 'stash 2 links');
  assert.equal(goLabel(104), 'stash 104 links');
  assert.ok(videoInList('https://www.youtube.com/watch?v=a&list=b'));
  assert.ok(!videoInList('https://www.youtube.com/playlist?list=b'));
});

test('nav drag maths', () => {
  assert.equal(tabAt(0, 10, 80), 0);
  assert.equal(tabAt(10 + 80 * 2.5, 10, 80), 2);
  assert.equal(tabAt(9999, 10, 80), 3);
  const still = pillShape(0, 0), fast = pillShape(50, 0), down = pillShape(0, 1);
  assert.deepEqual(still, { along: 1, across: 1 });
  assert.ok(fast.along > 1.4 && fast.across < .85);
  assert.ok(Math.abs(down.along - .86) < 1e-9);
  assert.ok(approach(0, 1, 17.3, 1) > .999);
});

test('failures and captions', () => {
  assert.equal(failure({ error_code: 'sign_in' }).act, 'open');
  assert.equal(failure({ error_code: 'folder_lost' }, false).act, 'folder');
  assert.equal(failure({ error_code: 'folder_lost' }, true).act, 'retry');
  assert.equal(failure({ error_code: 'new word', error: 'boom\nmore' }).detail, 'boom');
  assert.equal(captionsNote(['en']), 'Saved without English captions');
  assert.equal(captionsNote(['en', 'fr', 'de']), 'Saved without 3 captions');
  assert.equal(captionsNote([]), '');
});

test('playlist rows', () => {
  const p = (state, items, error_code) => playlistRow({ state, items, error_code }).line;
  assert.equal(p('running', { total: 0, saved: 0, failed: 0 }), 'Reading the playlist');
  assert.equal(p('running', { total: 40, saved: 12, failed: 0 }), '12/40');
  assert.equal(p('queued', { total: 40, saved: 0, failed: 0 }), 'Waiting, 40 items');
  assert.equal(p('done', { total: 40, saved: 38, failed: 2 }), '38 of 40 saved, 2 failed');
  assert.equal(p('done', { total: 40, saved: 40, failed: 0 }), '40 saved');
  assert.equal(p('failed', { total: 40, saved: 0, failed: 40 }), 'None of the 40 could be saved');
  assert.equal(p('failed', { total: 0, saved: 0, failed: 0 }), 'Nothing to save in this playlist');
});

test('finished downloads become one message', () => {
  const seen = new Map(), j = (id, state, extra) => ({ id, state, title: 't' + id, url: 'https://a.example/' + id, ...extra });
  // Already finished when the app opened: nothing to say.
  assert.deepEqual(transitions(seen, [j(1, 'done'), j(2, 'running'), j(3, 'running'), j(4, 'running')]), { done: [], failed: [] });
  const t = transitions(seen, [j(1, 'done'), j(2, 'done'), j(3, 'done'), j(4, 'running'), j(5, 'done', { parent: 4 })]);
  assert.equal(t.done.length, 2);
  assert.deepEqual(messageFor(t.done, [], () => 'YouTube'), { title: '2 saved', sub: 't2 and 1 more', to: 'job/2' });
  assert.equal(messageFor([j(2, 'done')], [], () => 'YouTube').sub, 'Saved to YouTube');
  assert.equal(messageFor([], [j(1, 'failed'), j(2, 'failed')], () => '').title, '2 need you');
  assert.equal(messageFor([], [j(1, 'failed', { error_code: 'network' })], () => '').sub, 'No connection');
});

test('sounds that land together are one', () => {
  let clock = 0; const played = [], timers = [];
  const later = (fn, ms) => timers.push({ fn, at: clock + ms });
  const run = to => { for (;;) { timers.sort((a, b) => a.at - b.at); if (!timers.length || timers[0].at > to) break; const t = timers.shift(); clock = t.at; t.fn() } clock = to };
  const s = sounder(n => played.push(n), later, () => clock);
  s('done'); s('fail'); s('all-done'); run(400);
  assert.deepEqual(played, ['fail']);
  s('done'); run(1000);
  assert.deepEqual(played, ['fail']);
  s('all-done'); run(5000);
  assert.deepEqual(played, ['fail', 'all-done']);
});

test('the step is a count, and audio only has three of them', () => {
  assert.equal(stageText({ stage: 'audio' }), 'Sound, step 3 of 5');
  assert.equal(stageText({ stage: 'audio', options: { mode: 'audio' } }), 'Sound, step 2 of 3');
  assert.equal(stageText({}), '');
});
