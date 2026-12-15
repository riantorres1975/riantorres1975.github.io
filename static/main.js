(() => {
  const header = document.querySelector('.nav');
  const nav = header.querySelector('nav');
  const links = [...nav.querySelectorAll('a')];
  const sections = links.map(link => document.querySelector(link.hash));
  const mobile = matchMedia('(max-width: 820px)');

  // Solo resalta el cierre si sigue presente en el texto editable.
  const title = document.querySelector('.hero h1');
  const ending = title.textContent.match(/tu negocio[.!]?$/i);
  if (ending) {
    const accent = document.createElement('span');
    accent.textContent = ending[0];
    title.replaceChildren(title.textContent.slice(0, ending.index), accent);
  }

  // Sin JS los enlaces siguen disponibles en una segunda fila.
  const toggle = document.createElement('button');
  toggle.type = 'button';
  toggle.className = 'menu-toggle';
  nav.id = 'navegacion';
  toggle.setAttribute('aria-controls', nav.id);
  nav.before(toggle);

  function setMenu(open) {
    toggle.setAttribute('aria-expanded', String(open));
    toggle.setAttribute('aria-label', open ? 'Cerrar menú' : 'Abrir menú');
  }

  const isOpen = () => toggle.getAttribute('aria-expanded') === 'true';
  setMenu(false);
  toggle.addEventListener('click', () => setMenu(!isOpen()));
  mobile.addEventListener('change', () => setMenu(false));
  document.addEventListener('click', event => {
    if (isOpen() && !toggle.contains(event.target)) setMenu(false);
  });
  document.addEventListener('focusin', event => {
    if (isOpen() && event.target !== toggle && !nav.contains(event.target)) setMenu(false);
  });
  document.addEventListener('keydown', event => {
    if (event.key === 'Escape' && isOpen()) {
      setMenu(false);
      toggle.focus();
    }
  });

  // Medir en bloque cuando cambian las dimensiones, nunca en cada scroll.
  let starts = [];
  let bottom = Infinity;
  let lastAnchor;
  let current;
  let compact;
  let frame;

  function updateHeader() {
    frame = 0;
    const y = window.scrollY;
    let next = starts.filter(top => top <= y).length - 1;
    // En pantallas altas varios destinos pueden compartir el final de página.
    if (y >= bottom) {
      const target = links.findIndex(link => link.hash === location.hash);
      next = target >= lastAnchor ? target : links.length - 1;
    }
    if (compact !== (y > 28)) {
      compact = y > 28;
      header.classList.toggle('is-compact', compact);
    }
    if (next !== current) {
      links[current]?.removeAttribute('aria-current');
      links[next]?.setAttribute('aria-current', 'location');
      current = next;
    }
  }

  function measure() {
    const height = header.offsetHeight;
    const offset = Math.max(height + 16, window.innerHeight * .28);
    const tops = sections.map(section => section.offsetTop);
    starts = tops.map(top => top - offset);
    bottom = document.documentElement.scrollHeight - window.innerHeight - 2;
    lastAnchor = tops.findIndex(top => top - height >= bottom);
    if (lastAnchor === -1) lastAnchor = links.length - 1;
    updateHeader();
  }

  window.addEventListener('scroll', () => {
    if (!frame) frame = requestAnimationFrame(updateHeader);
  }, { passive: true });
  window.addEventListener('hashchange', updateHeader);
  window.addEventListener('resize', measure);
  if ('ResizeObserver' in window) new ResizeObserver(measure).observe(document.body);
  measure();

  const motion = matchMedia('(prefers-reduced-motion: reduce)');
  const items = document.querySelectorAll('.reveal');
  let observer;

  function show(item) {
    observer?.unobserve(item);
    item.classList.remove('pending');
    item.classList.add('is-visible');
  }

  if (motion.matches || !('IntersectionObserver' in window)) {
    items.forEach(show);
    return;
  }

  observer = new IntersectionObserver(entries => {
    for (const entry of entries) {
      if (entry.isIntersecting) show(entry.target);
    }
  }, { rootMargin: '0px 0px -24px' });

  for (const item of items) {
    item.classList.add('pending');
    observer.observe(item);
  }
  document.addEventListener('focusin', event => {
    const item = event.target.closest('.pending');
    if (item) show(item);
  });
  motion.addEventListener('change', () => {
    if (motion.matches) items.forEach(show);
  });
})();
