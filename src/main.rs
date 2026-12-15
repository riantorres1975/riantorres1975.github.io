//! Generador estático: `cargo run --release` escribe el sitio en `dist/` (español en `/`, inglés en `/en/`).
//! Todo el contenido se edita en DATOS. El diseño vive en `static/` (dominio de Codex).

use std::{fmt::Write as _, fs, path::Path};

// ======================= DATOS (edita aquí) =======================
const NOMBRE: &str = "Antonio Rivera";
const CORREO: &str = "riverawebdev@gmail.com";
const WHATSAPP: &str = "523339668163"; // formato internacional sin "+" ni espacios
const URL_SITIO: &str = "https://riantorres1975.github.io/";

struct Proyecto {
    titulo: &'static str, categoria: &'static str, descripcion: &'static str,
    imagen: &'static str, tags: &'static [&'static str], url: &'static str,
}

/// Todos los textos de una versión de idioma.
struct T {
    lang: &'static str, otro_lang: &'static str, otro_label: &'static str, otro_href: &'static str,
    root: &'static str, // prefijo para assets: "" en /, "../" en /en/
    rol: &'static str, ubicacion: &'static str,
    nav: [&'static str; 4],
    hero_titulo: (&'static str, &'static str), // (texto normal, texto resaltado)
    hero_lead: &'static str, hero_cierre: &'static str,
    cta_contacto: &'static str, cta_proyectos: &'static str,
    sobre_titulo: &'static str, sobre: &'static [&'static str],
    datos: &'static [(&'static str, &'static str)],
    servicios_titulo: &'static str, servicios: &'static [(&'static str, &'static str, &'static str)],
    proyectos_titulo: &'static str, proyectos: &'static [Proyecto], ver: &'static str, captura: &'static str,
    tec_titulo: &'static str, tecnologias: &'static [(&'static str, &'static [&'static str])],
    proceso_titulo: &'static str, pasos: &'static [(&'static str, &'static str)],
    contacto_titulo: &'static str, contacto: &'static [&'static str], contacto_cierre: (&'static str, &'static str),
    btn_wa: &'static str, aria_wa: &'static str, mensaje_wa: &'static str, menu_label: &'static str,
}

const ES: T = T {
    lang: "es", otro_lang: "en", otro_label: "EN", otro_href: "en/", root: "",
    rol: "Desarrollador web y soluciones digitales",
    ubicacion: "Uruapan, Michoacán, México",
    nav: ["Servicios", "Proyectos", "Proceso", "Contacto"],
    hero_titulo: ("Transformo ideas en ", "experiencias digitales."),
    hero_lead: "Hola, soy Antonio Rivera, desarrollador web enfocado en crear experiencias digitales modernas, funcionales y atractivas. Diseño y desarrollo soluciones web que ayudan a personas y negocios a convertir sus ideas en productos digitales reales.",
    hero_cierre: "Construyamos algo que valga la pena.",
    cta_contacto: "Cuéntame tu idea", cta_proyectos: "Ver proyectos",
    sobre_titulo: "Un poco sobre mí",
    sobre: &[
        "Soy desarrollador web y freelancer apasionado por la tecnología, el diseño y la creación de soluciones digitales. He trabajado en proyectos personales y para clientes: sitios web, aplicaciones y herramientas pensadas para resolver necesidades reales.",
        "Trabajo principalmente con JavaScript y TypeScript, junto con herramientas del ecosistema web que me permiten construir experiencias modernas y adaptables.",
        "Me gusta involucrarme en cada etapa: comprender el problema, pensar la solución, desarrollar la experiencia y cuidar los detalles que hacen que un producto sea útil y fácil de usar.",
        "Creo en el aprendizaje continuo, la experimentación y la mejora constante. Cada proyecto es una oportunidad para crecer y crear algo mejor.",
    ],
    datos: &[
        ("Ubicación", "Uruapan, Michoacán, México"),
        ("Disponibilidad", "Proyectos freelance, colaboraciones y oportunidades laborales"),
        ("Enfoque", "Sitios web, aplicaciones y herramientas digitales"),
    ],
    servicios_titulo: "Servicios",
    servicios: &[
        ("web", "Desarrollo web", "Sitios profesionales, landing pages y páginas corporativas para negocios que quieren mejorar su presencia en internet."),
        ("app", "Aplicaciones web", "Herramientas interactivas y aplicaciones web adaptadas a cualquier dispositivo."),
        ("shop", "Soluciones digitales para negocios", "Catálogos digitales, plataformas y herramientas a la medida que facilitan procesos y mejoran la experiencia de tus clientes."),
        ("bot", "Integraciones digitales", "Conexión con APIs y servicios externos, y automatización de procesos."),
    ],
    proyectos_titulo: "Proyectos destacados", ver: "Visitar sitio", captura: "Captura de",
    proyectos: &[
        Proyecto { titulo: "UruGo", categoria: "Plataforma de transporte", descripcion: "Plataforma digital que facilita el acceso a información sobre transporte público y consulta de rutas, para orientarse y desplazarse dentro de la ciudad.", imagen: "img/urugo.webp", tags: &["Desarrollo web", "Mapas", "Gestión de datos", "PWA"], url: "https://urugo.app" },
        Proyecto { titulo: "Full Party Uruapan", categoria: "Catálogo digital", descripcion: "Solución digital para un negocio de artículos para fiestas: presenta los productos de forma organizada y facilita la comunicación con sus clientes por WhatsApp.", imagen: "img/full-party.webp", tags: &["Desarrollo web", "Catálogo digital", "Integración con WhatsApp", "Experiencia de usuario"], url: "https://fullpartyuruapan.com.mx" },
        Proyecto { titulo: "Full Party Labels", categoria: "Aplicación de escritorio", descripcion: "Herramienta interna para gestionar el catálogo de productos e imprimir etiquetas con código de barras, imagen y precio.", imagen: "img/etiquetas.webp", tags: &["Aplicación de escritorio", "Códigos de barras", "Impresión"], url: "https://github.com/riantorres1975/fullparty-labels-releases" },
        Proyecto { titulo: "Registro de transferencias", categoria: "Aplicación web", descripcion: "Aplicación para registrar y controlar transferencias, con acceso protegido y datos sensibles cifrados.", imagen: "", tags: &["Aplicación web", "Seguridad", "Gestión de datos"], url: "https://fullpartyregistropagos.vercel.app" },
    ],
    tec_titulo: "Tecnologías",
    tecnologias: &[
        ("Lenguajes", &["JavaScript", "TypeScript", "HTML5", "CSS3"]),
        ("Desarrollo", &["Desarrollo frontend", "Interfaces responsivas", "Aplicaciones web", "Consumo de APIs", "Integración de servicios"]),
        ("Herramientas", &["Git", "GitHub", "Ecosistema de desarrollo web"]),
        ("Despliegue", &["Hosting", "Publicación y mantenimiento de proyectos web"]),
    ],
    proceso_titulo: "Cómo trabajo",
    pasos: &[
        ("Comprender", "Entender las necesidades, el problema y los objetivos de cada proyecto."),
        ("Planificar", "Definir la solución adecuada, priorizando funcionalidad, experiencia de usuario y viabilidad."),
        ("Desarrollar", "Transformar las ideas en productos digitales, cuidando el diseño y el funcionamiento."),
        ("Mejorar", "Probar, detectar oportunidades de mejora y entregar un resultado de calidad."),
    ],
    contacto_titulo: "¿Tienes una idea en mente?",
    contacto: &[
        "Me interesa colaborar con personas, emprendedores y empresas que buscan desarrollar nuevas soluciones digitales.",
        "Si necesitas un sitio web, tienes una idea para una aplicación o quieres incorporar tecnología a tu negocio, me gustaría conocer tu proyecto. También estoy abierto a nuevas oportunidades profesionales y colaboraciones.",
    ],
    contacto_cierre: ("Hagamos que las ideas sucedan.", "Trabajemos juntos."),
    btn_wa: "Escríbeme por WhatsApp", aria_wa: "Contactar por WhatsApp",
    mensaje_wa: "Hola Antonio, vi tu portafolio y me gustaría platicar sobre un proyecto.",
    menu_label: "Idioma",
};

const EN: T = T {
    lang: "en", otro_lang: "es", otro_label: "ES", otro_href: "../", root: "../",
    rol: "Web Developer & Digital Solutions",
    ubicacion: "Uruapan, Michoacán, Mexico",
    nav: ["Services", "Projects", "Process", "Contact"],
    hero_titulo: ("Transforming ideas into ", "digital experiences."),
    hero_lead: "Hi, I'm Antonio Rivera, a web developer focused on building modern, functional and engaging digital experiences. I design and develop web solutions that help people and businesses turn their ideas into real digital products.",
    hero_cierre: "Let's build something meaningful.",
    cta_contacto: "Tell me your idea", cta_proyectos: "View projects",
    sobre_titulo: "A little about me",
    sobre: &[
        "I'm a web developer and freelancer passionate about technology, design and building digital solutions. I've worked on personal and client projects alike: websites, applications and tools built to solve real needs.",
        "I mainly work with JavaScript and TypeScript, along with tools from the web ecosystem that let me build modern, adaptable experiences.",
        "I like being involved in every stage: understanding the problem, shaping the solution, building the experience and caring for the details that make a product useful and easy to use.",
        "I believe in continuous learning, experimentation and constant improvement. Every project is a chance to grow and build something better.",
    ],
    datos: &[
        ("Location", "Uruapan, Michoacán, Mexico"),
        ("Availability", "Freelance projects, collaborations and job opportunities"),
        ("Focus", "Websites, applications and digital tools"),
    ],
    servicios_titulo: "Services",
    servicios: &[
        ("web", "Web development", "Professional websites, landing pages and corporate sites for businesses that want a stronger online presence."),
        ("app", "Web applications", "Interactive tools and web apps that adapt to any device."),
        ("shop", "Digital solutions for business", "Digital catalogs, platforms and custom tools that simplify processes and improve your customers' experience."),
        ("bot", "Digital integrations", "Connecting APIs and external services, and automating processes."),
    ],
    proyectos_titulo: "Featured projects", ver: "Visit site", captura: "Screenshot of",
    proyectos: &[
        Proyecto { titulo: "UruGo", categoria: "Transit platform", descripcion: "A digital platform that makes public transit information and route lookup easy to access, helping people find their way around the city.", imagen: "img/urugo.webp", tags: &["Web development", "Maps", "Data management", "PWA"], url: "https://urugo.app" },
        Proyecto { titulo: "Full Party Uruapan", categoria: "Digital catalog", descripcion: "A digital solution for a party supply store: products are presented in an organized way and customers can reach the business directly on WhatsApp.", imagen: "img/full-party.webp", tags: &["Web development", "Digital catalog", "WhatsApp integration", "User experience"], url: "https://fullpartyuruapan.com.mx" },
        Proyecto { titulo: "Full Party Labels", categoria: "Desktop app", descripcion: "An internal tool to manage the product catalog and print labels with barcode, image and price.", imagen: "img/etiquetas.webp", tags: &["Desktop app", "Barcodes", "Printing"], url: "https://github.com/riantorres1975/fullparty-labels-releases" },
        Proyecto { titulo: "Transfer log", categoria: "Web app", descripcion: "An app to record and track bank transfers, with protected access and encrypted sensitive data.", imagen: "", tags: &["Web app", "Security", "Data management"], url: "https://fullpartyregistropagos.vercel.app" },
    ],
    tec_titulo: "Technologies",
    tecnologias: &[
        ("Languages", &["JavaScript", "TypeScript", "HTML5", "CSS3"]),
        ("Development", &["Frontend development", "Responsive interfaces", "Web applications", "API consumption", "Service integration"]),
        ("Tools", &["Git", "GitHub", "Web development ecosystem"]),
        ("Deployment", &["Hosting", "Publishing and maintaining web projects"]),
    ],
    proceso_titulo: "How I work",
    pasos: &[
        ("Understand", "Get to know the needs, the problem and the goals behind each project."),
        ("Plan", "Define the right solution, prioritizing functionality, user experience and feasibility."),
        ("Build", "Turn ideas into digital products, caring for both design and functionality."),
        ("Improve", "Test, find room for improvement and deliver a quality result."),
    ],
    contacto_titulo: "Have an idea in mind?",
    contacto: &[
        "I'd love to work with people, entrepreneurs and companies looking to build new digital solutions.",
        "Whether you need a website, have an idea for an app or want to bring technology into your business, I'd like to hear about your project. I'm also open to new professional opportunities and collaborations.",
    ],
    contacto_cierre: ("Let's make ideas happen.", "Let's work together."),
    btn_wa: "Message me on WhatsApp", aria_wa: "Contact on WhatsApp",
    mensaje_wa: "Hi Antonio, I saw your portfolio and would like to talk about a project.",
    menu_label: "Language",
};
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

fn render(t: &T) -> String {
    let r = t.root;
    let wa = esc(&format!("https://wa.me/{WHATSAPP}?text={}", url_encode(t.mensaje_wa)));
    let ps = |xs: &[&str]| xs.iter().map(|p| format!("<p>{}</p>", esc(p))).collect::<String>();
    let lis = |xs: &[&str]| xs.iter().map(|x| format!("<li>{}</li>", esc(x))).collect::<String>();

    let datos: String = t.datos.iter().map(|(k, v)| format!("<div><dt>{}</dt><dd>{}</dd></div>", esc(k), esc(v))).collect();
    let mut servicios = String::new();
    for (icono, titulo, texto) in t.servicios {
        let _ = write!(servicios, r#"<article class="card servicio reveal" data-icon="{icono}"><h3>{}</h3><p>{}</p></article>"#, esc(titulo), esc(texto));
    }
    let mut proyectos = String::new();
    for p in t.proyectos {
        let media = if p.imagen.is_empty() {
            // Sin captura: bloque decorativo con la inicial (Codex lo estiliza)
            format!(r#"<div class="proyecto-placeholder" aria-hidden="true">{}</div>"#, p.titulo.chars().next().unwrap_or('•'))
        } else {
            format!(r#"<img src="{r}{}" alt="{} {}" loading="lazy" decoding="async" width="800" height="500">"#, esc(p.imagen), t.captura, esc(p.titulo))
        };
        let _ = write!(proyectos, r#"<article class="card proyecto reveal"><a href="{url}" target="_blank" rel="noopener">{media}<div class="proyecto-info"><p class="proyecto-cat">{c}</p><h3>{ti}</h3><p>{d}</p><ul class="tags">{tags}</ul><span class="proyecto-link">{ver}</span></div></a></article>"#,
            url = esc(p.url), c = esc(p.categoria), ti = esc(p.titulo), d = esc(p.descripcion), tags = lis(p.tags), ver = esc(t.ver));
    }
    let tecnologias: String = t.tecnologias.iter().map(|(cat, xs)|
        format!(r#"<div class="card tec reveal"><h3>{}</h3><ul class="tags">{}</ul></div>"#, esc(cat), lis(*xs))).collect();
    let mut pasos = String::new();
    for (i, (ti, d)) in t.pasos.iter().enumerate() {
        let _ = write!(pasos, r#"<li class="paso reveal"><span class="paso-num">0{}</span><h3>{}</h3><p>{}</p></li>"#, i + 1, esc(ti), esc(d));
    }
    let [n1, n2, n3, n4] = t.nav.map(esc);

    format!(r##"<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{nombre} · {rol}</title>
<meta name="description" content="{lead}">
<meta property="og:title" content="{nombre} · {rol}">
<meta property="og:description" content="{lead}">
<meta property="og:url" content="{url_sitio}{self_path}">
<link rel="alternate" hreflang="es" href="{url_sitio}">
<link rel="alternate" hreflang="en" href="{url_sitio}en/">
<meta name="theme-color" content="#05060a">
<link rel="stylesheet" href="{r}style.css">
<script src="{r}main.js" defer></script>
</head>
<body>
<header class="nav">
  <a class="logo" href="#inicio">{nombre}</a>
  <nav><a href="#servicios">{n1}</a><a href="#proyectos">{n2}</a><a href="#proceso">{n3}</a><a href="#contacto">{n4}</a></nav>
  <div class="nav-actions">
    <a class="lang-switch" href="{otro_href}" hreflang="{otro_lang}" lang="{otro_lang}" aria-label="{menu_label}: {otro_label}">{otro_label}</a>
    <a class="btn btn-sm" href="{wa}" target="_blank" rel="noopener">WhatsApp</a>
  </div>
</header>
<main>
  <section id="inicio" class="hero">
    <p class="eyebrow">{rol} · {ubicacion}</p>
    <h1>{h1a}<span>{h1b}</span></h1>
    <p class="lead">{lead}</p>
    <p class="hero-cierre">{hero_cierre}</p>
    <div class="cta"><a class="btn" href="#contacto">{cta_contacto}</a><a class="btn btn-ghost" href="#proyectos">{cta_proyectos}</a></div>
  </section>
  <section id="sobre-mi" class="sobre"><h2 class="reveal">{sobre_titulo}</h2><div class="sobre-texto reveal">{sobre}</div><dl class="sobre-datos reveal">{datos}</dl></section>
  <section id="servicios"><h2 class="reveal">{servicios_titulo}</h2><div class="grid">{servicios}</div></section>
  <section id="proyectos"><h2 class="reveal">{proyectos_titulo}</h2><div class="grid">{proyectos}</div></section>
  <section id="tecnologias"><h2 class="reveal">{tec_titulo}</h2><div class="grid">{tecnologias}</div></section>
  <section id="proceso"><h2 class="reveal">{proceso_titulo}</h2><ol class="pasos">{pasos}</ol></section>
  <section id="contacto" class="contacto">
    <h2 class="reveal">{contacto_titulo}</h2>
    <div class="reveal">{contacto}</div>
    <p class="contacto-cierre reveal">{cierre_a} <strong>{cierre_b}</strong></p>
    <div class="cta reveal">
      <a class="btn btn-wa" href="{wa}" target="_blank" rel="noopener">{btn_wa}</a>
      <a class="btn btn-ghost" href="mailto:{correo}">{correo}</a>
    </div>
  </section>
</main>
<footer><p>© {nombre} · {ubicacion}</p></footer>
<a class="wa-float" href="{wa}" target="_blank" rel="noopener" aria-label="{aria_wa}">WA</a>
</body>
</html>
"##,
        lang = t.lang, nombre = esc(NOMBRE), rol = esc(t.rol), ubicacion = esc(t.ubicacion),
        lead = esc(t.hero_lead), url_sitio = URL_SITIO, self_path = if t.lang == "en" { "en/" } else { "" },
        otro_href = t.otro_href, otro_lang = t.otro_lang, otro_label = t.otro_label, menu_label = t.menu_label,
        h1a = esc(t.hero_titulo.0), h1b = esc(t.hero_titulo.1), hero_cierre = esc(t.hero_cierre),
        cta_contacto = esc(t.cta_contacto), cta_proyectos = esc(t.cta_proyectos),
        sobre_titulo = esc(t.sobre_titulo), sobre = ps(t.sobre),
        servicios_titulo = esc(t.servicios_titulo), proyectos_titulo = esc(t.proyectos_titulo),
        tec_titulo = esc(t.tec_titulo), proceso_titulo = esc(t.proceso_titulo),
        contacto_titulo = esc(t.contacto_titulo), contacto = ps(t.contacto),
        cierre_a = esc(t.contacto_cierre.0), cierre_b = esc(t.contacto_cierre.1),
        btn_wa = esc(t.btn_wa), aria_wa = esc(t.aria_wa), correo = esc(CORREO))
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
    fs::write(out.join("index.html"), render(&ES))?;
    fs::create_dir_all(out.join("en"))?;
    fs::write(out.join("en/index.html"), render(&EN))?;
    fs::write(out.join(".nojekyll"), "")?;
    println!("Sitio generado en dist/ (es) y dist/en/ (en)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escapes_and_links() {
        assert_eq!(esc(r#"<a "b">&"#), "&lt;a &quot;b&quot;&gt;&amp;");
        assert_eq!(url_encode("Hola, sí"), "Hola%2C%20s%C3%AD");
        for t in [&ES, &EN] {
            let html = render(t);
            assert!(html.contains("https://wa.me/523339668163?text=") && html.contains("mailto:"));
            assert_eq!(html.matches("class=\"card proyecto").count(), t.proyectos.len());
            assert!(!html.contains("Jose") && !html.contains("{"), "nombre incorrecto o placeholder sin reemplazar");
        }
        // Ambas versiones deben tener la misma estructura
        assert_eq!(ES.servicios.len(), EN.servicios.len());
        assert_eq!(ES.proyectos.len(), EN.proyectos.len());
        assert_eq!(ES.pasos.len(), EN.pasos.len());
        assert_eq!(ES.tecnologias.len(), EN.tecnologias.len());
        assert!(render(&EN).contains(r#"href="../style.css""#));
    }
}
