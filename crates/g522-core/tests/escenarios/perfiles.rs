//! Pasos de FT-04 · Perfiles.

use std::path::PathBuf;

use cucumber::{given, then, when};
use g522_core::ajustes::ErrorDePerfil;
use g522_core::almacen::ErrorDeImportacion;
use g522_core::monitor::informe_de_importacion;
use g522_core::settings::{Setting, preset_por_nombre};
use g522_core::textos::Idioma;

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

/// Los ajustes de los perfiles guardados de antes por [`con_juegos_y_peliculas`].
fn ajustes_guardados_de(perfil: &str) -> &'static [Setting] {
    match perfil {
        "Juegos" => &[Setting::EqualizerPreset(3), Setting::Sidetone(3)],
        "Películas" => &[
            Setting::EqualizerPreset(4),
            Setting::Sidetone(1),
            Setting::Lights(true),
        ],
        otro => panic!("no hay ajustes guardados para el perfil {otro}"),
    }
}

/// Dos perfiles guardados de antes, Juegos (el activo) y Películas, que el coordinador carga.
pub(crate) fn con_juegos_y_peliculas(m: &mut Mundo) {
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
    m.perfiles_de_antes = true;
}

/// La respuesta de los G522 cuando aceptan todos los ajustes.
pub(crate) fn todo_con_exito() -> String {
    respuesta_con_exito(&[
        "CAP_EQUALIZER_PRESET",
        "CAP_EQUALIZER",
        "CAP_PARAMETRIC_EQUALIZER",
        "CAP_SIDETONE",
        "CAP_LIGHTS",
        "CAP_INACTIVE_TIME",
        "CAP_VOICE_PROMPTS",
        "CAP_MICROPHONE_MUTE_LED_BRIGHTNESS",
    ])
}

/// Activa un perfil. Si ningún paso preparó otra respuesta, los G522 conectados lo aceptan todo.
fn activar(m: &mut Mundo, nombre: &str) {
    if m.falso.sin_respuestas() {
        m.falso.responder_json(&todo_con_exito(), true);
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

/// Comprueba que, desde `llamadas_antes`, headsetcontrol recibió estos ajustes en una sola
/// llamada para aplicar (las consultas de la batería, con `-b`, no cuentan).
pub(crate) fn recibio_en_una_llamada(m: &Mundo, ajustes: &[Setting]) {
    let llamadas = m.falso.llamadas();
    let aplicar: Vec<_> = llamadas[m.llamadas_antes..]
        .iter()
        .filter(|l| !l.iter().any(|a| a == "-b"))
        .collect();
    assert_eq!(
        aplicar.len(),
        1,
        "una sola llamada para aplicar: {llamadas:?}"
    );
    for ajuste in ajustes {
        let esperadas = opciones_esperadas(*ajuste);
        assert!(
            aplicar[0].windows(2).any(|w| w == esperadas),
            "esperaba {esperadas:?} en {:?}",
            aplicar[0]
        );
    }
}

#[then(regex = r"^headsetcontrol recibe todos los ajustes de (\S+)$")]
fn recibe_los_ajustes_de(m: &mut Mundo, perfil: String) {
    let ajustes = m
        .coordinador()
        .ajustes()
        .ajustes_de_perfil(&perfil)
        .expect("el perfil existe");
    if m.perfiles_de_antes {
        // Lo que se escribió en el archivo, sin pasar por el código que lo carga.
        assert_eq!(ajustes, ajustes_guardados_de(&perfil), "{perfil}");
    }
    recibio_en_una_llamada(m, &ajustes);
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

// US-16 · Exportar e importar perfiles

/// La ruta de un archivo de la carpeta donde el usuario exporta e importa.
fn ruta_de(m: &mut Mundo, nombre: &str) -> PathBuf {
    m.archivos
        .get_or_insert_with(CarpetaTemporal::nueva)
        .ruta(nombre)
}

/// Deja preparado un archivo para importarlo.
fn preparar_archivo(m: &mut Mundo, nombre: &str, perfiles: serde_json::Value) {
    let ruta = ruta_de(m, nombre);
    let activo = perfiles
        .as_object()
        .and_then(|p| p.keys().next().cloned())
        .unwrap_or_default();
    let json = serde_json::json!({ "version": 1, "perfil_activo": activo, "perfiles": perfiles });
    std::fs::write(&ruta, json.to_string()).expect("se puede escribir el archivo");
    m.archivo = Some(ruta);
}

fn importar(m: &mut Mundo) {
    let ruta = m
        .archivo
        .clone()
        .expect("antes hay que preparar un archivo");
    m.ajustes_previos = Some(m.coordinador().ajustes().clone());
    m.resultado_importacion = Some(m.coordinador().importar(&ruta));
}

#[given(regex = r"^existen los perfiles (\S+) y (\S+)$")]
fn existen_los_perfiles(m: &mut Mundo, uno: String, otro: String) {
    asegurar_perfil(m, &uno);
    asegurar_perfil(m, &otro);
}

#[when(regex = r"^los exporto al archivo (\S+)$")]
fn los_exporto(m: &mut Mundo, nombre: String) {
    let ruta = ruta_de(m, &nombre);
    m.coordinador().exportar(&ruta).expect("se puede exportar");
    m.archivo = Some(ruta);
}

#[then("el archivo contiene los dos perfiles con todos sus ajustes")]
fn el_archivo_contiene_los_perfiles(m: &mut Mundo) {
    let ruta = m.archivo.clone().expect("antes hay que exportar");
    let texto = std::fs::read_to_string(&ruta).expect("el archivo existe");
    let json: serde_json::Value = serde_json::from_str(&texto).expect("el archivo es JSON");
    let importados = g522_core::almacen::importar(&ruta).expect("el archivo se puede importar");
    for nombre in nombres(m) {
        let esperados = m
            .coordinador()
            .ajustes()
            .ajustes_de_perfil(&nombre)
            .expect("el perfil existe");
        // Comprobación directa sobre el JSON, independiente de cómo se lee al importar.
        let sidetone = esperados.iter().find_map(|a| match a {
            Setting::Sidetone(n) => Some(u64::from(*n)),
            _ => None,
        });
        assert!(sidetone.is_some(), "{nombre}: {esperados:?}");
        assert_eq!(
            json["perfiles"][&nombre]["sidetone"].as_u64(),
            sidetone,
            "{nombre} en {json}"
        );
        let (_, leido) = importados
            .iter()
            .find(|(n, _)| *n == nombre)
            .unwrap_or_else(|| panic!("falta {nombre} en el archivo"));
        let leidos: Vec<Setting> = leido.valores.values().copied().collect();
        assert_eq!(leidos, esperados, "{nombre}");
    }
}

#[given(regex = r"^tengo un archivo exportado con el perfil (\S+)$")]
fn archivo_con_un_perfil(m: &mut Mundo, nombre: String) {
    preparar_archivo(
        m,
        "exportado.json",
        serde_json::json!({ nombre: { "sidetone": 5, "luces": true } }),
    );
}

#[when("lo importo")]
fn lo_importo(m: &mut Mundo) {
    importar(m);
}

#[then(regex = r"^(\S+) aparece en la lista de perfiles$")]
fn aparece_en_la_lista_de_perfiles(m: &mut Mundo, nombre: String) {
    let lista = nombres(m);
    assert!(lista.contains(&nombre), "{lista:?}");
}

#[when(regex = r"^importo un archivo que también trae un perfil (\S+)$")]
fn importo_uno_repetido(m: &mut Mundo, nombre: String) {
    preparar_archivo(
        m,
        "otro-equipo.json",
        serde_json::json!({ nombre: { "sidetone": 8, "luces": false } }),
    );
    importar(m);
}

#[then(regex = r"^se añade como (.+)$")]
fn se_anade_como(m: &mut Mundo, nombre: String) {
    let resultado = m
        .resultado_importacion
        .clone()
        .expect("antes hay que importar");
    assert_eq!(resultado, Ok(vec![nombre.clone()]));
    let ajustes = m.coordinador().ajustes().ajustes_de_perfil(&nombre);
    assert!(
        ajustes.is_some_and(|a| a.contains(&Setting::Sidetone(8))),
        "{nombre} trae los ajustes del archivo"
    );
}

#[then(regex = r"^el (\S+) original no cambia$")]
fn el_original_no_cambia(m: &mut Mundo, nombre: String) {
    let antes = m
        .ajustes_previos
        .as_ref()
        .and_then(|a| a.ajustes_de_perfil(&nombre));
    assert!(antes.is_some(), "{nombre} existía antes de importar");
    assert_eq!(m.coordinador().ajustes().ajustes_de_perfil(&nombre), antes);
}

#[given(regex = r"^un archivo trae un perfil con el sidetone en (\d+)$")]
fn archivo_fuera_de_rango(m: &mut Mundo, nivel: u64) {
    asegurar_perfil(m, "Juegos");
    // Con un perfil válido al lado, para notar si se importara solo una parte.
    preparar_archivo(
        m,
        "raro.json",
        serde_json::json!({ "Música": { "sidetone": 4 }, "Llamadas": { "sidetone": nivel } }),
    );
}

#[then("veo un aviso de que el archivo no es válido")]
fn aviso_de_archivo_no_valido(m: &mut Mundo) {
    let resultado = m
        .resultado_importacion
        .clone()
        .expect("antes hay que importar");
    assert_eq!(resultado, Err(ErrorDeImportacion::NoEsValido));
    let aviso = informe_de_importacion(&resultado, Idioma::Espanol);
    assert!(aviso.detalle.contains("no es válido"), "{aviso:?}");
}

#[then("no se añade ni se cambia ningún perfil")]
fn no_cambia_ningun_perfil(m: &mut Mundo) {
    let antes = m.ajustes_previos.clone().expect("antes hay que importar");
    assert_eq!(m.coordinador().ajustes(), &antes);
}
