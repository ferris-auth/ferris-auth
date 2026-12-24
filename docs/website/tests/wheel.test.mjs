import assert from 'node:assert/strict';
import { test } from 'node:test';
import { wheelMotion } from '../brand/motion.js';
import { attachWheel } from '../brand/turn.js';
import { Element, emit, page } from './dom.mjs';

test('wheel opens before rotating, caps elapsed time and speed, and coasts before closing', () => {
  const advance = wheelMotion();
  const initial = advance(-70, true);
  assert.equal(initial.gap, 0);
  assert.equal(initial.angle, -22.5);
  assert.equal(advance(7000, true).gap, 70 / 340);
  for (let index = 0; index < 15; index++) advance(70, true);
  const turning = advance(70, true);
  assert.equal(turning.gap, 1);
  assert.equal(turning.speed, .054);
  assert.notEqual(turning.angle, initial.angle);
  assert.equal(advance(70, false).gap, 1);
  for (let index = 0; index < 16; index++) advance(70, false);
  const resting = advance(70, false);
  assert.equal(resting.speed, 0);
  assert.equal(resting.gap, 0);
  assert.equal(advance(70, true, true).angle, resting.angle);
  assert.equal(advance(0, false, true).gap, 0);
});


test('wheel supports pointer, button, Escape and reduced motion with themed upright cabins', () => {
  const media = Object.assign(new EventTarget(), { matches: false });
  const callbacks = new Map();
  let id = 0;
  let now = 1;
  const p = page({
    matchMedia: () => media,
    requestAnimationFrame(fn) { callbacks.set(++id, fn); return id; },
    cancelAnimationFrame: id => callbacks.delete(id),
  });
  function frames(count) {
    for (let i = 0; i < count && callbacks.size; i++) {
      const [[id, fn]] = callbacks;
      callbacks.delete(id);
      fn(now += 70);
    }
  }
  const els = p.elements;
  for (const name of ['wheel-control', 'rotor', 'boardingGate', 'cabinScale', 'cabinLight', 'rimLight']) {
    els['#' + name] = new Element();
  }
  const control = els['#wheel-control'];
  const pod = new Element('[data-station]');
  pod.dataset.station = '45';
  els['#rotor'].append(pod);
  const themed = new Element('svg [fill], svg [stroke], svg [stop-color]');
  themed.setAttribute('fill', '#aaa');
  themed.setAttribute('stroke', '#123');
  control.append(themed);
  attachWheel(wheelMotion(), { '#aaa': '#bbb' }, p.browser);
  assert.equal(themed.getAttribute('fill'), '#aaa');
  p.document.documentElement.dataset.theme = 'dark';
  emit(p.window, 'themechange');
  assert.equal(themed.getAttribute('fill'), '#bbb');
  assert.equal(themed.getAttribute('stroke'), '#123');
  emit(control, 'pointerenter', { pointerType: 'touch' });
  frames(1);
  assert.equal(callbacks.size, 0);
  assert.equal(els['#rotor'].getAttribute('transform'), 'rotate(-22.5 240 208)');
  assert.equal(pod.getAttribute('transform'), 'rotate(-22.5)');
  emit(control, 'pointerenter', { pointerType: 'mouse' });
  frames(10);
  assert.equal(els['#cabinLight'].getAttribute('opacity'), '1');
  assert.notEqual(els['#rotor'].getAttribute('transform'), 'rotate(-22.5 240 208)');
  emit(control, 'click');
  emit(control, 'pointerleave');
  assert.equal(control.getAttribute('aria-pressed'), 'true');
  emit(control, 'keydown', { key: 'ArrowDown' });
  assert.equal(control.getAttribute('aria-pressed'), 'true');
  emit(control, 'keydown', { key: 'Escape' });
  frames(30);
  assert.equal(control.getAttribute('aria-pressed'), 'false');
  assert.equal(els['#boardingGate'].getAttribute('transform'), 'translate(240 400)');
  assert.equal(callbacks.size, 0);
  emit(control, 'click');
  media.matches = true;
  emit(media, 'change');
  assert.equal(callbacks.size, 0);
  assert.equal(els['#cabinScale'].getAttribute('transform'), 'scale(1.26)');
  emit(control, 'click');
  assert.equal(els['#rimLight'].getAttribute('opacity'), '0');
});
