//! Escenarios de las historias de usuario, ejecutados tal como están escritos en
//! `docs/requirements/features/`. Cada bloque `gherkin` se extrae a un `.feature`, etiquetado
//! con su historia (`@US-NN`). Solo se ejecutan las historias ya construidas, y en ellas un paso
//! sin implementar cuenta como fallo.

mod conexion;
mod extraer;
mod falso;

use std::path::Path;

use cucumber::World as _;
use g522_core::compat::Compatibility;
use g522_core::connection::Connection;
use g522_core::engine::{Device, HeadsetControlEngine, Outcome};

use falso::FakeRunner;

/// Historias construidas: sus escenarios tienen que pasar.
const CONSTRUIDAS: &[&str] = &["US-01", "US-02", "US-03"];

#[derive(Debug, Default, cucumber::World)]
pub struct Mundo {
    pub falso: FakeRunner,
    pub compat: Option<Compatibility>,
    pub resultado: Option<Vec<Outcome>>,
    pub conexion: Option<Connection>,
}

impl Mundo {
    pub fn motor(&self) -> HeadsetControlEngine<FakeRunner> {
        HeadsetControlEngine::new(self.falso.clone(), Device::G522)
    }

    pub fn compat(&self) -> &Compatibility {
        self.compat
            .as_ref()
            .expect("antes hay que arrancar la aplicación")
    }

    pub fn resultado(&self) -> &[Outcome] {
        self.resultado
            .as_deref()
            .expect("antes hay que enviar ajustes")
    }
}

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
