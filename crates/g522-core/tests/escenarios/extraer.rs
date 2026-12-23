//! Convierte los documentos de funcionalidad en archivos `.feature` para cucumber.

use std::fs;
use std::io;
use std::path::Path;

/// Escribe un `.feature` por cada `FT-*.md` de `origen`, con cada escenario etiquetado con la
/// historia (`### US-NN`) bajo la que está escrito.
pub fn generar(origen: &Path, salida: &Path) -> io::Result<()> {
    fs::create_dir_all(salida)?;
    let mut documentos: Vec<_> = fs::read_dir(origen)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    documentos.sort();
    for documento in documentos {
        let texto = fs::read_to_string(&documento)?;
        let nombre = documento
            .file_stem()
            .expect("un documento siempre tiene nombre")
            .to_string_lossy()
            .into_owned();
        fs::write(salida.join(format!("{nombre}.feature")), feature(&texto))?;
    }
    Ok(())
}

fn feature(texto: &str) -> String {
    let titulo = texto
        .lines()
        .find_map(|l| l.strip_prefix("# "))
        .unwrap_or("Funcionalidad");
    let mut salida = format!("Feature: {titulo}\n\n");
    let (mut historia, mut dentro) = (String::new(), false);
    for linea in texto.lines() {
        if let Some(resto) = linea.strip_prefix("### ") {
            historia = resto.split_whitespace().next().unwrap_or("").to_string();
        } else if linea.trim_start().starts_with("```gherkin") {
            dentro = true;
        } else if dentro && linea.trim_start().starts_with("```") {
            dentro = false;
            salida.push('\n');
        } else if dentro {
            if linea.trim_start().starts_with("Scenario:") {
                salida.push_str(&format!("  @{historia}\n"));
            }
            salida.push_str(&format!("  {linea}\n"));
        }
    }
    salida
}
