(() => {
  const $ = s => document.querySelector(s);
  const header = $('.nav');
  const nav = $('nav');
  const links = [...nav.children];
  const sections = links.map(a => $(a.hash));
  const hero = $('.hero');
  const title = $('h1');
  const motion = matchMedia('(prefers-reduced-motion: reduce)');
  const mobile = matchMedia('(max-width: 840px)');
  const canObserve = 'IntersectionObserver' in window;

  const ending = title.textContent.match(/tu negocio[.!]?$/i);
  if (ending) {
    const accent = document.createElement('span');
    accent.textContent = ending[0];
    title.replaceChildren(title.textContent.slice(0, ending.index), accent);
  }

  // Si falta JS, la navegación sigue disponible en una segunda fila.
  const menu = document.createElement('button');
  menu.className = 'menu';
  menu.type = 'button';
  nav.id = 'navegacion';
  menu.setAttribute('aria-controls', nav.id);
  nav.before(menu);
  const open = () => menu.getAttribute('aria-expanded') === 'true';
  function setMenu(active) {
    menu.setAttribute('aria-expanded', String(active));
    menu.setAttribute('aria-label', active ? 'Cerrar menú' : 'Abrir menú');
  }
  setMenu(false);
  menu.onclick = () => setMenu(!open());
  mobile.addEventListener('change', () => setMenu(false));
  document.addEventListener('keydown', e => {
    if (open() && e.key === 'Escape') {
      setMenu(false);
      menu.focus();
    }
  });
  document.addEventListener('click', e => {
    if (open() && !menu.contains(e.target)) setMenu(false);
  });

  const reveals = document.querySelectorAll('.reveal');
  const revealObserver = canObserve && new IntersectionObserver(entries => {
    for (const e of entries) if (e.isIntersecting) reveal(e.target);
  });
  function reveal(el) {
    if (revealObserver) revealObserver.unobserve(el);
    el.classList.remove('pending');
    el.classList.add('is-visible');
  }
  for (const el of reveals) {
    if (!revealObserver || motion.matches) reveal(el);
    else {
      el.classList.add('pending');
      revealObserver.observe(el);
    }
  }
  document.addEventListener('focusin', e => {
    if (open() && e.target !== menu && !nav.contains(e.target)) setMenu(false);
    const item = e.target.closest('.pending');
    if (item) reveal(item);
  });

  function layer(parent, name, tag = 'div') {
    const el = document.createElement(tag);
    el.className = name;
    el.setAttribute('aria-hidden', 'true');
    parent.prepend(el);
    return el;
  }
  const sky = layer(document.body, 'cielo');
  const far = layer(sky, 'fondo');
  const stars = layer(sky, 'estrellas', 'canvas');
  const lens = layer(hero, 'lente');
  layer(lens, 'disco');
  const pause = document.createElement('button');
  pause.className = 'pausa';
  pause.type = 'button';
  hero.append(pause);
  let frozen = false;
  pause.onclick = () => {
    frozen = !frozen;
    sync();
  };
  const ctx = stars.getContext('2d');
  let inView = !canObserve;
  let width, height, ratio, timer, dirty, lastDraw = -Infinity;

  // Un solo dibujo por tamaño. El parallax desplaza la capa ya pintada.
  function paint() {
    timer = 0;
    if (document.hidden || !ctx || !width || !height) return;
    const delay = 34 - (performance.now() - lastDraw);
    if (delay > 0) {
      timer = setTimeout(paint, Math.ceil(delay));
      return;
    }
    lastDraw = performance.now();
    dirty = false;
    stars.width = Math.round(width * ratio);
    stars.height = Math.round(height * ratio);
    ctx.scale(ratio, ratio);
    let seed = 5632;
    const random = () => (seed = seed * 16807 % 2147483647) / 2147483647;
    for (let i = 0; i < width * height / 1550; i++) {
      const x = random() * width, y = random() * height;
      const r = .3 + random() ** 5 * .95;
      const color = random() > .6 ? '#ffd59a' : '#d4e4ff';
      ctx.fillStyle = color;
      ctx.globalAlpha = .3 + random() * .7;
      ctx.beginPath();
      ctx.arc(x, y, r, 0, 7);
      ctx.fill();
      if (r < 1.12) continue;
      const glow = ctx.createRadialGradient(x, y, 0, x, y, 12);
      glow.addColorStop(0, color + 'aa');
      glow.addColorStop(.2, color + '29');
      glow.addColorStop(1, color + '00');
      ctx.fillStyle = glow;
      ctx.fillRect(x - 12, y - 12, 24, 24);
      if (r > 1.19) {
        ctx.globalAlpha = .96;
        ctx.fillRect(x - 11, y - .45, 22, .9);
        ctx.fillRect(x - .45, y - 11, .9, 22);
      }
    }
  }

  const floating = $('.wa-float');
  const controls = [...document.querySelectorAll('.cta .btn'), pause];
  let stops, bottom, lastAnchor, current, frame, overlaps = [];
  function scroll() {
    frame = 0;
    const y = Math.max(scrollY, 0);
    const progress = Math.min(1, y / bottom);
    let index = stops.filter(t => t <= y).length - 1;
    if (y >= bottom - 2) {
      const target = links.findIndex(a => a.hash === location.hash);
      index = target >= 0 && target >= lastAnchor ? target : links.length - 1;
    }
    if (current !== index) {
      links[current]?.removeAttribute('aria-current');
      links[index]?.setAttribute('aria-current', 'location');
      current = index;
    }
    header.classList.toggle('compact', y > 36);
    floating.classList.toggle('oculta', overlaps.some(([start, end]) => y >= start && y <= end));
    if (!motion.matches && !frozen) {
      stars.style.transform = 'translateY(' + (-190 * progress) + 'px)';
      far.style.transform = 'translateY(' + (-64 * progress) + 'px)';
    }
  }
  function measure() {
    const bar = header.offsetHeight;
    const offset = Math.max(innerHeight * .29, bar + 12);
    const tops = sections.map(el => el.offsetTop);
    stops = tops.map(top => top - offset);
    bottom = Math.max(1, document.documentElement.scrollHeight - innerHeight);
    lastAnchor = tops.filter(top => top - bar < bottom - 2).length;
    const w = stars.clientWidth, h = stars.clientHeight;
    const dpr = Math.min(2, devicePixelRatio, Math.sqrt(4500000 / (w * h)));
    // Reservar el espacio de los controles sin medir durante el scroll.
    const box = floating.getBoundingClientRect();
    overlaps = controls.map(el => el.getBoundingClientRect())
      .filter(rect => rect.right > box.left - 6)
      .map(rect => [scrollY + rect.top - box.bottom - 22, scrollY + rect.bottom - box.top + 6]);
    if (w !== width || h !== height || ratio !== dpr) {
      [width, height, ratio] = [w, h, dpr];
      dirty = true;
      clearTimeout(timer);
      timer = setTimeout(paint, stars.width === 300 ? 0 : 120);
    }
    queueScroll();
  }
  function queueScroll() {
    if (!frame && !document.hidden) frame = requestAnimationFrame(scroll);
  }
  function sync() {
    pause.title = frozen ? 'Reanudar animaciones' : 'Pausar animaciones';
    pause.setAttribute('aria-label', pause.title);
    document.documentElement.classList.toggle('quiet', frozen);
    document.body.classList.toggle('paused', document.hidden);
    hero.classList.toggle('active', inView && !document.hidden && !motion.matches && !frozen);
    if (motion.matches) stars.style.transform = far.style.transform = '';
    if (motion.matches || frozen) reveals.forEach(reveal);
    if (!document.hidden) queueScroll();
  }
  if (canObserve) new IntersectionObserver(([entry]) => {
    inView = entry.isIntersecting;
    sync();
  }).observe(hero);
  document.addEventListener('visibilitychange', () => {
    sync();
    if (!document.hidden && dirty && !timer) paint();
  });
  motion.addEventListener('change', sync);
  addEventListener('scroll', queueScroll, { passive: true });
  addEventListener('hashchange', queueScroll);
  addEventListener('resize', measure);
  if ('ResizeObserver' in window) new ResizeObserver(measure).observe(document.body);
  measure();
  sync();
})();
