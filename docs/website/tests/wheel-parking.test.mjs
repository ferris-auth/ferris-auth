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
      for (let time = 0; time < 1700; time += ms) {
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
