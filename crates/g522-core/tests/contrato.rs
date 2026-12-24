//! Contrato con el headsetcontrol instalado: que su salida real sigue siendo la que la aplicación
//! entiende. Necesita headsetcontrol, así que no corre en CI:
//! `cargo test -- --ignored contrato`. Repetirlo tras cada actualización de headsetcontrol.

use g522_core::compat::Compatibility;
use g522_core::connection::{Battery, Connection};
use g522_core::engine::{Device, Engine, HeadsetControlEngine, ProcessRunner};
use g522_core::parametrico::{con_filtro, desde_bandas};
use g522_core::settings::Setting;

fn simulador(n: u8) -> HeadsetControlEngine<ProcessRunner> {
    HeadsetControlEngine::new(ProcessRunner::headsetcontrol(), Device::Simulator(n))
}

#[test]
#[ignore = "necesita headsetcontrol instalado"]
fn contrato_el_headsetcontrol_instalado_es_compatible() {
    let c = Compatibility::check(&simulador(0));
    assert!(c.controls_enabled(), "{c:?}");
}

#[test]
#[ignore = "necesita headsetcontrol instalado"]
fn contrato_el_simulador_confirma_los_ajustes_enviados() {
    let r = simulador(0)
        .apply(&[
            Setting::EqualizerPreset(3),
            Setting::Sidetone(4),
            Setting::Lights(true),
            Setting::InactiveTime(30),
            Setting::VoicePrompts(false),
            Setting::MicMuteLed(true),
        ])
        .expect("headsetcontrol responde");
    assert!(r.iter().all(|o| o.applied), "{r:?}");
}

#[test]
#[ignore = "necesita headsetcontrol instalado"]
fn contrato_el_simulador_distingue_conectado_apagado_y_cargando() {
    let conexion = |n| simulador(n).connection().expect("headsetcontrol responde");
    assert!(matches!(conexion(0), Connection::Connected(_)));
    assert_eq!(conexion(1), Connection::Off);
    assert!(matches!(
        conexion(2),
        Connection::Connected(Battery { charging: true, .. })
    ));
}

#[test]
#[ignore = "necesita headsetcontrol instalado"]
fn contrato_el_simulador_acepta_el_parametrico_tal_como_se_envia() {
    let filtros = con_filtro(desde_bandas([0.0; 10]), 2, 180.0, 4.0, 1.4);
    let r = simulador(0)
        .apply(&[Setting::EqualizerParametric(filtros)])
        .expect("headsetcontrol responde");
    assert!(r.iter().all(|o| o.applied), "{r:?}");
}

#[test]
#[ignore = "necesita headsetcontrol instalado"]
fn contrato_se_entienden_las_salidas_del_simulador() {
    for n in 0..=6 {
        let r = simulador(n).query().expect("la salida se entiende");
        assert!(r.api_version.starts_with("1."), "simulador {n}: {r:?}");
    }
}
