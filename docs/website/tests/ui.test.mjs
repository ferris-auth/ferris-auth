import assert from 'node:assert/strict';
import { test } from 'node:test';
import attachTheme from '../static/theme.js';
import attachUI from '../static/ui.js';
import { Element, emit, page } from './dom.mjs';

function fixture({ storage, clipboard, fetch } = {}) {
  const media = Object.assign(new EventTarget(), { matches: false });
  const p = page({
    matchMedia: () => media, localStorage: storage, navigator: { clipboard }, fetch,
    setTimeout: fn => { p.expire = fn; },
  });
  const icon = new Element('LINK');
  const logo = new Element('IMG');
  const nav = new Element();
  const toggle = new Element('BUTTON');
  const copy = new Element('BUTTON');
  const code = Object.assign(new Element('CODE'), { textContent: 'cargo test' });
  const glyph = new Element('SVG');
  copy.firstChild = glyph;
  copy.closest = () => ({ querySelector: () => code });
  toggle.setAttribute('aria-controls', 'nav');
  Object.assign(p.elements, {
    '[data-brand-icon]': [icon, logo], '[aria-controls]': [toggle], '.copy': [copy],
    '#nav': nav, '#theme': new Element(), '#find': new Element(), dialog: new Element(),
    '#query': new Element(), '#results': new Element(),
  });
  attachTheme(p.browser);
  attachUI(p.browser);
  assert.equal(p.document.documentElement.dataset.theme, storage?.getItem('theme') ?? 'light');
  emit(p.document, 'DOMContentLoaded');
  return Object.assign(p, { media, icon, logo, nav, toggle, copy, code, glyph });
}

test('theme restores explicit choice, falls back to system, and updates both icons', () => {
  const settings = new Map([['theme', 'dark']]);
  const p = fixture({ storage: {
    getItem: key => settings.get(key), setItem: (key, value) => settings.set(key, value),
  }});
  const theme = p.elements['#theme'];
  assert.equal(theme.value, 'dark');
  assert.equal(p.icon.getAttribute('href'), '/assets/wheel/dark.svg');
  assert.equal(p.logo.getAttribute('src'), '/assets/wheel/dark.svg');
  theme.value = 'system';
  theme.onchange();
  assert.equal(settings.get('theme'), 'system');
  assert.equal(p.document.documentElement.dataset.theme, 'light');
  p.media.matches = true;
  emit(p.media, 'change');
  assert.equal(p.document.documentElement.dataset.theme, 'dark');
  p.toggle.click();
  assert.equal(p.toggle.getAttribute('aria-expanded'), 'true');
  emit(p.document, 'keydown', { key: 'Escape' });
  assert.equal(p.toggle.getAttribute('aria-expanded'), 'false');
});

test('clipboard state resets and denied storage, clipboard and search degrade gracefully', async () => {
  const p = fixture({ clipboard: { writeText: async text => { assert.equal(text, 'cargo test'); } } });
  assert.equal(p.elements['#theme'].value, 'system');
  p.elements['#theme'].value = 'light';
  p.elements['#theme'].onchange();
  await p.copy.click();
  assert.equal(p.copy.getAttribute('aria-label'), 'Copied');
  assert.equal(p.copy.dataset.ok, '');
  p.expire();
  assert.equal(p.copy.children[0], p.glyph);
  assert.equal(p.copy.getAttribute('aria-label'), 'Copy code');
  assert.equal('ok' in p.copy.dataset, false);
  await fixtureFallback(p);
});

async function fixtureFallback(p) {
  const denied = fixture();
  denied.window.getSelection = () => ({
    selectAllChildren: target => { denied.selected = target; },
  });
  await denied.copy.click();
  assert.equal(denied.selected, denied.code);
  await p.elements['#find'].click();
  assert.equal(p.elements['#results'].textContent, 'Search unavailable. Browse the Docs menu.');
}
