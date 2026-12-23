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

#[when("la siguiente consulta informa BATTERY_AVAILABLE")]
fn siguiente_sin_carga(m: &mut Mundo) {
    // La siguiente consulta con los auriculares conectados llega a los 1,5 s.
    m.avanzar(1);
    informar(m, 50);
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

// US-07 · Avisos de batería baja

/// Una lectura con este nivel, un poco después de la anterior.
fn leer(m: &mut Mundo, nivel: u8) {
    m.avanzar(2);
    informar(m, nivel);
    m.consultar_bateria();
}

#[given(regex = r"^la batería estaba al (\d+) %$")]
fn la_bateria_estaba(m: &mut Mundo, nivel: u8) {
    leer(m, nivel);
    m.avisos.clear();
}

#[given("ya se avisó de que la batería bajó del 20 %")]
fn ya_se_aviso_del_20(m: &mut Mundo) {
    leer(m, 21);
    leer(m, 19);
    assert!(m.avisos.iter().any(|a| a.umbral == 20), "{:?}", m.avisos);
    m.avisos.clear();
}

#[when(regex = r"^la consulta informa (\d+) %$")]
fn la_consulta_informa(m: &mut Mundo, nivel: u8) {
    leer(m, nivel);
}

#[when(regex = r"^la batería sube al (\d+) % y después vuelve a bajar al (\d+) %$")]
fn sube_y_baja(m: &mut Mundo, sube: u8, baja: u8) {
    leer(m, sube);
    leer(m, baja);
}

fn aviso_del(m: &Mundo, umbral: u8) {
    assert!(
        m.avisos.iter().any(|a| a.umbral == umbral),
        "no hubo aviso del {umbral} %: {:?}",
        m.avisos
    );
}

#[then(regex = r"^aparece una notificación de batería por debajo del (\d+) %$")]
fn aparece_notificacion(m: &mut Mundo, umbral: u8) {
    aviso_del(m, umbral);
}

#[then(regex = r"^aparece de nuevo el aviso del (\d+) %$")]
fn aparece_de_nuevo(m: &mut Mundo, umbral: u8) {
    aviso_del(m, umbral);
}

#[then("no aparece otra notificación")]
fn no_aparece_otra(m: &mut Mundo) {
    assert!(m.avisos.is_empty(), "{:?}", m.avisos);
}

#[then("el icono deja de mostrar la señal de carga")]
fn deja_de_cargar(m: &mut Mundo) {
    let vista = m.vista();
    assert!(!vista.charging, "{vista:?}");
    assert_eq!(vista.level, Some(50), "el nivel se sigue viendo: {vista:?}");
}
