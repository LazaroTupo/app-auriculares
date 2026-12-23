//! Escenarios de las historias de usuario, ejecutados tal como están escritos en
//! `docs/requirements/features/`. Cada bloque `gherkin` se extrae a un `.feature`, etiquetado
//! con su historia (`@US-NN`). Solo se ejecutan las historias ya construidas, y en ellas un paso
//! sin implementar cuenta como fallo.

mod extraer;

use std::path::Path;

use cucumber::World as _;

/// Historias construidas: sus escenarios tienen que pasar.
const CONSTRUIDAS: &[&str] = &[];

#[derive(Debug, Default, cucumber::World)]
pub struct Mundo {}

fn main() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let salida = Path::new(env!("CARGO_TARGET_TMPDIR")).join("features");
    extraer::generar(&raiz.join("docs/requirements/features"), &salida)
        .expect("no se pudieron extraer los escenarios de los documentos");
    futures::executor::block_on(Mundo::cucumber().fail_on_skipped().filter_run_and_exit(
        salida,
        |_, _, escenario| {
            escenario
                .tags
                .iter()
                .any(|t| CONSTRUIDAS.contains(&t.as_str()))
        },
    ));
}
