(() => {
  const $ = s => document.querySelector(s);
  const all = s => [...document.querySelectorAll(s)];
  const root = document.documentElement;
  const en = root.lang.startsWith('en');
  const labels = en
    ? ['Open menu', 'Close menu', 'Pause animation', 'Resume animation', 'About me']
    : ['Abrir menú', 'Cerrar menú', 'Pausar animación', 'Reanudar animación', 'Sobre mí'];
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  const header = $('.nav'), nav = $('nav'), hero = $('.hero');
  const sections = all('main section');
  const links = sections.map(s => nav.querySelector('[href="#' + s.id + '"]'));
  const floating = $('.wa-float');
  function add(parent, name, tag = 'div') {
    const el = document.createElement(tag);
    el.className = name;
    parent.append(el);
    return el;
  }

  const menu = add(header, 'menu', 'button');
  nav.before(menu);
  nav.id = 'nav';
  menu.setAttribute('aria-controls', nav.id);
  function setMenu(open) {
    menu.setAttribute('aria-expanded', open);
    menu.setAttribute('aria-label', labels[+open]);
    menu.opened = open;
  }
  setMenu(false);
  menu.onclick = () => setMenu(!menu.opened);
  matchMedia('(max-width: 840px)').onchange = () => setMenu(false);
  document.addEventListener('keydown', e => {
    if (menu.opened && e.key === 'Escape') {
      setMenu(false);
      menu.focus();
    }
  });
  document.addEventListener('click', e => {
    if (menu.opened && e.target !== menu) setMenu(false);
  });

  const sky = add(document.body, 'cielo');
  const far = add(sky, 'fondo'), stars = add(sky, 'estrellas');
  const lens = add(hero, 'lente');
  lens.setAttribute('aria-hidden', 'true');
  add(lens, 'disco');
  const dust = add(lens, 'polvo', 'canvas');
  const ctx = dust.getContext('2d');
  const bar = add(hero, 'coordenadas');
  const eyebrow = $('.eyebrow');
  const [role, place] = eyebrow.textContent.split(' · ');
  if (place) {
    eyebrow.textContent = role;
    add(bar, 'lugar', 'span').textContent = place;
  }
  const down = add(bar, 'bajar', 'a');
  down.href = '#sobre-mi';
  down.setAttribute('aria-label', labels[4]);
  const pause = add(bar, 'pausa', 'button');
  for (const a of all('.proyecto a')) {
    const frame = add(a, 'captura');
    frame.append(a.firstElementChild);
    a.prepend(frame);
  }

  const observer = new IntersectionObserver(entries => {
    for (const e of entries) if (e.isIntersecting) reveal(e.target);
  }, { rootMargin: '40px' });
  function reveal(el) {
    observer.unobserve(el);
    el.classList.remove('pending');
    el.classList.add('is-visible');
  }
  for (const el of all('.reveal')) {
    if (reduced.matches) reveal(el);
    else {
      el.classList.add('pending');
      observer.observe(el);
    }
  }
  document.addEventListener('focusin', e => {
    if (menu.opened && e.target !== menu && !nav.contains(e.target)) setMenu(false);
    const item = e.target.closest('.pending');
    if (item) reveal(item);
  });

  // Proyección en las coordenadas de la lente (800 × 500).
  let seed = 417;
  const random = () => (seed = seed * 16807 % 2147483647) / 2147483647;
  const grains = Array.from({length: 176}, (_, i) => ({
    age: random(), angle: random() * 6.28, speed: .08 + random() * .12,
    size: .45 + random() ** 3 * 1.55, tilt: i % 3 ? .16 + random() * .17 : .7 + random() * .35
  }));
  // Una sola textura de luz para todos los granos y los nudos de plasma.
  const spark = document.createElement('canvas');
  spark.width = spark.height = 64;
  const light = spark.getContext('2d');
  if (light) {
    const halo = light.createRadialGradient(32,32,0,32,32,32);
    halo.addColorStop(0, '#fff');
    halo.addColorStop(.1, '#fff7c4');
    halo.addColorStop(.22, '#ffba44ad');
    halo.addColorStop(.5, '#ff770532');
    halo.addColorStop(1, '#ff680000');
    light.fillStyle = halo;
    light.fillRect(0,0,64,64);
  }
  let time = 0, previous = 0, raf, paused = false, visible = false, width;
  function paint() {
    if (dust.width !== width) {
      dust.width = width;
      dust.height = Math.round(width * .625);
      ctx.scale(width / 800, width / 800);
    }
    ctx.clearRect(0, 0, 800, 500);
    // La cara lejana queda oculta tras el horizonte.
    for (let i = 0; i < 9; i++) {
      const r = 165 + i * 19;
      const a = time * (1.65 - i * .12) + i * 2.4;
      const y = Math.sin(a);
      if (y <= 0) continue;
      ctx.globalAlpha = Math.min(1, y * 4);
      ctx.drawImage(spark, 400 + r * Math.cos(a) - 48, 247 + y * r * .205 - 12, 96, 24);
    }
    for (const g of grains) {
      const age = (g.age + time * g.speed) % 1;
      const r = 395 - 284 * age;
      const a = g.angle + age * (4 + age * 8);
      const x = r * Math.cos(a), y = r * Math.sin(a) * g.tilt;
      if (x*x + y*y < 13800 && y < 28 || Math.abs(y) > 245) continue;
      const opacity = Math.min(1, age * 6, (1-age) * 9, (245-Math.abs(y)) / 48);
      ctx.globalAlpha = .8 * opacity;
      ctx.strokeStyle = '#ffac47';
      ctx.lineWidth = g.size;
      ctx.beginPath();
      ctx.ellipse(400, 247, r, r * g.tilt, 0, a - .024 * g.size, a);
      ctx.stroke();
      if (g.size < 1.1) continue;
      ctx.globalAlpha = opacity;
      const s = g.size * 7;
      ctx.drawImage(spark, 400+x-s, 247+y-s, s*2, s*2);
    }
  }
  function tick(now) {
    if (!still()) raf = requestAnimationFrame(tick);
    if (now - previous < 1000 / 30) return;
    if (!still()) time += Math.min(80, now - previous) / 1000;
    previous = now;
    paint();
  }
  const still = () => paused || reduced.matches;
  function sync() {
    pause.title = labels[paused ? 3 : 2];
    pause.setAttribute('aria-label', pause.title);
    root.classList.toggle('quiet', paused);
    root.classList.toggle('hidden', document.hidden);
    const running = visible && !document.hidden && !still();
    lens.classList.toggle('active', running);
    cancelAnimationFrame(raf);
    if (visible && !document.hidden && ctx && (running || dust.width !== width)) {
      previous = running ? performance.now() : 0;
      raf = requestAnimationFrame(tick);
    }
    if (still()) all('.pending').forEach(reveal);
    if (reduced.matches) stars.style.transform = far.style.transform = '';
    queue();
  }
  pause.onclick = () => { paused = !paused; sync() };
  new IntersectionObserver(([e]) => {
    visible = e.isIntersecting;
    sync();
  }).observe(lens);
  document.addEventListener('visibilitychange', sync);
  reduced.addEventListener('change', sync);

  // Lecturas de geometría solo al cambiar el tamaño.
  let stops = [], bottom, last, overlaps = [], frame, current, mx = 0, my = 0;
  function update() {
    frame = 0;
    const y = Math.max(scrollY, 0);
    let index = stops.filter(top => top <= y).length - 1;
    if (y >= bottom - 2) {
      const target = sections.findIndex(s => '#' + s.id === location.hash);
      index = target >= last ? target : links.length - 1;
    }
    if (current !== index) {
      links[current]?.removeAttribute('aria-current');
      links[index]?.setAttribute('aria-current', 'location');
      current = index;
    }
    header.classList.toggle('compact', y > 36);
    floating.classList.toggle('oculta', overlaps.some(([a,b]) => y >= a && y <= b));
    if (still()) return;
    const move = (x, h) => 'translate3d(' + x + 'px,' + h + 'px,0)';
    stars.style.transform = move(mx * 28, my * 24 - y * .12);
    far.style.transform = move(mx * 10, my * 8 - y * .04);
  }
  function queue() {
    if (!frame && !document.hidden) frame = requestAnimationFrame(update);
  }
  function measure() {
    const h = header.offsetHeight;
    const tops = sections.map(s => s.offsetTop);
    stops = tops.map(t => t - Math.max(innerHeight * .3, h + 12));
    bottom = Math.max(1, root.scrollHeight - innerHeight);
    last = tops.filter(t => t - h < bottom - 2).length;
    const box = floating.getBoundingClientRect();
    overlaps = [...all('.cta .btn'),pause].map(el => el.getBoundingClientRect())
      .filter(r => r.right > box.left - 6)
      .map(r => [scrollY + r.top - box.bottom - 22, scrollY + r.bottom - box.top + 6]);
    width = Math.min(1600, Math.round(dust.clientWidth * Math.min(devicePixelRatio, 2)));
    if (still() && dust.width !== width) sync();
    sky.style.setProperty('--viaje', Math.ceil(bottom * .12) + 'px');
    queue();
  }
  addEventListener('pointermove', e => {
    if (still() || e.pointerType !== 'mouse') return;
    mx = .5 - e.clientX / innerWidth;
    my = .5 - e.clientY / innerHeight;
    queue();
  }, {passive: true});
  addEventListener('scroll', queue, {passive: true});
  addEventListener('hashchange', queue);
  addEventListener('resize', measure);
  new ResizeObserver(measure).observe(document.body);
  measure();
  sync();
})();
