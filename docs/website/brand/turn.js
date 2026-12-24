export function attachWheel(advance, wheelColors, browser = globalThis) {
  const { document, window } = browser;
  const control = document.querySelector('#wheel-control');
  const rotor = document.querySelector('#rotor');
  const gate = document.querySelector('#boardingGate');
  const cabin = document.querySelector('#cabinScale');
  const lights = [document.querySelector('#cabinLight'), document.querySelector('#rimLight')];
  const pods = [...rotor.querySelectorAll('[data-station]')];
  const reduce = browser.matchMedia('(prefers-reduced-motion: reduce)');
  let hovering = false;
  let latched = false;
  let paused = false;
  let frame = 0;
  let previous = 0;
  function draw(pose) {
    const { angle, gap } = pose;
    rotor.setAttribute('transform', 'rotate(' + angle + ' 240 208)');
    const ease = gap * gap * (3 - 2 * gap);
    gate.setAttribute('transform', 'translate(240 ' + (400 + 51 * ease) + ')');
    cabin.setAttribute('transform','scale(' + (1 + .26 * ease) + ')');
    for (const light of lights) light.setAttribute('opacity', String(gap * gap));
    for (const pod of pods) {
      pod.setAttribute('transform', 'rotate(' + (-angle - Number(pod.dataset.station)) + ')');
    }
  }
  const wantsMotion = () => latched || (hovering && !paused);
  function tick(now) {
    const spin = wantsMotion();
    const pose = advance(previous ? now - previous : 0, spin, reduce.matches);
    previous = now;
    draw(pose);
    if (!reduce.matches && (spin || pose.gap > 0 || pose.speed > 0)) {
      frame = browser.requestAnimationFrame(tick);
    } else {
      frame = previous = 0;
    }
  }
  function update() {
    control.setAttribute('aria-pressed', String(latched));
    if (reduce.matches) {
      if (frame) browser.cancelAnimationFrame(frame);
      frame = previous = 0;
      draw(advance(0, wantsMotion(), true));
    } else if (!frame) {
      frame = browser.requestAnimationFrame(tick);
    }
  }
  control.addEventListener('pointerenter', event => {
    if (event.pointerType === 'mouse') hovering = true;
    update();
  });
  control.addEventListener('pointerleave', () => {
    hovering = paused = false;
    update();
  });
  control.addEventListener('click', () => {
    latched = !latched;
    paused = !latched;
    update();
  });
  control.addEventListener('keydown', event => {
    if (event.key === 'Escape') {
      latched = false;
      paused = true;
      update();
    }
  });
  reduce.addEventListener('change', update);

  const themed = [];
  for (const element of control.querySelectorAll('svg [fill], svg [stroke], svg [stop-color]')) {
    for (const attribute of ['fill', 'stroke', 'stop-color']) {
      const original = element.getAttribute(attribute);
      if (original && wheelColors[original]) themed.push([element, attribute, original]);
    }
  }
  function paintTheme() {
    const dark = document.documentElement.dataset.theme === 'dark';
    for (const [element, attribute, original] of themed) {
      element.setAttribute(attribute, dark ? wheelColors[original] : original);
    }
  }
  window.addEventListener('themechange', paintTheme);
  paintTheme();
}
