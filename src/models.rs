// Importamos 'Deserialize' de 'serde' para poder convertir datos de YAML a nuestras structs.
use serde::{Deserialize, Serialize};
// Importamos HashMap para los enlaces de redes sociales, ya que puede ser una colección de clave-valor.
use std::collections::HashMap;

/// Estructura para la configuración global del sitio (leída de content/config.yaml)
#[derive(Debug, Deserialize, Serialize, Clone)] // 'Debug' nos ayuda a imprimirla para depurar, 'Deserialize' para leer YAML
pub struct SiteConfig {
    pub site_name: String,
    pub tagline: String,
    pub contact_email: String,
    pub phone_number: String,
    pub address: String,
    pub opening_hours: Vec<String>, // Una lista de cadenas para los horarios
    #[serde(default)] // Si 'social_media' no está en el YAML, usa el valor por defecto (un HashMap vacío)
    pub social_media: HashMap<String, String>, // Ej: {"facebook": "https://fb.com/..."}
}

/// Estructura para un solo elemento del menú (parte de MenuCategory)
#[derive(Debug, Deserialize, Serialize, Clone)]// 'Clone' es útil si queremos pasar copias de estos items
pub struct MenuItem {
    pub name: String,
    pub description: String,
    pub price: f32, // Usamos f32 para números con decimales, como precios
    pub image: Option<String>, // 'Option<String>' significa que la imagen es opcional (puede o no estar)
    pub allergens: Option<Vec<String>>, // Lista de alérgenos, también opcional
}

/// Estructura para una categoría de menú completa (leída de content/menu/*.yaml)
#[derive(Debug, Deserialize, Serialize, Clone)] 
pub struct MenuCategory {
    pub category_name: String, // Ej: "Platillos Mexicanos"
    pub items: Vec<MenuItem>,  // Una lista de los platillos en esta categoría
}

/// Estructura para una oferta especial (leída de content/offers.yaml)
#[derive(Debug, Deserialize, Serialize, Clone)] 
pub struct Offer {
    pub title: String,
    pub description: String,
    pub expiration_date: Option<String>, // La fecha de expiración es opcional
    pub image: Option<String>,           // La imagen de la oferta es opcional
}

/// Estructura para el contenido de una página estática (leída de content/pages/*.md)
/// Nota: Los campos 'content_markdown' y 'content_html' no se deserializan directamente,
/// sino que se llenan después de leer el archivo .md
#[derive(Debug, Deserialize, Serialize, Clone)] 
pub struct PageContent {
    pub title: String, // El título de la página (viene del 'front matter' del Markdown)
    pub slug: String,  // Un identificador único y amigable para la URL (ej: "about", "contact")
    // #[serde(skip)] // Opcional: indica a Serde que ignore este campo al deserializar,
                      // porque lo llenaremos manualmente.
    pub content_markdown: String, // El contenido Markdown original
    // #[serde(skip)] // Opcional: similar al anterior
    pub content_html: String,     // El contenido ya convertido a HTML
}