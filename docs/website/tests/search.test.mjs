import assert from 'node:assert/strict';
import { test } from 'node:test';
import attachTheme from '../static/theme.js';
import attachUI from '../static/ui.js';
import { Element, emit, page } from './dom.mjs';

test('search loads once, ranks titles, navigates with keys and closes from backdrop', async () => {
  const rows = [
    { title: 'Setup', text: 'A'.repeat(40) + ' **token** example', url: '/setup/' },
    { title: 'Tokens', text: 'An overview', url: '/tokens/' },
    { title: 'Limits', text: 'Some rules', url: '/limits/' },
  ];
  let fetches = 0;
  const p = page({ fetch: async path => {
    assert.equal(path, '/search.json');
    fetches++;
    return { json: async () => rows };
  }});
  p.browser.matchMedia = () => Object.assign(new EventTarget(), { matches: false });
  const input = new Element('INPUT');
  const results = new Element();
  const dialog = new Element('DIALOG');
  const find = new Element('BUTTON');
  Object.assign(p.elements, { '#theme': new Element(), '#query': input, '#results': results,
    '#find': find, dialog });
  attachTheme(p.browser);
  attachUI(p.browser);
  emit(p.document, 'DOMContentLoaded');
  input.oninput();
  input.value = ' TOKEN ';
  await find.click();
  assert.equal(dialog.open, true);
  assert.equal(input.selected, true);
  assert.deepEqual(results.children.map(link => link.href), ['/tokens/', '/setup/']);
  assert.match(results.children[1].children[0].textContent, /^…[^*]+token/);
  const [first, last] = results.children;
  const target = new EventTarget();
  const dispatch = (key, element) => {
    const event = new Event('keydown', { cancelable: true });
    Object.defineProperty(event, 'target', { get: () => element });
    p.document.dispatchEvent(Object.assign(event, { key }));
    return event.defaultPrevented;
  };
  assert.equal(dispatch('ArrowDown', input), true);
  assert.equal(first.focused, true);
  assert.equal(dispatch('ArrowUp', input), true);
  assert.equal(last.focused, true);
  dispatch('Enter', input);
  assert.equal(first.clicked, true);
  input.value = 'no-result';
  input.oninput();
  assert.equal(results.textContent, 'No matching guides.');
  dialog.onclick({ target });
  assert.equal(dialog.open, true);
  dialog.onclick({ target: dialog });
  assert.equal(dialog.open, false);
  dispatch('/', input);
  assert.equal(dialog.open, true);
  assert.equal(fetches, 1);
});
