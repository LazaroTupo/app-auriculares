//! Pasos de FT-02 · Batería en la bandeja (la parte de la biblioteca: qué muestra el icono).

use cucumber::{given, then, when};

use crate::Mundo;

/// Respuesta de headsetcontrol con los G522 conectados y una batería concreta.
fn bateria(estado: &str, nivel: u8) -> String {
    format!(
        r#"{{"name":"HeadsetControl","version":"4.4.0","api_version":"1.10","device_count":1,"devices":[{{"status":"success","battery":{{"status":"{estado}","level":{nivel}}}}}]}}"#
    )
}

fn informar(m: &mut Mundo, nivel: u8) {
    m.falso
        .responder_json(&bateria("BATTERY_AVAILABLE", nivel), true);
}

// US-05 · Ver el porcentaje de batería

#[given(regex = r"^los G522 están conectados con la batería al (\d+) %$")]
fn conectados_al(m: &mut Mundo, nivel: u8) {
    informar(m, nivel);
}

#[given(regex = r"^el icono muestra (\d+)$")]
fn el_icono_ya_muestra(m: &mut Mundo, nivel: u8) {
    informar(m, nivel);
    m.consultar_bateria();
    assert_eq!(m.vista().level, Some(nivel));
}

#[when("la aplicación hace la consulta")]
fn hace_la_consulta(m: &mut Mundo) {
    m.consultar_bateria();
}

#[when(regex = r"^(\d+) s después headsetcontrol informa (\d+)$")]
fn despues_informa(m: &mut Mundo, segundos: u64, nivel: u8) {
    m.avanzar(segundos);
    informar(m, nivel);
    m.consultar_bateria();
}

#[then(regex = r"^el icono muestra (\d+)$")]
fn el_icono_muestra(m: &mut Mundo, nivel: u8) {
    assert_eq!(m.vista().level, Some(nivel), "{:?}", m.vista());
}
