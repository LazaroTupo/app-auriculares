//! Pasos de FT-07 · Idioma de la interfaz.

use cucumber::{given, then, when};
use g522_core::ecualizador::texto_de_ganancia;
use g522_core::monitor::aviso_de_bateria;
use g522_core::textos::{Idioma, Texto};

use crate::{CarpetaTemporal, Mundo};

/// El idioma en que la ventana y la bandeja pintan sus textos: el de los ajustes que les manda
/// el coordinador tras cada cambio.
fn idioma(m: &mut Mundo) -> Idioma {
    m.coordinador().ajustes().idioma()
}

/// Una carpeta donde guardar, para que el idioma se recuerde al volver a abrir.
fn con_carpeta(m: &mut Mundo) {
    if m.carpeta.is_none() {
        m.carpeta = Some(CarpetaTemporal::nueva());
        m.monitor = None;
    }
}

fn elegir_idioma(m: &mut Mundo, idioma: Idioma) {
    m.coordinador().cambiar_idioma(idioma);
}

/// Algunos textos que pintan la ventana y la bandeja, en el idioma de ahora.
fn textos_de_la_interfaz(idioma: Idioma) -> [String; 4] {
    [
        Texto::Ecualizador.en(idioma).into(),
        Texto::AbrirVentana.en(idioma).into(),
        Texto::VolverAAplicar.en(idioma).into(),
        Texto::Bateria.con(idioma, &["47"]),
    ]
}

// US-23 · Elegir el idioma de la interfaz

#[given("la interfaz está en español")]
fn esta_en_espanol(m: &mut Mundo) {
    assert_eq!(idioma(m), Idioma::Espanol);
}

#[when("elijo English en la opción de idioma de la ventana")]
fn elijo_english(m: &mut Mundo) {
    let ingles = Idioma::TODOS
        .into_iter()
        .find(|i| i.nombre() == "English")
        .expect("la opción ofrece English");
    elegir_idioma(m, ingles);
}

#[then("la ventana, el menú de la bandeja y su texto de ayuda se muestran en inglés al momento")]
fn todo_en_ingles(m: &mut Mundo) {
    // El coordinador cambia el idioma en cuanto atiende la orden, sin consultar a los
    // auriculares, y manda los ajustes nuevos a la ventana y a la bandeja.
    assert!(
        m.falso.llamadas().is_empty(),
        "no hace falta headsetcontrol"
    );
    assert_eq!(
        textos_de_la_interfaz(idioma(m)),
        [
            "Equalizer",
            "Open G522 Control",
            "Reapply the profile",
            "Battery: 47 %"
        ]
    );
}

#[given("elegí English como idioma")]
fn elegi_english(m: &mut Mundo) {
    con_carpeta(m);
    elegir_idioma(m, Idioma::Ingles);
}

#[when(regex = r"^la batería baja del (\d+) %$")]
fn la_bateria_baja(m: &mut Mundo, umbral: u8) {
    let nivel = umbral - 1;
    m.falso.responder_json(
        &format!(
            r#"{{"name":"HeadsetControl","version":"4.4.0","api_version":"1.10","device_count":1,"devices":[{{"status":"success","battery":{{"status":"BATTERY_AVAILABLE","level":{nivel}}}}}]}}"#
        ),
        true,
    );
    m.consultar_bateria();
}

#[then("el aviso aparece en inglés")]
fn aviso_en_ingles(m: &mut Mundo) {
    let aviso = *m.avisos.last().expect("hubo aviso de batería");
    let texto = aviso_de_bateria(&aviso, idioma(m));
    assert_eq!(
        texto.titulo,
        format!("Headset battery below {} %", aviso.umbral)
    );
    assert_eq!(
        texto.detalle,
        format!("The G522 are at {} %. Put them on charge.", aviso.nivel)
    );
}

#[then("la interfaz sigue en inglés")]
fn sigue_en_ingles(m: &mut Mundo) {
    assert_eq!(idioma(m), Idioma::Ingles);
    assert_eq!(textos_de_la_interfaz(idioma(m))[0], "Equalizer");
}

#[given("todavía no elegí ningún idioma")]
fn sin_idioma(m: &mut Mundo) {
    con_carpeta(m);
}

#[when("abro la aplicación")]
fn abro_la_aplicacion(m: &mut Mundo) {
    m.reabrir();
}

#[then("la interfaz está en español")]
fn queda_en_espanol(m: &mut Mundo) {
    assert_eq!(idioma(m), Idioma::Espanol);
    assert_eq!(
        textos_de_la_interfaz(idioma(m)),
        [
            "Ecualizador",
            "Abrir G522 Control",
            "Volver a aplicar el perfil",
            "Batería: 47 %"
        ]
    );
}

#[when(regex = r"^una banda del ecualizador está en ([+-]?\d+),(\d) dB$")]
fn banda_en(m: &mut Mundo, enteros: String, decimal: String) {
    m.ganancia = Some(
        format!("{enteros}.{decimal}")
            .parse()
            .expect("es un número"),
    );
}

#[then(regex = r#"^su valor se muestra como "(.+)"$"#)]
fn valor_como(m: &mut Mundo, esperado: String) {
    let db = m.ganancia.expect("antes hay que poner la banda");
    assert_eq!(texto_de_ganancia(db, idioma(m)), esperado);
}
