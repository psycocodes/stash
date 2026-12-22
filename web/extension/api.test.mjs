// node --test web/extension
import test from 'node:test';
import assert from 'node:assert';
import { linksFrom, answerState, submitBody, localOrigin, rowLine } from './api.js';

test('selected links: real addresses, once each, written-out ones too', () => {
  const found = linksFrom({
    anchors: [
      { href: 'https://a.example/1', text: 'one' }, { href: 'https://a.example/1', text: 'one again' },
      { href: 'https://a.example/2?x=1', text: 'https://a.example/2…' }, { href: 'ftp://f/x', text: 'file' },
      { href: 'javascript:void 0', text: 'button' }, { href: 'mailto:a@b.c', text: 'mail' }, { href: 'https://page.example/p#n1', text: '[1]' },
    ],
    text: 'see one, https://a.example/2… and (https://b.example/3). also youtu.be/abc and file',
  }, 'https://page.example/p#top');
  assert.deepStrictEqual(found, ['https://a.example/1', 'https://a.example/2?x=1', 'ftp://f/x', 'https://b.example/3', 'https://youtu.be/abc']);
  assert.deepStrictEqual(linksFrom({ text: 'no links here' }), []);
});

test('the answer to a submit becomes a state', () => {
  const skipped = [{ url: 'ftp://x/y', reason: 'unsupported' }];
  assert.deepStrictEqual(answerState({ job: {}, jobs: [{}, {}], skipped }), { state: 'sent', count: 2, skipped });
  assert.deepStrictEqual(answerState({ job: null, jobs: [], skipped }), { state: 'refused', skipped });
  assert.strictEqual(rowLine('unsupported'), 'Not supported');
  assert.strictEqual(rowLine('something new'), 'Something went wrong');
});

test('what is sent', () => {
  const list = 'https://www.youtube.com/watch?v=a&list=b';
  assert.deepStrictEqual(submitBody({ target: { links: [list] } }), { url: list, playlist: false });
  assert.deepStrictEqual(submitBody({ target: { links: [list] }, playlist: true, format: 'audio' }), { url: list, mode: 'audio', playlist: true });
  assert.deepStrictEqual(submitBody({ target: { links: [list, 'https://a.example/'] }, format: 'smallest' }), { text: list + '\nhttps://a.example/', mode: 'video', max_height: 360 });
});

test('the token only goes to this computer', () => {
  assert.strictEqual(localOrigin('http://127.0.0.1:8765/x'), 'http://127.0.0.1:8765');
  assert.strictEqual(localOrigin('http://localhost:1'), 'http://localhost:1');
  for (const a of ['https://127.0.0.1', 'http://127.0.0.1.evil.example', 'http://127.0.0.1@evil.example', 'http://192.168.0.2', 'nonsense'])
    assert.strictEqual(localOrigin(a), null, a);
});
