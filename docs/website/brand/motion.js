export function wheelMotion() {
  let angle = -22.5;
  let speed = 0;
  let gap = 0;
  return (elapsed, spin, reduced = false) => {
    const ms = Math.max(0, Math.min(elapsed, 70));
    if (reduced) {
      speed = 0;
      gap = spin ? 1 : 0;
    } else if (spin && gap < 1) {
      gap = Math.min(1, gap + ms / 340);
    } else if (spin || speed > 0) {
      const next = spin ? Math.min(.054, speed + ms * .00014) : Math.max(0, speed - ms * .000096);
      angle = (angle + (speed + next) * ms / 2) % 360;
      speed = next;
    } else if (gap > 0) {
      gap = Math.max(0, gap - ms / 390);
    }
    return { angle, gap, speed };
  };
}
