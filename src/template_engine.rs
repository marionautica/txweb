// Importamos la librería Tera
use tera::Tera;
// Importamos `Result` y `Context` de `anyhow` para el manejo de errores
use anyhow::{Result, Context};
//use std::path::Path;

/// Inicializa y configura el motor de plantillas Tera.
///
/// Recibe la ruta al directorio donde se encuentran las plantillas HTML.
///
/// # Argumentos:
/// * `templates_dir` - Una cadena que representa la ruta base de las plantillas (ej. "src/templates").
///
/// # Retorna:
/// * `Result<Tera>` - Un objeto `Tera` configurado si todo sale bien, o un error si hay problemas.
pub fn init_tera(templates_dir: &str) -> Result<Tera> {
    // Construye el patrón de búsqueda para las plantillas.
    // "**/*" significa "cualquier archivo en cualquier subdirectorio".
    // Por ejemplo, si templates_dir es "src/templates", el patrón será "src/templates/**/*".
    let template_pattern = format!("{}/**/*", templates_dir);

    // Intenta crear una nueva instancia de Tera usando el patrón.
    // `.context()` añade un mensaje de error descriptivo si la inicialización falla.
    let tera = Tera::new(&template_pattern)
        .context(format!("Fallo al inicializar Tera con el patrón: {}", template_pattern))?;

    // Si Tera se inicializa correctamente, lo devolvemos.
    Ok(tera)
}
