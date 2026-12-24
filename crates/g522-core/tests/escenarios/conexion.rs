//! Pasos de FT-01 · Conexión con headsetcontrol.

use cucumber::{given, then, when};
use g522_core::compat::Compatibility;
use g522_core::connection::Connection;
use g522_core::engine::{Engine, RunError};
use g522_core::settings::Setting;
use g522_core::textos::Idioma;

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
    assert_eq!(m.compat().notice(Idioma::Espanol), None);
}

#[then("veo un aviso que explica cómo instalarlo desde el PPA")]
fn aviso_ppa(m: &mut Mundo) {
    let aviso = m.compat().notice(Idioma::Espanol).expect("hay aviso");
    assert!(aviso.contains("ppa:sapd/headsetcontrol"), "{aviso}");
}

#[then("veo un aviso de versión incompatible")]
fn aviso_incompatible(m: &mut Mundo) {
    let aviso = m.compat().notice(Idioma::Espanol).expect("hay aviso");
    assert!(aviso.contains("incompatible"), "{aviso}");
}

// US-02 · Aplicar ajustes con confirmación

/// Respuesta de headsetcontrol al aplicar, con el estado de cada capacidad en `actions`.
fn respuesta(acciones: &[(&str, &str)]) -> String {
    let acciones: Vec<String> = acciones
        .iter()
        .map(|(cap, estado)| {
            format!(
                r#"{{"capability":"{cap}","device":"Logitech G522 LIGHTSPEED","status":"{estado}"}}"#
            )
        })
        .collect();
    format!(
        r#"{{"name":"HeadsetControl","version":"4.4.0","api_version":"1.10","actions":[{}],"device_count":1,"devices":[{{"status":"success"}}]}}"#,
        acciones.join(",")
    )
}

fn enviar(m: &mut Mundo, ajustes: &[Setting]) {
    m.resultado = Some(m.motor().apply(ajustes).expect("headsetcontrol responde"));
}

fn resultado_de(m: &Mundo, capacidad: &str) -> bool {
    m.resultado()
        .iter()
        .find(|o| o.setting.capability() == capacidad)
        .expect("se envió ese ajuste")
        .applied
}

#[given("los G522 están conectados")]
fn conectados(_m: &mut Mundo) {
    // El headsetcontrol falso responde como lo hace con los G522 conectados.
}

#[given("además de los G522 hay otro auricular compatible conectado")]
fn otro_auricular(_m: &mut Mundo) {
    // headsetcontrol solo actúa sobre el dispositivo de -d; sin -d, con dos dispositivos,
    // rechaza todas las órdenes (comprobado el 2026-12-22).
}

#[when("la aplicación envía el sidetone y las luces a la vez")]
fn envia_sidetone_y_luces(m: &mut Mundo) {
    m.falso.responder_json(
        &respuesta(&[("CAP_SIDETONE", "success"), ("CAP_LIGHTS", "success")]),
        true,
    );
    enviar(m, &[Setting::Sidetone(5), Setting::Lights(true)]);
}

#[when("headsetcontrol devuelve failure para las luces y success para el sidetone")]
fn fallan_las_luces(m: &mut Mundo) {
    m.falso.responder_json(
        &respuesta(&[("CAP_SIDETONE", "success"), ("CAP_LIGHTS", "failure")]),
        true,
    );
    enviar(m, &[Setting::Sidetone(5), Setting::Lights(true)]);
}

#[when("la aplicación envía un ajuste")]
fn envia_un_ajuste(m: &mut Mundo) {
    m.falso
        .responder_json(&respuesta(&[("CAP_LIGHTS", "success")]), true);
    enviar(m, &[Setting::Lights(false)]);
}

#[then("headsetcontrol recibe una sola llamada con -d 046d:0b18")]
fn una_sola_llamada(m: &mut Mundo) {
    let llamadas = m.falso.llamadas();
    assert_eq!(llamadas.len(), 1, "{llamadas:?}");
    assert!(llamadas[0].windows(2).any(|w| w == ["-d", "046d:0b18"]));
}

#[then("solo lo reciben los G522")]
fn solo_los_g522(m: &mut Mundo) {
    let llamadas = m.falso.llamadas();
    assert_eq!(llamadas.len(), 1, "{llamadas:?}");
    let destinos: Vec<_> = llamadas[0]
        .windows(2)
        .filter(|w| w[0] == "-d")
        .map(|w| w[1].as_str())
        .collect();
    assert_eq!(destinos, ["046d:0b18"]);
}

#[then("cada ajuste queda aplicado según su resultado en actions")]
fn todos_aplicados(m: &mut Mundo) {
    assert!(
        m.resultado().iter().all(|o| o.applied),
        "{:?}",
        m.resultado()
    );
}

#[then("el sidetone queda aplicado")]
fn sidetone_aplicado(m: &mut Mundo) {
    assert!(resultado_de(m, "CAP_SIDETONE"));
}

#[then("las luces no se dan por aplicadas")]
fn luces_no_aplicadas(m: &mut Mundo) {
    assert!(!resultado_de(m, "CAP_LIGHTS"));
}

// US-03 · Saber si los auriculares están conectados

fn consultar(m: &mut Mundo) {
    m.conexion = Some(m.motor().connection().expect("headsetcontrol responde"));
}

fn consultar_con(m: &mut Mundo, muestra_real: &str, success: bool) {
    m.falso.responder_json(&muestra(muestra_real), success);
    consultar(m);
}

#[given("el receptor está enchufado y los G522 encendidos")]
fn encendidos(m: &mut Mundo) {
    m.falso
        .responder_json(&muestra("g522-success-battery_available"), true);
}

#[given("el receptor está enchufado y los G522 apagados")]
fn apagados(_m: &mut Mundo) {}

#[given("el receptor no está enchufado")]
fn sin_receptor(_m: &mut Mundo) {}

#[given("los G522 acaban de encenderse")]
fn recien_encendidos(_m: &mut Mundo) {}

#[when("la aplicación consulta a headsetcontrol")]
fn consulta(m: &mut Mundo) {
    consultar(m);
}

#[when(
    "la aplicación consulta a headsetcontrol y la batería sale BATTERY_UNAVAILABLE con el error de desconexión"
)]
fn consulta_apagados(m: &mut Mundo) {
    consultar_con(m, "g522-partial-battery_unavailable", true);
}

#[when("la aplicación consulta a headsetcontrol y no encuentra los G522")]
fn consulta_sin_receptor(m: &mut Mundo) {
    // headsetcontrol termina con error, pero su salida sigue siendo JSON válido.
    consultar_con(m, "sin-receptor", false);
}

#[when(
    "la aplicación consulta a headsetcontrol y recibe la batería pero un error en el sidetone, con el estado partial"
)]
fn consulta_recien_encendidos(m: &mut Mundo) {
    consultar_con(m, "g522-partial-battery_charging", true);
}

#[then("el estado es conectado")]
fn estado_conectado(m: &mut Mundo) {
    assert!(
        matches!(m.conexion, Some(Connection::Connected(_))),
        "{:?}",
        m.conexion
    );
}

#[then("el estado es apagado")]
fn estado_apagado(m: &mut Mundo) {
    assert_eq!(m.conexion, Some(Connection::Off));
}

#[then("el estado es sin receptor")]
fn estado_sin_receptor(m: &mut Mundo) {
    assert_eq!(m.conexion, Some(Connection::NoReceiver));
}
