//! Pasos de FT-04 · Perfiles.

use cucumber::{given, then, when};
use g522_core::ajustes::ErrorDePerfil;
use g522_core::settings::{Setting, preset_por_nombre};

use crate::Mundo;
use crate::ajustes::elegir;

/// Crea el perfil si todavía no existe.
fn asegurar_perfil(m: &mut Mundo, nombre: &str) {
    let existe = m
        .coordinador()
        .ajustes()
        .nombres_de_perfiles()
        .iter()
        .any(|n| n == nombre);
    if !existe {
        m.coordinador()
            .crear_perfil(nombre)
            .expect("el nombre es válido");
    }
}

fn nombres(m: &mut Mundo) -> Vec<String> {
    m.coordinador().ajustes().nombres_de_perfiles()
}

// US-13 · Guardar los ajustes como perfil

#[given("tengo el preset Gaming - FPS, el sidetone en 3 y las luces apagadas")]
fn tengo_unos_ajustes(m: &mut Mundo) {
    let preset = preset_por_nombre("Gaming - FPS").expect("el preset existe en los G522");
    elegir(m, Setting::EqualizerPreset(preset));
    elegir(m, Setting::Sidetone(3));
    elegir(m, Setting::Lights(false));
}

#[when(regex = r"^guardo los ajustes como perfil con el nombre (.+)$")]
fn guardo_como_perfil(m: &mut Mundo, nombre: String) {
    m.resultado_perfil = Some(m.coordinador().crear_perfil(&nombre));
    m.perfil = Some(nombre);
}

#[then(regex = r"^el perfil (.+) aparece en la lista$")]
fn aparece_en_la_lista(m: &mut Mundo, nombre: String) {
    let lista = nombres(m);
    assert!(lista.contains(&nombre), "{lista:?}");
}

#[then("es el perfil activo")]
fn es_el_activo(m: &mut Mundo) {
    let nombre = m.perfil.clone().expect("antes hay que nombrar un perfil");
    assert_eq!(
        m.coordinador().ajustes().perfil_activo(),
        Some(nombre.as_str())
    );
}

#[given(regex = r"^el perfil activo es (\S+)$")]
fn el_perfil_activo_es(m: &mut Mundo, nombre: String) {
    asegurar_perfil(m, &nombre);
    assert_eq!(
        m.coordinador().ajustes().perfil_activo(),
        Some(nombre.as_str())
    );
    m.perfil = Some(nombre);
}

#[when(regex = r"^subo el sidetone al nivel (\d)$")]
fn subo_el_sidetone(m: &mut Mundo, nivel: u8) {
    elegir(m, Setting::Sidetone(nivel));
}

#[then(regex = r"^el perfil (.+) guarda el sidetone en el nivel (\d)$")]
fn el_perfil_guarda_el_sidetone(m: &mut Mundo, nombre: String, nivel: u8) {
    let valores = m
        .coordinador()
        .ajustes()
        .ajustes_de_perfil(&nombre)
        .expect("el perfil existe");
    assert!(valores.contains(&Setting::Sidetone(nivel)), "{valores:?}");
}

#[given(regex = r"^existe el perfil (.+)$")]
fn existe_el_perfil(m: &mut Mundo, nombre: String) {
    asegurar_perfil(m, &nombre);
}

#[when(regex = r"^intento crear otro perfil llamado (.+)$")]
fn intento_crear_otro(m: &mut Mundo, nombre: String) {
    m.resultado_perfil = Some(m.coordinador().crear_perfil(&nombre));
}

#[then("se me pide otro nombre")]
fn se_me_pide_otro_nombre(m: &mut Mundo) {
    assert_eq!(m.resultado_perfil, Some(Err(ErrorDePerfil::Repetido)));
}
