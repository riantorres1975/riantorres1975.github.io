# Brief para Codex — Diseño visual y animaciones

Eres responsable de TODO el diseño visual y las animaciones. Solo edita:
- `static/style.css`
- `static/main.js`
- `static/img/*` (imágenes, íconos SVG, fuentes)

NO edites `src/main.rs` salvo para agregar clases/atributos al HTML si es imprescindible (mantén el contenido y la estructura).

## Cómo ver el resultado
`cargo run --release` genera `dist/index.html` (español) y `dist/en/index.html` (inglés). Si no hay cargo, lee `src/main.rs` y arma una vista previa temporal FUERA del proyecto.

## Objetivo
Portafolio profesional de Antonio Rivera (Web Developer & Digital Solutions, Uruapan). Debe atraer clientes y también a empresas que lo contraten. Premium, cinematográfico, profesional; NO básico.

## Estructura HTML (generada por Rust, dos idiomas: `<html lang="es">` en `/`, `lang="en"` en `/en/`)
- `header.nav` > `.logo`, `nav a` (4 enlaces), `.nav-actions` > `a.lang-switch` (ES/EN), `.btn.btn-sm` (WhatsApp)
- `section#inicio.hero` > `.eyebrow` (rol · ubicación), `h1` con `span` final ya resaltado desde el HTML, `.lead`, `.hero-cierre`, `.cta` > `.btn`, `.btn.btn-ghost`
- `section#sobre-mi.sobre` > h2, `.sobre-texto` (4 `p`), `dl.sobre-datos` > `div` > `dt`/`dd` (ubicación, disponibilidad, enfoque)
- `section#servicios` > `.grid` > 4 × `article.card.servicio[data-icon=web|app|shop|bot]` (h3, p)
- `section#proyectos` > `.grid` > 4 × `article.card.proyecto` > `a` > (`img` o `div.proyecto-placeholder`), `.proyecto-info` > `p.proyecto-cat`, h3, p, `ul.tags li`, `span.proyecto-link`. Los 2 primeros (UruGo, Full Party) son los destacados: dales más protagonismo (p. ej. ocupan fila completa o tarjeta grande). Capturas 16:10 / 3:2 / 16:9: usa `aspect-ratio` + `object-fit: cover`.
- `section#tecnologias` > `.grid` > 4 × `div.card.tec` > h3 + `ul.tags li`
- `section#proceso` > `ol.pasos` > 4 × `li.paso` > `.paso-num`, h3, p
- `section#contacto.contacto` > h2, `div` con 2 `p`, `p.contacto-cierre` (texto + `strong`), `.cta` > `.btn.btn-wa`, `.btn.btn-ghost` (mailto)
- `footer`, `a.wa-float` (texto "WA" → ícono SVG)
- `.reveal` se anima al entrar en pantalla.
- Los assets en `/en/` se cargan con prefijo `../` (el HTML ya lo hace). En CSS usa rutas relativas al CSS (`img/...`), funcionan en ambos idiomas.
- JS: TODO texto generado por JS (aria-labels del menú, botón de pausa, etc.) debe salir en el idioma de `document.documentElement.lang` (es/en). Elimina el resaltado del h1 por regex "tu negocio": ya viene el `span` en el HTML.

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
- Imágenes en WebP de 800px de ancho en `static/img/`.
- Fuentes: system-ui o una sola variable font self-hosted con `font-display: swap`.
- Objetivo Lighthouse ≥ 95 en todas las categorías.
