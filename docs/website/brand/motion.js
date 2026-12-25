const idleAngle = -22.5;
const station = 45;
const forwardStation = angle => idleAngle + station * Math.ceil((angle - idleAngle) / station);

export function wheelMotion() {
  let angle = idleAngle;
  let speed = 0;
  let gap = 0;
  let coast;
  return (elapsed, spin, reduced = false) => {
    const ms = Math.max(0, Math.min(elapsed, 70));
    if (reduced) {
      coast = undefined;
      speed = 0;
      angle = forwardStation(angle);
      gap = spin ? 1 : 0;
    } else if (spin) {
      coast = undefined;
      if (gap < 1) {
        gap = Math.min(1, gap + ms / 340);
      } else {
        const next = Math.min(.054, speed + ms * .00014);
        angle += (speed + next) * ms / 2;
        speed = next;
      }
    } else if (coast || speed !== 0) {
      if (!coast) {
        const ahead = forwardStation(angle);
        const target = ahead > angle ? ahead : ahead + station;
        const distance = target - angle;
        // This bound keeps the cubic's starting tangent at most twice its distance.
        const duration = Math.min(1500, 2 * distance / speed);
        coast = { start: angle, target, distance, duration, tangent: speed * duration, elapsed: 0 };
      }
      coast.elapsed = Math.min(coast.duration, coast.elapsed + ms);
      const t = coast.elapsed / coast.duration;
      const tail = 1 - t;
      const next = coast.start + coast.distance * t * t * (3 - 2 * t)
        + coast.tangent * t * tail ** 2;
      angle = Math.min(coast.target, Math.max(angle, next));
      speed = tail * (coast.tangent * tail
        + t * (6 * coast.distance - 2 * coast.tangent)) / coast.duration;
      if (t === 1) {
        angle = coast.target;
        speed = 0;
        coast = undefined;
      }
    } else if (gap > 0) {
      gap = Math.max(0, gap - ms / 390);
    }
    return { angle: angle % 360, gap, speed };
  };
}
