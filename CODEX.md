# Brief para Codex — Diseño visual y animaciones

Eres responsable de TODO el diseño visual y las animaciones. Solo edita:
- `static/style.css`
- `static/main.js`
- `static/img/*` (imágenes, íconos SVG, fuentes)

NO edites `src/main.rs` salvo para agregar clases/atributos al HTML si es imprescindible (mantén el contenido y la estructura).

## Cómo ver el resultado
`cargo run --release` genera `dist/index.html`. Abre ese archivo o sirve `dist/` (ej. `npx serve dist`).

## Objetivo
Sitio de freelancer que vende páginas web, apps y automatización a pymes. Debe verse premium, moderno y llamativo, pero profesional y confiable.

## Estructura HTML (generada por Rust)
- `header.nav` > `.logo`, `nav a`, `.btn.btn-sm` (WhatsApp)
- `section#inicio.hero` > `.eyebrow`, `h1`, `.lead`, `.cta` > `.btn`, `.btn.btn-ghost`
- `section#servicios` > `.grid` > `article.card.servicio[data-icon=web|app|shop|bot|seo|support]` (h3, p)
- `section#proyectos` > `.grid` > `article.card.proyecto` > `a` > (`img` o `div.proyecto-placeholder` con la inicial cuando no hay captura), `.proyecto-info` (h3, p, `ul.tags li`). Las capturas tienen proporciones distintas (16:10 y 3:2): usa `aspect-ratio` + `object-fit: cover`.
- `section#proceso` > `ol.pasos` > `li.paso` > `.paso-num`, h3, p
- `section#contacto.contacto` > `.cta` > `.btn.btn-wa`, `.btn.btn-ghost` (mailto)
- `footer`, `a.wa-float` (botón flotante de WhatsApp; reemplaza el texto "WA" por ícono SVG vía CSS o JS)
- Los elementos con `.reveal` deben animarse al entrar en pantalla.

## Temática: universo y agujeros negros (OBLIGATORIA en toda la página)
Rediseña TODO el sitio con estética espacial cinematográfica, inspirada en el ambiente de la ciencia ficción dura (estilo de películas como Interstellar y Project Hail Mary), pero con arte 100% original:
- Hero: agujero negro con disco de acreción y lente gravitacional (anillo de luz curvado sobre/bajo el horizonte), dibujado en canvas/CSS/SVG, con rotación lenta del disco y estrellas con parallax sutil.
- Paleta: negro profundo, blancos cálidos, dorado/ámbar del disco de acreción, toques de azul frío; acentos de luz dorada tipo estrella lejana/partículas brillantes.
- Fondo de la página: campo de estrellas en varias capas (parallax al hacer scroll), polvo/nebulosa tenue; transiciones entre secciones como "viaje" (horizonte, órbitas).
- Tarjetas como paneles de nave/instrumentación: bordes finos, retícula, HUD minimalista. Proceso (`.pasos`) como trayectoria orbital o "misión" por fases.
- Tipografía amplia y espaciada estilo misión espacial.
- PROHIBIDO: fotogramas, pósters, logos, nombres de las películas, personajes, citas textuales o música. Solo inspiración de atmósfera.
- Mantén las reglas de rendimiento: canvas a ≤ 30 fps, pausa cuando no está visible (`IntersectionObserver` / `visibilitychange`), versión estática con `prefers-reduced-motion`, DPR limitado a 2.

## Animaciones sugeridas
- Hero: entrada escalonada del texto, fondo animado (gradiente/mesh/partículas ligeras en canvas o CSS).
- Reveal al hacer scroll con `IntersectionObserver` (añadir clase `.is-visible`).
- Cards: hover con tilt/brillo, proyectos con zoom suave en imagen.
- Nav: se compacta/blur al hacer scroll. Scroll suave.
- Botón flotante WhatsApp con pulso sutil.

## Reglas de rendimiento (obligatorias)
- Sin frameworks ni librerías pesadas; JS vanilla < 10 KB, CSS < 30 KB.
- Animar solo `transform` y `opacity`. Nada de layout thrashing.
- Respetar `@media (prefers-reduced-motion: reduce)` desactivando animaciones.
- Responsive desde 360px. Contraste AA. Foco visible en enlaces/botones.
- Imágenes en WebP, 800x500, `static/img/proyecto-N.webp`.
- Fuentes: system-ui o una sola variable font self-hosted con `font-display: swap`.
- Objetivo Lighthouse ≥ 95 en todas las categorías.
