//! Pasos de FT-04 · Perfiles.

use cucumber::{given, then, when};
use g522_core::ajustes::ErrorDePerfil;
use g522_core::settings::{Setting, preset_por_nombre};

use crate::ajustes::{elegir, opciones_esperadas, respuesta_con_exito};
use crate::{CarpetaTemporal, Mundo};

/// Crea el perfil si todavía no existe, con un sidetone propio para que sus ajustes se
/// distingan de los de los demás perfiles.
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
        let nivel = u8::try_from(nombres(m).len()).unwrap_or(9).min(9);
        elegir(m, Setting::Sidetone(nivel));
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
    m.perfil = Some(nombre);
}

#[when(regex = r"^intento crear otro perfil llamado (.+)$")]
fn intento_crear_otro(m: &mut Mundo, nombre: String) {
    m.resultado_perfil = Some(m.coordinador().crear_perfil(&nombre));
}

#[then("se me pide otro nombre")]
fn se_me_pide_otro_nombre(m: &mut Mundo) {
    assert_eq!(m.resultado_perfil, Some(Err(ErrorDePerfil::Repetido)));
}

// US-14 · Cambiar de perfil

/// Los ajustes del perfil Películas guardado de antes.
const AJUSTES_DE_PELICULAS: [Setting; 3] = [
    Setting::EqualizerPreset(4),
    Setting::Sidetone(1),
    Setting::Lights(true),
];

/// Dos perfiles guardados de antes, Juegos (el activo) y Películas, que el coordinador carga.
fn con_juegos_y_peliculas(m: &mut Mundo) {
    let carpeta = CarpetaTemporal::nueva();
    carpeta.escribir_perfiles(&serde_json::json!({
        "version": 1,
        "perfil_activo": "Juegos",
        "perfiles": {
            "Juegos": { "ecualizador": { "tipo": "preset", "numero": 3 }, "sidetone": 3 },
            "Películas": {
                "ecualizador": { "tipo": "preset", "numero": 4 },
                "sidetone": 1,
                "luces": true
            }
        }
    }));
    m.carpeta = Some(carpeta);
    m.monitor = None;
}

/// Activa un perfil. Si ningún paso preparó otra respuesta, los G522 conectados lo aceptan todo.
fn activar(m: &mut Mundo, nombre: &str) {
    if m.falso.sin_respuestas() {
        m.falso.responder_json(
            &respuesta_con_exito(&[
                "CAP_EQUALIZER_PRESET",
                "CAP_EQUALIZER",
                "CAP_PARAMETRIC_EQUALIZER",
                "CAP_SIDETONE",
                "CAP_LIGHTS",
                "CAP_INACTIVE_TIME",
                "CAP_VOICE_PROMPTS",
                "CAP_MICROPHONE_MUTE_LED_BRIGHTNESS",
            ]),
            true,
        );
    }
    m.llamadas_antes = m.falso.llamadas().len();
    m.coordinador()
        .activar_perfil(nombre)
        .expect("el perfil existe");
    m.perfil = Some(nombre.to_string());
}

#[given("los G522 están conectados, el perfil activo es Juegos y existe el perfil Películas")]
fn conectados_con_juegos_y_peliculas(m: &mut Mundo) {
    con_juegos_y_peliculas(m);
}

#[when(regex = r"^pulso el icono de la bandeja y elijo (\S+)$")]
fn elijo_en_la_bandeja(m: &mut Mundo, nombre: String) {
    activar(m, &nombre);
}

#[then("headsetcontrol recibe todos los ajustes de Películas")]
fn recibe_los_ajustes_de_peliculas(m: &mut Mundo) {
    let llamadas = m.falso.llamadas();
    assert_eq!(llamadas.len(), m.llamadas_antes + 1, "una sola llamada");
    let ultima = llamadas.last().expect("headsetcontrol recibió la llamada");
    for ajuste in AJUSTES_DE_PELICULAS {
        let esperadas = opciones_esperadas(ajuste);
        assert!(
            ultima.windows(2).any(|w| w == esperadas),
            "esperaba {esperadas:?} en {ultima:?}"
        );
    }
}

#[then(regex = r"^(\S+) queda marcado como perfil activo en el menú y en la ventana$")]
fn queda_marcado(m: &mut Mundo, nombre: String) {
    // La bandeja y la ventana pintan el perfil activo que manda el coordinador.
    assert_eq!(
        m.coordinador().ajustes().perfil_activo(),
        Some(nombre.as_str())
    );
}

#[when(regex = r"^elijo el perfil (\S+)$")]
fn elijo_el_perfil(m: &mut Mundo, nombre: String) {
    let existe = m.carpeta.is_some()
        && m.coordinador()
            .ajustes()
            .nombres_de_perfiles()
            .contains(&nombre);
    if !existe {
        con_juegos_y_peliculas(m);
    }
    activar(m, &nombre);
}

#[then(regex = r"^(\S+) queda activo$")]
fn queda_activo(m: &mut Mundo, nombre: String) {
    assert_eq!(
        m.coordinador().ajustes().perfil_activo(),
        Some(nombre.as_str())
    );
}

#[then("sus ajustes se muestran pendientes")]
fn sus_ajustes_pendientes(m: &mut Mundo) {
    let valores: Vec<_> = m.coordinador().ajustes().valores().collect();
    assert!(!valores.is_empty());
    for (ajuste, estado) in valores {
        assert_eq!(estado, g522_core::ajustes::Estado::Pendiente, "{ajuste:?}");
    }
}

// US-15 · Renombrar y borrar perfiles

#[when(regex = r"^lo renombro a (\S+)$")]
fn lo_renombro(m: &mut Mundo, nuevo: String) {
    let de = m.perfil.clone().expect("antes hay que nombrar un perfil");
    m.ajustes_antes = m.coordinador().ajustes().ajustes_de_perfil(&de);
    m.resultado_perfil = Some(m.coordinador().renombrar_perfil(&de, &nuevo));
}

#[then(regex = r"^el perfil aparece como (\S+) con los mismos ajustes$")]
fn aparece_como(m: &mut Mundo, nombre: String) {
    let de = m.perfil.clone().expect("antes hay que nombrar un perfil");
    let lista = nombres(m);
    assert!(lista.contains(&nombre) && !lista.contains(&de), "{lista:?}");
    let ajustes = m.coordinador().ajustes().ajustes_de_perfil(&nombre);
    assert!(ajustes.as_ref().is_some_and(|a| !a.is_empty()));
    assert_eq!(ajustes, m.ajustes_antes);
}

#[given(regex = r"^el perfil activo es (\S+) y existe (\S+)$")]
fn activo_y_otro(m: &mut Mundo, activo: String, otro: String) {
    asegurar_perfil(m, &otro);
    asegurar_perfil(m, &activo);
    assert_eq!(
        m.coordinador().ajustes().perfil_activo(),
        Some(activo.as_str())
    );
    m.perfil = Some(activo);
}

fn borrar(m: &mut Mundo, nombre: String) {
    let resultado = m.coordinador().borrar_perfil(&nombre).map(|()| nombre);
    m.resultado_perfil = Some(resultado);
}

#[when(regex = r"^borro (\S+)$")]
fn borro(m: &mut Mundo, nombre: String) {
    borrar(m, nombre);
}

#[when(regex = r"^intento borrar (\S+)$")]
fn intento_borrar(m: &mut Mundo, nombre: String) {
    borrar(m, nombre);
}

#[then(regex = r"^(\S+) deja de aparecer en la lista$")]
fn deja_de_aparecer(m: &mut Mundo, nombre: String) {
    let lista = nombres(m);
    assert!(!lista.contains(&nombre), "{lista:?}");
}

#[then("se me indica que antes debo activar otro perfil")]
fn debo_activar_otro(m: &mut Mundo) {
    assert_eq!(m.resultado_perfil, Some(Err(ErrorDePerfil::EsElActivo)));
}

#[then(regex = r"^(\S+) sigue en la lista$")]
fn sigue_en_la_lista(m: &mut Mundo, nombre: String) {
    let lista = nombres(m);
    assert!(lista.contains(&nombre), "{lista:?}");
}
