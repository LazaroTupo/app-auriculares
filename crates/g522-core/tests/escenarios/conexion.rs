//! Pasos de FT-01 · Conexión con headsetcontrol.

use cucumber::{given, then, when};
use g522_core::compat::Compatibility;
use g522_core::engine::RunError;

use crate::Mundo;
use crate::falso::muestra;

// US-01 · Comprobar headsetcontrol al arrancar

#[given(regex = r"^headsetcontrol (\S+) con api_version (\S+) está instalado$")]
fn instalado(m: &mut Mundo, version: String, api: String) {
    let json = muestra("g522-success-battery_available")
        .replacen(
            "\"version\": \"4.4.0\"",
            &format!("\"version\": \"{version}\""),
            1,
        )
        .replacen(
            "\"api_version\": \"1.10\"",
            &format!("\"api_version\": \"{api}\""),
            1,
        );
    m.falso.responder_json(&json, true);
}

#[given("headsetcontrol no está instalado")]
fn no_instalado(m: &mut Mundo) {
    m.falso.responder(Err(RunError::NotFound));
}

#[given(regex = r"^headsetcontrol informa api_version (\S+)$")]
fn informa_api(m: &mut Mundo, api: String) {
    let json = muestra("g522-success-battery_available").replacen(
        "\"api_version\": \"1.10\"",
        &format!("\"api_version\": \"{api}\""),
        1,
    );
    m.falso.responder_json(&json, true);
}

#[when("arranco la aplicación")]
fn arranco(m: &mut Mundo) {
    m.compat = Some(Compatibility::check(&m.motor()));
}

#[then("los controles quedan disponibles")]
fn controles_disponibles(m: &mut Mundo) {
    assert!(m.compat().controls_enabled());
}

#[then("los controles quedan desactivados")]
fn controles_desactivados(m: &mut Mundo) {
    assert!(!m.compat().controls_enabled());
}

#[then("no aparece ningún aviso")]
fn sin_aviso(m: &mut Mundo) {
    assert_eq!(m.compat().notice(), None);
}

#[then("veo un aviso que explica cómo instalarlo desde el PPA")]
fn aviso_ppa(m: &mut Mundo) {
    let aviso = m.compat().notice().expect("hay aviso");
    assert!(aviso.contains("ppa:sapd/headsetcontrol"), "{aviso}");
}

#[then("veo un aviso de versión incompatible")]
fn aviso_incompatible(m: &mut Mundo) {
    let aviso = m.compat().notice().expect("hay aviso");
    assert!(aviso.contains("incompatible"), "{aviso}");
}
