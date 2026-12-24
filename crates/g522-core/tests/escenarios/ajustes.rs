//! Pasos de FT-03 · Ajustes de los auriculares.

use cucumber::{given, then, when};
use g522_core::ajustes::Estado;
use g522_core::settings::{Clave, Setting, preset_por_nombre};

use crate::Mundo;
use crate::falso::muestra;

// US-08 · Elegir un preset del ecualizador

#[given("los G522 están conectados y la ventana de ajustes está abierta")]
fn conectados_con_la_ventana_abierta(m: &mut Mundo) {
    // Lo que responden los G522 reales al recibir un preset.
    m.falso
        .responder_json(&muestra("g522-preset-aplicar"), true);
}

#[when(regex = r"^elijo el preset (.+)$")]
fn elijo_el_preset(m: &mut Mundo, nombre: String) {
    let preset = preset_por_nombre(&nombre).expect("el preset existe en los G522");
    m.aplicar(Setting::EqualizerPreset(preset));
}

#[then("headsetcontrol recibe el preset correspondiente")]
fn recibe_el_preset(m: &mut Mundo) {
    let elegido = m.elegido.expect("antes hay que elegir algo");
    let llamadas = m.falso.llamadas();
    let ultima = llamadas.last().expect("headsetcontrol no recibió nada");
    assert!(
        ultima.windows(2).any(|w| w == elegido.args()),
        "esperaba {:?} en {ultima:?}",
        elegido.args()
    );
}

#[then(regex = r"^el ecualizador se muestra con (.+) aplicado$")]
fn ecualizador_aplicado(m: &mut Mundo, nombre: String) {
    let preset = preset_por_nombre(&nombre).expect("el preset existe en los G522");
    let ajustes = m.coordinador().ajustes();
    assert_eq!(
        ajustes.valor(Clave::Ecualizador),
        Some(Setting::EqualizerPreset(preset))
    );
    assert_eq!(ajustes.estado(Clave::Ecualizador), Estado::Aplicado);
}
