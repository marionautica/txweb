// src/main.rs - ¡ESTE ES EL CÓDIGO FINAL DE main.rs!

// Importar módulos de nuestro propio proyecto
mod models;          // Para usar las estructuras de datos que definiremos
mod content_reader;  // Para leer los archivos de contenido
mod template_engine; // <--- Aún no lo hemos creado, por ahora, comentar
mod page_generator;  // <--- Aún no lo hemos creado, por ahora, comentar

// Importar crates externos
use anyhow::{Result, Context}; // Para un manejo de errores robusto y amigable
use std::path::{Path, PathBuf}; // Para trabajar con rutas de archivos y directorios
use std::fs; // Para operaciones del sistema de archivos, como crear directorios

// Constantes para las rutas de las carpetas de nuestro proyecto
const CONTENT_DIR: &str = "content";
const TEMPLATES_DIR: &str = "src/templates";
const STATIC_DIR: &str = "static";
const OUTPUT_DIR: &str = "public"; // La carpeta donde se generará el sitio final

fn main() -> Result<()> {
    println!("🚀 Generador de Sitio Estático en Rust 🚀");
    println!("---------------------------------------");

    // 1. Preparar el entorno: Crear el directorio de salida si no existe
    let output_path = PathBuf::from(OUTPUT_DIR);
    fs::create_dir_all(&output_path)
        .context(format!("Fallo al crear el directorio de salida: {}", output_path.display()))?;
    println!("Carpeta de salida '{}' verificada/creada.", OUTPUT_DIR);

    // 2. Inicializar el motor de plantillas Tera
     let tera = template_engine::init_tera(TEMPLATES_DIR)
         .context("Fallo al inicializar el motor de plantillas Tera")?;
    println!("Motor de plantillas Tera inicializado con plantillas de '{}'.", TEMPLATES_DIR);
    // println!("-> (PENDIENTE) Inicializar motor de plantillas Tera.");


    // 3. Cargar la configuración global del sitio       
    let content_base_path = Path::new(CONTENT_DIR); // <--- SOLO LA RUTA DEL DIRECTORIO CONTENT
    let site_config = content_reader::load_config(&content_base_path) // <--- PASA SOLO EL DIRECTORIO BASE
            .context(format!("Fallo al cargar la configuración del sitio desde '{}'", CONTENT_DIR))?;        
    println!("Configuración del sitio cargada: {}", site_config.site_name);


    // 4. Cargar el contenido del menú
    let menu_path = Path::new(CONTENT_DIR).join("menu");
    let menu_categories = content_reader::load_menu_categories(&menu_path)
        .context(format!("Fallo al cargar las categorías del menú desde '{}'", menu_path.display()))?;
    println!("Menú cargado con {} categorías.", menu_categories.len());

    // 5. Cargar las ofertas
    let offers = content_reader::load_offers(&content_base_path)
        .context(format!("Fallo al cargar las ofertas desde '{}/offers.yaml'", CONTENT_DIR))?;
    println!("Ofertas cargadas con {} elementos.", offers.len());
     
    // 6. Cargar el contenido de las páginas estáticas (about, contact, locations)
    let pages_path = Path::new(CONTENT_DIR).join("pages");
    let pages = content_reader::load_pages(&pages_path)
        .context(format!("Fallo al cargar las páginas desde '{}'", pages_path.display()))?;
    println!("Páginas estáticas cargadas: {}.", pages.len());

    // --- GENERACIÓN DE PÁGINAS HTML ---

    println!("\n⚙️ Generando páginas HTML...");

    // Estas llamadas están comentadas porque `template_engine` y `page_generator`
    // aún no han sido implementados. Las activaremos después.
    //println!("-> (PENDIENTE) Generar página de inicio (index.html).");
    //println!("-> (PENDIENTE) Generar página 'Acerca de' (about.html).");
    //println!("-> (PENDIENTE) Generar página 'Contacto' (contact.html).");
    //println!("-> (PENDIENTE) Generar página 'Ubicaciones' (locations.html).");
    //println!("-> (PENDIENTE) Generar página del Menú (menu.html).");


    // 7. Generar la página de inicio (index.html)
    page_generator::generate_index_page(
         &tera,
         &output_path,
         &site_config,
         &menu_categories,
         &offers,
         &pages.iter().find(|p| p.slug == "about").cloned(),
     ).context("Fallo al generar la página de inicio")?;
     println!("  - index.html generado.");

    // 8. Generar la página "Acerca de" (about.html)
     if let Some(about_page) = pages.iter().find(|p| p.slug == "about") {
         page_generator::generate_static_page(
             &tera,
             &output_path,
             "about.html", //plantilla de salida
             &site_config,
             about_page
         ).context("Fallo al generar la página 'Acerca de'")?;
         println!("  - about.html generado.");
     } else {
         println!("  - Advertencia: No se encontró 'about.md'. Saltando la generación de about.html.");
     }

    // 9. Generar la página de Contacto (contact.html)
     if let Some(contact_page) = pages.iter().find(|p| p.slug == "contact") {
         page_generator::generate_static_page(
             &tera,
             &output_path,
             "contact.html",
             &site_config,
             contact_page
         ).context("Fallo al generar la página 'Contacto'")?;
         println!("  - contact.html generado.");
     } else {
         println!("  - Advertencia: No se encontró 'contact.md'. Saltando la generación de contact.html.");
     }

    // 10. Generar la página de Ubicaciones (locations.html)
     if let Some(locations_page) = pages.iter().find(|p| p.slug == "locations") {
         page_generator::generate_static_page(
             &tera,
             &output_path,
             "locations.html",
             &site_config,
             locations_page
         ).context("Fallo al generar la página 'Ubicaciones'")?;
         println!("  - locations.html generado.");
     } else {
         println!("  - Advertencia: No se encontró 'locations.md'. Saltando la generación de locations.html.");
     }


     // 11. Generar la página del Menú (menu.html)
     page_generator::generate_menu_page(
         &tera,
         &output_path,
         &site_config,
         &menu_categories
     ).context("Fallo al generar la página del menú")?;
     println!("  - menu.html generado.");

    // 12. Copiar archivos estáticos (CSS, JS, imágenes)
    println!("\n📦 Copiando archivos estáticos...");
    let static_source_path = PathBuf::from(STATIC_DIR);
     page_generator::copy_static_assets(&static_source_path, &output_path)
         .context(format!("Fallo al copiar archivos estáticos de '{}' a '{}'", STATIC_DIR, OUTPUT_DIR))?;
     println!("Archivos estáticos copiados de '{}' a '{}'.", STATIC_DIR, OUTPUT_DIR);


    println!("\n✅ Proceso de carga de contenido completado. ¡Siguientes pasos pendientes! ✅");
    Ok(()) // Indica que todo salió bien (hasta donde llegamos)
}
