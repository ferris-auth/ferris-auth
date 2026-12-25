const idleAngle = -22.5;
const station = 45;
const park = angle => idleAngle + station * Math.round((angle - idleAngle) / station);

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
      angle = park(angle);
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
        const travel = speed * Math.abs(speed) / .000192;
        const distance = park(angle + travel) - angle;
        const duration = distance > 0 && speed > 0
          ? Math.min(1200, 2 * distance / speed)
          : Math.min(850, 250 + Math.abs(distance) / .032);
        coast = { start: angle, distance, duration, tangent: speed * duration, elapsed: 0 };
      }
      coast.elapsed = Math.min(coast.duration, coast.elapsed + ms);
      const t = coast.elapsed / coast.duration;
      // Match the incoming speed and come to rest at the selected station.
      angle = coast.start + coast.distance * t * t * (3 - 2 * t)
        + coast.tangent * t * (1 - t) ** 2;
      speed = (6 * coast.distance * t * (1 - t)
        + coast.tangent * (1 - t) * (1 - 3 * t)) / coast.duration;
      if (t === 1) {
        angle = park(angle);
        speed = 0;
        coast = undefined;
      }
    } else if (gap > 0) {
      gap = Math.max(0, gap - ms / 390);
    }
    return { angle: angle % 360, gap, speed };
  };
}
