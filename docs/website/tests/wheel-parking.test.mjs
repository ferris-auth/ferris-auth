import assert from 'node:assert/strict';
import { test } from 'node:test';
import { wheelMotion } from '../brand/motion.js';

const delta = (a, b) => ((b - a + 540) % 360) - 180;
const symmetric = angle => Math.abs((angle + 22.5) % 45) < 1e-8;

test('coast parks at an exact symmetric station before the gate rises', () => {
  for (const ms of [8, 16, 33, 70]) {
    for (const elapsed of [340, 360, 450, 700, 1000, 3100, 8000]) {
      const motion = wheelMotion();
      for (let time = 0; time < elapsed; time += ms) motion(ms, true);
      let previous = motion(0, true);
      for (let time = 0; time < 2100; time += ms) {
        const pose = motion(ms, false);
        assert.ok(Math.abs(delta(previous.angle, pose.angle)) <= ms * .11,
          'parking cannot jump between frames');
        if (pose.gap < previous.gap) {
          assert.ok(symmetric(pose.angle));
          assert.equal(pose.speed, 0);
          assert.equal(pose.angle, previous.angle);
        }
        previous = pose;
      }
      assert.equal(previous.gap, 0);
      assert.ok(symmetric(previous.angle));
    }
  }
});

test('re-entry preserves position and resumes from the current coast speed', () => {
  const motion = wheelMotion();
  for (let i = 0; i < 72; i++) motion(16, true);
  motion(16, false);
  const coasting = motion(100, false);
  assert.notEqual(coasting.speed, 0);
  assert.deepEqual(motion(0, true), coasting);
  const reentered = motion(16, true);
  assert.ok(reentered.speed > coasting.speed);
  const reduced = motion(0, false, true);
  assert.ok(symmetric(reduced.angle));
  assert.equal(reduced.speed, 0);
  assert.equal(reduced.gap, 0);
});

test('departures on both sides of every station move only forward and stop at the next station', () => {
  const center = -22.5;
  for (const ms of [8, 16, 70, 500]) {
    for (let station = 0; station < 10; station++) {
      for (const side of [-1, 1]) {
        const motion = wheelMotion();
        let at = motion(0, true);
        let position = center;
        const leave = center + 45 * station + side * .06;
        while (position < leave || at.speed === 0) {
          const next = motion(1, true);
          position += delta(at.angle, next.angle);
          at = next;
        }
        const remaining = 45 - (((at.angle - center) % 45 + 45) % 45);
        let traveled = 0;
        for (let i = 0; i < 300 && at.gap > 0; i++) {
          const next = motion(ms, false);
          const step = delta(at.angle, next.angle);
          assert.ok(step >= -1e-9, 'a coast frame moved backward');
          assert.ok(next.speed >= 0);
          traveled += step;
          at = next;
        }
        assert.equal(at.gap, 0);
        assert.ok(Math.abs(traveled - remaining) < 1e-7,
          'the wheel must park at the first eligible forward station');
        assert.ok(symmetric(at.angle));
      }
    }
  }
});
