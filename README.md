# Antonio Rivera — Web Developer & Digital Solutions

**🌐 Sitio en vivo: [riantorres1975.github.io](https://riantorres1975.github.io/)** · [English version](https://riantorres1975.github.io/en/)

Portafolio profesional de Antonio Rivera, desarrollador web en Uruapan, Michoacán, México. Disponible para proyectos freelance, colaboraciones y oportunidades laborales.

## Proyectos destacados

| Proyecto | Descripción | Enlace |
|---|---|---|
| **UruGo** | Plataforma de transporte público y consulta de rutas (PWA) | [urugo.app](https://urugo.app) |
| **Full Party Uruapan** | Catálogo digital con integración a WhatsApp | [fullpartyuruapan.com.mx](https://fullpartyuruapan.com.mx) |
| **Full Party Labels** | App de escritorio para catálogo e impresión de etiquetas | [Releases](https://github.com/riantorres1975/fullparty-labels-releases) |
| **Registro de transferencias** | App web para registrar transferencias con datos cifrados | [Ver app](https://fullpartyregistropagos.vercel.app) |

## Contacto

- ✉️ [riverawebdev@gmail.com](mailto:riverawebdev@gmail.com)
- 💬 [WhatsApp](https://wa.me/523339668163)

## Cómo está hecho

Sitio 100% estático: un programa en **Rust** sin dependencias (`src/main.rs`) genera el HTML en español (`/`) e inglés (`/en/`). El diseño y las animaciones están en `static/` con CSS y JavaScript sin librerías, así que la página carga rápido.

```sh
cargo test           # verifica contenido y enlaces de ambos idiomas
cargo run --release  # genera el sitio en dist/
```

Cada push a `main` se compila, se prueba y se publica automáticamente en GitHub Pages ([workflow](.github/workflows/deploy.yml)).

### Editar contenido

Todos los textos están en la sección `DATOS` de `src/main.rs` (`ES` y `EN`). Las capturas de proyectos van en `static/img/` como WebP de 800 px.
