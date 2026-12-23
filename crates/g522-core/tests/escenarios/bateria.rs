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

// US-06 · Ver si cargan o están apagados

fn informar_carga(m: &mut Mundo, nivel: u8) {
    m.falso
        .responder_json(&bateria("BATTERY_CHARGING", nivel), true);
}

#[given(
    regex = r"^los G522 están conectados y headsetcontrol informa BATTERY_CHARGING al (\d+) %$"
)]
fn conectados_cargando(m: &mut Mundo, nivel: u8) {
    informar_carga(m, nivel);
}

#[given("los G522 están cargando y el icono muestra la señal de carga")]
fn ya_cargando(m: &mut Mundo) {
    informar_carga(m, 50);
    m.consultar_bateria();
    assert!(m.vista().charging);
}

#[when("apago los G522 y la consulta responde que están apagados")]
fn apago(m: &mut Mundo) {
    m.avanzar(2);
    m.falso.responder_json(
        &crate::falso::muestra("g522-partial-battery_unavailable"),
        true,
    );
    m.consultar_bateria();
}

#[when("una consulta informa BATTERY_AVAILABLE entre dos que informan BATTERY_CHARGING")]
fn lectura_sin_carga_entre_dos_de_carga(m: &mut Mundo) {
    m.cambios.clear();
    m.avanzar(2);
    informar(m, 50);
    m.consultar_bateria();
    m.avanzar(2);
    informar_carga(m, 50);
    m.consultar_bateria();
}

#[then(regex = r"^el icono muestra (\d+) y la señal de carga$")]
fn muestra_nivel_y_carga(m: &mut Mundo, nivel: u8) {
    let vista = m.vista();
    assert_eq!(vista.level, Some(nivel), "{vista:?}");
    assert!(vista.charging, "{vista:?}");
}

#[then("el icono muestra desconectado")]
fn muestra_desconectado(m: &mut Mundo) {
    assert_eq!(m.vista().level, None, "{:?}", m.vista());
}

#[then("no muestra ningún porcentaje")]
fn sin_porcentaje(m: &mut Mundo) {
    assert!(m.vista().level.is_none());
}

#[then("el icono sigue mostrando la señal de carga")]
fn sigue_cargando(m: &mut Mundo) {
    assert!(m.vista().charging);
    assert!(
        m.cambios.iter().all(|v| v.charging),
        "el icono llegó a mostrar sin cargar: {:?}",
        m.cambios
    );
}
