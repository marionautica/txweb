// --- Importaciones ---
// Módulos de la librería estándar de Rust (para trabajar con archivos y rutas)
use std::fs; // Para leer archivos del sistema de archivos
use std::path::Path; // Para manejar rutas de archivos (PathBuf es útil para construir rutas)

// Crates externos que añadimos en Cargo.toml
use anyhow::{Result, Context, anyhow}; // Para un manejo de errores sencillo y robusto
use serde::de::DeserializeOwned; // Necesario para la función genérica `parse_yaml`
use serde::Deserialize; // <--- CORRECCIÓN 1: Necesitamos importar Deserialize aquí para el derive
use pulldown_cmark::{Parser, html::push_html}; // <--- CORRECCIÓN 2: `Html` no está directamente, es `html::push_html`

// Nuestro propio módulo `models` donde definimos las estructuras de datos
use crate::models::{SiteConfig, MenuCategory, Offer, PageContent};

// --- Funciones Auxiliares (Ayudantes internos del módulo) ---

/// Ayudante genérico para leer y parsear cualquier archivo YAML en una estructura Rust.
/// `T: DeserializeOwned` significa que puede deserializar a cualquier tipo `T` que sea 'deserializable'.
fn parse_yaml<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let file_content = fs::read_to_string(path)
        .context(format!("Fallo al leer archivo YAML: {}", path.display()))?;

    serde_yaml::from_str(&file_content)
        .context(format!("Fallo al parsear YAML del archivo: {}", path.display()))
}

/// Estructura interna para leer el "front matter" (YAML en la parte superior) de los archivos Markdown.
#[derive(Debug, Deserialize)] // <--- CORRECCIÓN 3: Aseguramos que `Deserialize` se deriva para esta struct también
struct PageFrontMatter {
    pub title: String,
    pub slug: String,
}

/// Ayudante para leer un archivo Markdown que puede tener 'front matter' (YAML al principio).
fn parse_markdown_with_front_matter(path: &Path) -> Result<PageContent> {
    let file_content = fs::read_to_string(path)
        .context(format!("Fallo al leer archivo Markdown: {}", path.display()))?;

    let parts: Vec<&str> = file_content.splitn(3, "---").collect();

    if parts.len() < 3 || !parts[0].trim().is_empty() {
        return Err(anyhow!(
            "Formato de front matter inválido para {}. Se esperaba '---' al inicio.",
            path.display()
        ));
    }

    let front_matter_str = parts[1];
    let markdown_content_str = parts[2];

    let front_matter: PageFrontMatter = serde_yaml::from_str(front_matter_str)
        .context(format!("Fallo al parsear el front matter en archivo: {}", path.display()))?;

    let parser = Parser::new(markdown_content_str);
    let mut html_output = String::new();
    // <--- CORRECCIÓN 4: Usamos `push_html` directamente del módulo `html` de pulldown_cmark
    push_html(&mut html_output, parser);

    Ok(PageContent {
        title: front_matter.title,
        slug: front_matter.slug,
        content_markdown: markdown_content_str.to_string(),
        content_html: html_output,
    })
}

// --- Funciones Públicas (Las que llamará `main.rs`) ---

pub fn load_config(content_dir: &Path) -> Result<SiteConfig> {
    let config_path = content_dir.join("config.yaml");
    parse_yaml(&config_path)
        .context("Error al cargar la configuración del sitio")
}

pub fn load_menu_categories(menu_dir: &Path) -> Result<Vec<MenuCategory>> {
    let mut categories = Vec::new();

    let entries = fs::read_dir(menu_dir)
        .context(format!("Fallo al leer el directorio de menú: {}", menu_dir.display()))?;

    for entry in entries {
        let entry = entry.context("Fallo al leer una entrada del directorio")?;
        let path = entry.path();

        if path.is_file() && path.extension().map_or(false, |ext| ext == "yaml") {
            let category = parse_yaml::<MenuCategory>(&path)
                .context(format!("Error al parsear categoría de menú desde: {}", path.display()))?;
            categories.push(category);
        }
    }
    Ok(categories)
}

pub fn load_offers(content_dir: &Path) -> Result<Vec<Offer>> {
    let offers_path = content_dir.join("offers.yaml");
    parse_yaml(&offers_path)
        .context("Error al cargar las ofertas")
}

pub fn load_pages(pages_dir: &Path) -> Result<Vec<PageContent>> {
    let mut pages = Vec::new();

    let entries = fs::read_dir(pages_dir)
        .context(format!("Fallo al leer el directorio de páginas: {}", pages_dir.display()))?;

    for entry in entries {
        let entry = entry.context("Fallo al leer una entrada del directorio")?;
        let path = entry.path();

        if path.is_file() && path.extension().map_or(false, |ext| ext == "md") {
            let page = parse_markdown_with_front_matter(&path)
                .context(format!("Error al parsear página desde: {}", path.display()))?;
            pages.push(page);
        }
    }
    Ok(pages)
}
