//! Generador estático: `cargo run --release` escribe el sitio completo en `dist/`.
//! Todo el contenido se edita en la sección DATOS. El diseño vive en `static/` (dominio de Codex).

use std::{fmt::Write as _, fs, path::Path};

// ======================= DATOS (edita aquí) =======================
const NOMBRE: &str = "Antonio Rivera";
const ROL: &str = "Desarrollador Web Freelance";
const CORREO: &str = "riverawebdev@gmail.com";
const WHATSAPP: &str = "523339668163"; // formato internacional sin "+" ni espacios
const MENSAJE_WA: &str = "Hola, me interesa una cotización para mi negocio.";
const URL_SITIO: &str = "https://riantorres1975.github.io/";

const HERO_TITULO: &str = "Soluciones digitales que hacen crecer tu negocio";
const HERO_TEXTO: &str = "Páginas web, aplicaciones y sistemas a la medida para pequeñas y medianas empresas. Rápidos, modernos y listos para vender.";

struct Servicio { icono: &'static str, titulo: &'static str, texto: &'static str }
const SERVICIOS: &[Servicio] = &[
    Servicio { icono: "web", titulo: "Páginas web", texto: "Sitios rápidos, responsivos y optimizados para Google que convierten visitas en clientes." },
    Servicio { icono: "app", titulo: "Aplicaciones", texto: "Apps web y móviles para gestionar ventas, inventario, citas o lo que tu negocio necesite." },
    Servicio { icono: "shop", titulo: "Tiendas en línea", texto: "Catálogos y e-commerce con pagos, envíos y panel de administración." },
    Servicio { icono: "bot", titulo: "Automatización", texto: "Bots de WhatsApp, integraciones y flujos que te ahorran horas de trabajo." },
    Servicio { icono: "seo", titulo: "SEO y rendimiento", texto: "Auditoría y optimización para cargar en menos de un segundo y posicionar mejor." },
    Servicio { icono: "support", titulo: "Mantenimiento", texto: "Soporte, hosting, dominios y actualizaciones para que no te preocupes de nada." },
];

struct Proyecto { titulo: &'static str, descripcion: &'static str, imagen: &'static str, tags: &'static [&'static str], url: &'static str }
const PROYECTOS: &[Proyecto] = &[
    Proyecto { titulo: "UruGo", descripcion: "App web de transporte público de Uruapan: rutas de camiones y Teleférico, horarios y planificador de viajes de origen a destino.", imagen: "img/urugo.webp", tags: &["PWA", "TypeScript", "Mapas"], url: "https://www.urugo.app/" },
    Proyecto { titulo: "Full Party · Catálogo digital", descripcion: "PWA para tienda de artículos de fiesta: el cliente arma su pedido y lo envía por WhatsApp; panel admin de pedidos y catálogo en tiempo real.", imagen: "img/full-party.webp", tags: &["PWA", "React", "Supabase"], url: "https://www.fullpartyuruapan.com.mx/" },
    Proyecto { titulo: "Registro de transferencias", descripcion: "App segura para registrar pagos: login con rate-limit, datos bancarios cifrados AES-256, biometría, auditoría y papelera.", imagen: "", tags: &["TypeScript", "Seguridad", "Vercel"], url: "https://fullpartyregistropagos.vercel.app" },
    Proyecto { titulo: "Full Party Labels", descripcion: "App de escritorio para catálogo e impresión de etiquetas con código de barras, imagen y precio en impresoras térmicas, sincronizada entre equipos.", imagen: "img/etiquetas.webp", tags: &["Electron", "Python", "Supabase"], url: "https://github.com/riantorres1975/fullparty-labels-releases" },
];

const PASOS: &[(&str, &str)] = &[
    ("Escucho", "Platicamos de tu negocio y lo que necesitas."),
    ("Propongo", "Te envío propuesta, tiempos y costo claro."),
    ("Construyo", "Desarrollo con avances que puedes revisar."),
    ("Lanzo", "Publicamos y te acompaño después del lanzamiento."),
];
// ===================================================================

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn url_encode(s: &str) -> String {
    s.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect()
}

fn wa_link() -> String {
    format!("https://wa.me/{WHATSAPP}?text={}", url_encode(MENSAJE_WA))
}

fn render() -> String {
    let wa = esc(&wa_link());
    let mut servicios = String::new();
    for s in SERVICIOS {
        let _ = write!(servicios, r#"<article class="card servicio reveal" data-icon="{}"><h3>{}</h3><p>{}</p></article>"#,
            esc(s.icono), esc(s.titulo), esc(s.texto));
    }
    let mut proyectos = String::new();
    for p in PROYECTOS {
        let tags: String = p.tags.iter().map(|t| format!("<li>{}</li>", esc(t))).collect();
        let media = if p.imagen.is_empty() {
            // Sin captura: bloque decorativo con la inicial (Codex lo estiliza)
            format!(r#"<div class="proyecto-placeholder" aria-hidden="true">{}</div>"#, p.titulo.chars().next().unwrap_or('•'))
        } else {
            format!(r#"<img src="{}" alt="Captura de {}" loading="lazy" decoding="async" width="800" height="500">"#, esc(p.imagen), esc(p.titulo))
        };
        let _ = write!(proyectos, r#"<article class="card proyecto reveal"><a href="{url}" target="_blank" rel="noopener">{media}<div class="proyecto-info"><h3>{t}</h3><p>{d}</p><ul class="tags">{tags}</ul></div></a></article>"#,
            url = esc(p.url), t = esc(p.titulo), d = esc(p.descripcion));
    }
    let mut pasos = String::new();
    for (i, (t, d)) in PASOS.iter().enumerate() {
        let _ = write!(pasos, r#"<li class="paso reveal"><span class="paso-num">0{}</span><h3>{}</h3><p>{}</p></li>"#, i + 1, esc(t), esc(d));
    }

    format!(r##"<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{nombre} · {rol}</title>
<meta name="description" content="{hero_texto}">
<meta property="og:title" content="{nombre} · {rol}">
<meta property="og:description" content="{hero_texto}">
<meta property="og:url" content="{url_sitio}">
<meta name="theme-color" content="#0b0b12">
<link rel="stylesheet" href="style.css">
<script src="main.js" defer></script>
</head>
<body>
<header class="nav">
  <a class="logo" href="#inicio">{nombre}</a>
  <nav><a href="#servicios">Servicios</a><a href="#proyectos">Proyectos</a><a href="#proceso">Proceso</a><a href="#contacto">Contacto</a></nav>
  <a class="btn btn-sm" href="{wa}" target="_blank" rel="noopener">WhatsApp</a>
</header>
<main>
  <section id="inicio" class="hero">
    <p class="eyebrow">{rol}</p>
    <h1>{hero_titulo}</h1>
    <p class="lead">{hero_texto}</p>
    <div class="cta"><a class="btn" href="#contacto">Cotiza tu proyecto</a><a class="btn btn-ghost" href="#proyectos">Ver proyectos</a></div>
  </section>
  <section id="servicios"><h2 class="reveal">Servicios</h2><div class="grid">{servicios}</div></section>
  <section id="proyectos"><h2 class="reveal">Proyectos</h2><div class="grid">{proyectos}</div></section>
  <section id="proceso"><h2 class="reveal">Cómo trabajo</h2><ol class="pasos">{pasos}</ol></section>
  <section id="contacto" class="contacto">
    <h2 class="reveal">¿Listo para llevar tu negocio al siguiente nivel?</h2>
    <p class="reveal">Escríbeme y te respondo el mismo día.</p>
    <div class="cta reveal">
      <a class="btn btn-wa" href="{wa}" target="_blank" rel="noopener">Escríbeme por WhatsApp</a>
      <a class="btn btn-ghost" href="mailto:{correo}">{correo}</a>
    </div>
  </section>
</main>
<footer><p>© {nombre}</p></footer>
<a class="wa-float" href="{wa}" target="_blank" rel="noopener" aria-label="Contactar por WhatsApp">WA</a>
</body>
</html>
"##,
        nombre = esc(NOMBRE), rol = esc(ROL), correo = esc(CORREO), url_sitio = esc(URL_SITIO),
        hero_titulo = esc(HERO_TITULO), hero_texto = esc(HERO_TEXTO))
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let dest = to.join(e.file_name());
        if e.file_type()?.is_dir() { copy_dir(&e.path(), &dest)? } else { fs::copy(e.path(), dest)?; }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let out = Path::new("dist");
    let _ = fs::remove_dir_all(out);
    copy_dir(Path::new("static"), out)?;
    fs::write(out.join("index.html"), render())?;
    fs::write(out.join(".nojekyll"), "")?;
    println!("Sitio generado en dist/");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escapes_and_links() {
        assert_eq!(esc(r#"<a "b">&"#), "&lt;a &quot;b&quot;&gt;&amp;");
        assert_eq!(url_encode("Hola, sí"), "Hola%2C%20s%C3%AD");
        let html = render();
        assert!(html.contains("https://wa.me/") && html.contains("mailto:"));
        assert_eq!(html.matches("class=\"card proyecto").count(), PROYECTOS.len());
    }
}
