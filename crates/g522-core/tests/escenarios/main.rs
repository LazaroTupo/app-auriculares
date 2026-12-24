//! Escenarios de las historias de usuario, ejecutados tal como están escritos en
//! `docs/requirements/features/`. Cada bloque `gherkin` se extrae a un `.feature`, etiquetado
//! con su historia (`@US-NN`). Solo se ejecutan las historias ya construidas, y en ellas un paso
//! sin implementar cuenta como fallo.

mod ajustes;
mod bateria;
mod conexion;
mod extraer;
mod falso;
mod idioma;
mod parametrico;
mod perfiles;
mod reaplicacion;

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use cucumber::World as _;
use cucumber::event::ScenarioFinished;
use cucumber::writer::Stats as _;
use futures::FutureExt as _;
use g522_core::ajustes::{Ajustes, ErrorDePerfil};
use g522_core::almacen::{Almacen, ErrorDeImportacion};
use g522_core::battery::{Aviso, TrayView};
use g522_core::compat::Compatibility;
use g522_core::connection::Connection;
use g522_core::ecualizador::Curva;
use g522_core::engine::{Device, HeadsetControlEngine, Outcome};
use g522_core::monitor::Monitor;
use g522_core::parametrico::Parametrico;
use g522_core::settings::{Clave, Setting};

use falso::FakeRunner;

/// Historias construidas: sus escenarios tienen que pasar. US-04 se comprueba a mano.
const CONSTRUIDAS: &[&str] = &[
    "US-01", "US-02", "US-03", "US-05", "US-06", "US-07", "US-08", "US-09", "US-10", "US-11",
    "US-12", "US-13", "US-14", "US-15", "US-16", "US-17", "US-18", "US-19", "US-20", "US-21",
    "US-22", "US-23",
];

/// Una carpeta temporal para lo que guarda un escenario, que se borra al terminar.
#[derive(Debug)]
pub struct CarpetaTemporal(PathBuf);

impl CarpetaTemporal {
    pub fn nueva() -> Self {
        static CONTADOR: AtomicUsize = AtomicUsize::new(0);
        let ruta = std::env::temp_dir().join(format!(
            "g522-escenario-{}-{}",
            std::process::id(),
            CONTADOR.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&ruta).expect("se puede crear la carpeta temporal");
        Self(ruta)
    }

    /// Un archivo dentro de la carpeta, como los que elige el usuario al exportar o importar.
    pub fn ruta(&self, nombre: &str) -> PathBuf {
        self.0.join(nombre)
    }

    pub fn almacen(&self) -> Almacen {
        Almacen::en(self.0.join("config"), self.0.join("estado"))
    }

    /// Deja un `perfiles.json` guardado de antes, que el coordinador cargará.
    pub fn escribir_perfiles(&self, json: &serde_json::Value) {
        let carpeta = self.0.join("config");
        std::fs::create_dir_all(&carpeta).expect("se puede crear la carpeta");
        std::fs::write(carpeta.join("perfiles.json"), json.to_string())
            .expect("se puede escribir el archivo");
    }
}

impl Drop for CarpetaTemporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[derive(Debug, Default, cucumber::World)]
pub struct Mundo {
    pub falso: FakeRunner,
    pub compat: Option<Compatibility>,
    pub resultado: Option<Vec<Outcome>>,
    pub conexion: Option<Connection>,
    pub monitor: Option<Monitor<HeadsetControlEngine<FakeRunner>>>,
    /// Cada vista nueva que el monitor mandó al icono.
    pub cambios: Vec<TrayView>,
    /// Cada aviso de batería baja que mandó el monitor.
    pub avisos: Vec<Aviso>,
    /// El último ajuste elegido en la ventana.
    pub elegido: Option<Setting>,
    /// Todos los ajustes elegidos, en orden.
    pub elegidos: Vec<Setting>,
    /// La curva tal como queda tras mover una banda, sin enviarla.
    pub curva_editada: Option<Curva>,
    /// Los filtros tal como quedan tras mover uno, sin enviarlos.
    pub parametrico_editado: Option<Parametrico>,
    /// Cuántas llamadas había recibido headsetcontrol antes de un paso.
    pub llamadas_antes: usize,
    /// El último perfil nombrado en un paso.
    pub perfil: Option<String>,
    /// Lo que respondió el coordinador a la última orden sobre un perfil.
    pub resultado_perfil: Option<Result<String, ErrorDePerfil>>,
    /// Los ajustes de un perfil antes de un cambio.
    pub ajustes_antes: Option<Vec<Setting>>,
    /// La última curva propia nombrada en un paso.
    pub curva: Option<String>,
    /// La carpeta donde el coordinador guarda los ajustes; sin ella no guarda nada.
    pub carpeta: Option<CarpetaTemporal>,
    /// Los perfiles Juegos y Películas se guardaron de antes, con ajustes conocidos.
    pub perfiles_de_antes: bool,
    /// La carpeta de los archivos que el usuario exporta o importa.
    pub archivos: Option<CarpetaTemporal>,
    /// El último archivo preparado para importarlo.
    pub archivo: Option<PathBuf>,
    /// Lo que respondió el coordinador al importar.
    pub resultado_importacion: Option<Result<Vec<String>, ErrorDeImportacion>>,
    /// Todos los ajustes justo antes de importar.
    pub ajustes_previos: Option<Ajustes>,
    /// Lo que el paquete instala para arrancar con la sesión.
    pub arranque: Option<reaplicacion::Arranque>,
    /// Si los G522 están encendidos y al alcance del receptor.
    pub encendidos: bool,
    /// Cada aviso de ajustes que no se aplicaron al volver a aplicar el perfil.
    pub no_aplicados: Vec<Vec<Clave>>,
    /// La ganancia de una banda del ecualizador, para ver cómo se escribe.
    pub ganancia: Option<f32>,
    /// Reloj simulado: un instante de partida y lo que ha avanzado desde entonces.
    inicio: Option<Instant>,
    transcurrido: Duration,
}

impl Mundo {
    pub fn ahora(&mut self) -> Instant {
        *self.inicio.get_or_insert_with(Instant::now) + self.transcurrido
    }

    pub fn avanzar(&mut self, segundos: u64) {
        self.transcurrido += Duration::from_secs(segundos);
    }

    /// El coordinador, creado la primera vez que se usa. Si el escenario tiene carpeta, arranca
    /// con lo guardado en ella y guarda allí cada cambio.
    pub fn coordinador(&mut self) -> &mut Monitor<HeadsetControlEngine<FakeRunner>> {
        let motor = self.motor();
        let almacen = self.carpeta.as_ref().map(CarpetaTemporal::almacen);
        self.monitor.get_or_insert_with(|| match almacen {
            Some(almacen) => Monitor::new(motor).con_almacen(almacen),
            None => Monitor::new(motor),
        })
    }

    /// Cerrar la aplicación y volver a abrirla: un coordinador nuevo con lo guardado.
    pub fn reabrir(&mut self) {
        self.monitor = None;
        self.coordinador();
    }

    /// Elegir un ajuste en la ventana: el coordinador lo envía a headsetcontrol.
    pub fn aplicar(&mut self, ajuste: Setting) {
        self.elegido = Some(ajuste);
        self.elegidos.push(ajuste);
        self.coordinador().aplicar(ajuste);
    }

    /// Una consulta del monitor de conexión, en el instante simulado.
    pub fn consultar_bateria(&mut self) {
        let ahora = self.ahora();
        let paso = self.coordinador().step(ahora);
        self.cambios.extend(paso.vista);
        self.avisos.extend(paso.aviso);
        if !paso.no_aplicados.is_empty() {
            self.no_aplicados.push(paso.no_aplicados);
        }
    }

    pub fn vista(&self) -> TrayView {
        self.monitor
            .as_ref()
            .and_then(Monitor::view)
            .expect("el icono todavía no muestra nada")
    }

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

/// El resultado de cada escenario ejecutado: su historia, su nombre y si pasó.
static RESULTADOS: Mutex<Vec<(String, String, bool)>> = Mutex::new(Vec::new());

/// Escribe el resultado de cada escenario en JSON, para `docs/test-results.md`.
fn escribir_resultados(ruta: &Path) {
    let resultados = RESULTADOS.lock().map(|r| r.clone()).unwrap_or_default();
    let filas: Vec<_> = resultados
        .iter()
        .map(|(historia, escenario, paso)| {
            serde_json::json!({
                "us": historia,
                "escenario": escenario,
                "resultado": if *paso { "pass" } else { "fail" },
            })
        })
        .collect();
    let texto = serde_json::to_string_pretty(&filas).expect("los resultados se pasan a JSON");
    std::fs::write(ruta, texto).expect("se pueden escribir los resultados");
}

fn main() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let salida = Path::new(env!("CARGO_TARGET_TMPDIR")).join("features");
    extraer::generar(&raiz.join("docs/requirements/features"), &salida)
        .expect("no se pudieron extraer los escenarios de los documentos");
    let cucumber = Mundo::cucumber()
        .fail_on_skipped()
        .after(|_, _, escenario, fin, _| {
            let historia = escenario
                .tags
                .iter()
                .find(|t| t.starts_with("US-"))
                .cloned()
                .unwrap_or_default();
            // Un paso sin implementar (saltado) cuenta como fallo, igual que en el resumen.
            let paso = matches!(fin, ScenarioFinished::StepPassed);
            if let Ok(mut resultados) = RESULTADOS.lock() {
                resultados.push((historia, escenario.name.clone(), paso));
            }
            async {}.boxed_local()
        });
    let resumen = futures::executor::block_on(cucumber.filter_run(salida, |_, _, escenario| {
        escenario
            .tags
            .iter()
            .any(|t| CONSTRUIDAS.contains(&t.as_str()))
    }));
    // Con `G522_RESULTADOS=<archivo>`, el resultado de cada escenario queda en ese archivo.
    if let Some(ruta) = std::env::var_os("G522_RESULTADOS") {
        escribir_resultados(Path::new(&ruta));
    }
    if resumen.execution_has_failed() {
        panic!(
            "fallaron {} pasos; errores de lectura: {}; errores de ganchos: {}",
            resumen.failed_steps(),
            resumen.parsing_errors(),
            resumen.hook_errors()
        );
    }
}
