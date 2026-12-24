//! NFR-11: una respuesta inesperada de headsetcontrol no cierra la aplicación. Con cada una de las
//! 12 salidas (las 7 del simulador, `--test-device 0` a `6`, guardadas en
//! `tests/fixtures/headsetcontrol/`, y 5 defectuosas) se recorre todo lo que lee lo que devuelve
//! headsetcontrol: la comprobación al arrancar, aplicar un ajuste, la consulta del coordinador con
//! un perfil activo (que también vuelve a aplicarlo y reintenta) y aplicar todos los ajustes.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

use g522_core::compat::Compatibility;
use g522_core::engine::{Device, HeadsetControlEngine, RunError, RunOutput, Runner};
use g522_core::monitor::Monitor;
use g522_core::settings::Setting;
use g522_core::textos::Idioma;

/// headsetcontrol falso que responde siempre lo mismo.
struct Fijo(Result<RunOutput, RunError>);

impl Runner for Fijo {
    fn run(&self, _args: &[String]) -> Result<RunOutput, RunError> {
        self.0.clone()
    }
}

fn muestra(nombre: &str) -> String {
    let ruta = format!(
        "{}/../../tests/fixtures/headsetcontrol/{nombre}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(ruta).expect("la muestra existe")
}

fn salida(stdout: impl Into<String>, success: bool) -> Result<RunOutput, RunError> {
    Ok(RunOutput {
        stdout: stdout.into(),
        success,
    })
}

/// Las 12 salidas de NFR-11, con su nombre.
fn salidas() -> Vec<(String, Result<RunOutput, RunError>)> {
    let mut salidas: Vec<_> = (0..=6)
        .map(|n| {
            (
                format!("simulador --test-device {n}"),
                salida(muestra(&format!("simulador-{n}")), true),
            )
        })
        .collect();
    let completa = muestra("simulador-0");
    let mut sin_devices: serde_json::Value = serde_json::from_str(&completa).unwrap();
    sin_devices.as_object_mut().unwrap().remove("devices");
    let mut api_2: serde_json::Value = serde_json::from_str(&completa).unwrap();
    api_2["api_version"] = "2.0".into();
    salidas.extend([
        ("vacía".to_string(), salida("", true)),
        (
            "JSON cortado".to_string(),
            salida(&completa[..completa.len() / 2], true),
        ),
        (
            "sin devices".to_string(),
            salida(sin_devices.to_string(), true),
        ),
        (
            "api_version 2.0".to_string(),
            salida(api_2.to_string(), true),
        ),
        (
            "el proceso termina con error".to_string(),
            salida("error: no se pudo abrir el dispositivo", false),
        ),
    ]);
    salidas
}

/// Todo lo que lee la salida de headsetcontrol, con esa salida.
fn recorrer(respuesta: Result<RunOutput, RunError>) {
    let motor = || HeadsetControlEngine::new(Fijo(respuesta.clone()), Device::G522);
    let compat = Compatibility::check(&motor());
    let _ = (compat.controls_enabled(), compat.notice(Idioma::Espanol));

    let mut coordinador = Monitor::new(motor());
    coordinador
        .crear_perfil("Juegos")
        .expect("el nombre es válido");
    coordinador.aplicar(Setting::Sidetone(3));
    coordinador.aplicar(Setting::Lights(false));
    for _ in 0..3 {
        let _ = coordinador.step(Instant::now());
    }
    coordinador.pedir_reaplicar();
    let _ = coordinador.step(Instant::now());

    let _ = motor().apply(&[
        Setting::EqualizerPreset(3),
        Setting::Sidetone(5),
        Setting::InactiveTime(30),
        Setting::Lights(true),
        Setting::VoicePrompts(false),
        Setting::MicMuteLed(true),
    ]);
}

#[test]
fn ninguna_de_las_12_salidas_cierra_la_aplicacion() {
    let salidas = salidas();
    assert_eq!(salidas.len(), 12);
    let cierres: Vec<String> = salidas
        .into_iter()
        .filter_map(|(nombre, respuesta)| {
            catch_unwind(AssertUnwindSafe(|| recorrer(respuesta)))
                .is_err()
                .then_some(nombre)
        })
        .collect();
    assert!(cierres.is_empty(), "cierran la aplicación: {cierres:?}");
}
