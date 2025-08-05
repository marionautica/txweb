// --- Importaciones ---
use std::fs; // Para operaciones de sistema de archivos (escribir, copiar, crear directorios)
use std::path::Path; // Para trabajar con rutas de archivos
use anyhow::{Result, Context}; // Para el manejo de errores
use tera::{Tera, Context as TeraContext}; // Importamos Tera y su Context (aliased para evitar conflicto)
use walkdir::WalkDir; // Para recorrer directorios recursivamente al copiar estáticos

// Importamos nuestras estructuras de datos desde el módulo `models`
use crate::models::{SiteConfig, MenuCategory, Offer, PageContent};

/// Genera la página de inicio (index.html).
///
/// # Argumentos:
/// * `tera` - Una referencia al motor de plantillas Tera ya inicializado.
/// * `output_dir` - La ruta al directorio donde se guardarán los archivos HTML generados (ej. "public/").
/// * `site_config` - La configuración global del sitio.
/// * `menu_categories` - Todas las categorías y sus items de menú.
/// * `offers` - Todas las ofertas especiales.
/// * `about_page` - Una opción para la página "Sobre Nosotros", si existe.
pub fn generate_index_page(
    tera: &Tera,
    output_dir: &Path,
    site_config: &SiteConfig,
    menu_categories: &Vec<MenuCategory>,
    offers: &Vec<Offer>,
    about_page: &Option<PageContent>,
) -> Result<()> {
    // Creamos un nuevo contexto para Tera, que es donde guardamos los datos que pasaremos a la plantilla.
    let mut context = TeraContext::new();
    context.insert("site_config", site_config);
    context.insert("menu_categories", menu_categories);
    context.insert("offers", offers);

    // Solo insertamos la página "Acerca de" si realmente tenemos su contenido.
    if let Some(ap) = about_page {
        context.insert("about_page", ap);
    }

    // Renderizamos la plantilla "index.html" con los datos del contexto.
    let rendered = tera.render("index.html", &context)
        .context("Fallo al renderizar la plantilla 'index.html'. Revisa si la plantilla existe y no tiene errores.")?;

    // Construimos la ruta completa del archivo de salida (ej. public/index.html).
    let output_file_path = output_dir.join("index.html");

    // Escribimos el HTML renderizado al archivo.
    fs::write(&output_file_path, rendered)
        .context(format!("Fallo al escribir el archivo: {}", output_file_path.display()))?;

    Ok(()) // Indica que la operación fue exitosa
}

/// Genera una página estática general (ej. about.html, contact.html, locations.html).
///
/// # Argumentos:
/// * `tera` - El motor de plantillas Tera.
/// * `output_dir` - El directorio de salida.
/// * `template_name` - El nombre de la plantilla HTML a usar (ej. "about.html"). Este también será el nombre del archivo de salida.
/// * `site_config` - La configuración global del sitio.
/// * `page_content` - El contenido específico de esta página (título, slug, HTML).
pub fn generate_static_page(
    tera: &Tera,
    output_dir: &Path,
    template_name: &str, // Ej: "about.html", "contact.html", "locations.html"
    site_config: &SiteConfig,
    page_content: &PageContent,
) -> Result<()> {
    let mut context = TeraContext::new();
    context.insert("site_config", site_config);
    context.insert("page", page_content); // La variable 'page' en la plantilla tendrá el contenido de esta página

    let rendered = tera.render(template_name, &context)
        .context(format!("Fallo al renderizar la plantilla '{}'. Revisa si la plantilla existe y no tiene errores.", template_name))?;

    // El nombre del archivo de salida será el mismo que el nombre de la plantilla (ej. public/about.html)
    let output_file_path = output_dir.join(template_name);
    fs::write(&output_file_path, rendered)
        .context(format!("Fallo al escribir el archivo: {}", output_file_path.display()))?;

    Ok(())
}

/// Genera la página del menú (menu.html).
///
/// # Argumentos:
/// * `tera` - El motor de plantillas Tera.
/// * `output_dir` - El directorio de salida.
/// * `site_config` - La configuración global del sitio.
/// * `menu_categories` - Todas las categorías y sus items de menú.
pub fn generate_menu_page(
    tera: &Tera,
    output_dir: &Path,
    site_config: &SiteConfig,
    menu_categories: &Vec<MenuCategory>,
) -> Result<()> {
    let mut context = TeraContext::new();
    context.insert("site_config", site_config);
    context.insert("menu_categories", menu_categories);

    let rendered = tera.render("menu.html", &context)
        .context("Fallo al renderizar la plantilla 'menu.html'. Revisa si la plantilla existe y no tiene errores.")?;

    let output_file_path = output_dir.join("menu.html");
    fs::write(&output_file_path, rendered)
        .context(format!("Fallo al escribir el archivo: {}", output_file_path.display()))?;

    Ok(())
}

/// Copia todos los archivos estáticos (CSS, JS, imágenes, etc.)
/// desde la carpeta de origen (`static/`) a la carpeta de salida (`public/static/`).
/// Esto se hace de forma recursiva, manteniendo la estructura de directorios.
///
/// # Argumentos:
/// * `static_source_dir` - La ruta al directorio de archivos estáticos de origen (ej. "static/").
/// * `output_dir` - La ruta al directorio de salida principal (ej. "public/").
pub fn copy_static_assets(static_source_dir: &Path, output_dir: &Path) -> Result<()> {
    // La carpeta estática dentro del directorio de salida (ej. public/static/)
    let static_output_dir = output_dir.join(
        static_source_dir
            .file_name() // Obtiene "static" como OsStr
            .unwrap_or(static_source_dir.as_os_str()) // Maneja el caso si static_source_dir es la raíz
    );

    // Asegurarse de que el directorio de salida estática exista. Si no, lo crea.
    fs::create_dir_all(&static_output_dir)
        .context(format!("Fallo al crear directorio estático de salida: {}", static_output_dir.display()))?;

    // `WalkDir` nos permite recorrer el directorio de origen y todos sus subdirectorios recursivamente.
    for entry in WalkDir::new(static_source_dir) {
        let entry = entry.context("Fallo al leer una entrada en el directorio estático de origen")?;
        let source_path = entry.path(); // La ruta del archivo o directorio actual en el origen

        // Obtenemos la parte de la ruta que es relativa al directorio `static_source_dir`.
        // Por ejemplo, si source_path es "static/css/style.css" y static_source_dir es "static/",
        // relative_path será "css/style.css".
        let relative_path = source_path.strip_prefix(static_source_dir)
            .context(format!("Fallo al obtener la ruta relativa para: {}", source_path.display()))?;

        // Construimos la ruta completa de destino combinando `static_output_dir` con la ruta relativa.
        // Siguiendo el ejemplo: "public/static/css/style.css".
        let dest_path = static_output_dir.join(relative_path);

        if source_path.is_file() {
            // Si la entrada actual es un archivo, lo copiamos a su destino.
            fs::copy(&source_path, &dest_path)
                .context(format!("Fallo al copiar archivo: {} a {}", source_path.display(), dest_path.display()))?;
        } else if source_path.is_dir() {
            // Si la entrada actual es un directorio, nos aseguramos de que el directorio de destino exista.
            // Esto crea las subcarpetas necesarias en `public/static/`.
            fs::create_dir_all(&dest_path)
                .context(format!("Fallo al crear subdirectorio estático: {}", dest_path.display()))?;
        }
    }
    Ok(())
}
