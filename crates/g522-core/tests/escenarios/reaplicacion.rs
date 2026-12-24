//! Pasos de FT-05 · Reaplicación al reconectar.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use cucumber::{given, then, when};
use g522_core::ajustes::Estado;
use g522_core::engine::RunError;
use g522_core::monitor::{ESPERA_DESCONECTADOS, aviso_de_no_aplicados};
use g522_core::settings::{Clave, Setting};
use g522_core::textos::Idioma;

use crate::ajustes::opciones_esperadas;
use crate::falso::muestra;
use crate::perfiles::{con_juegos_y_peliculas, recibio_en_una_llamada, todo_con_exito};
use crate::{CarpetaTemporal, Mundo};

/// Lo que el paquete instala para arrancar con la sesión.
#[derive(Debug, Default)]
pub struct Arranque {
    /// Origen y destino de cada archivo del paquete, tal como los declara cargo-deb.
    assets: Vec<(String, String)>,
    /// Las claves de la entrada de arranque que Cinnamon lee al iniciar sesión.
    entrada: BTreeMap<String, String>,
}

/// La carpeta de `g522-control`, desde la que cargo-deb resuelve los archivos del paquete.
fn carpeta_del_binario() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../g522-control")
}

/// Las claves del grupo `[Desktop Entry]` de un archivo `.desktop`.
fn leer_desktop(texto: &str) -> BTreeMap<String, String> {
    let mut grupo = "";
    let mut claves = BTreeMap::new();
    for linea in texto.lines().map(str::trim) {
        if linea.starts_with('[') {
            grupo = linea;
        } else if grupo == "[Desktop Entry]"
            && let Some((clave, valor)) = linea.split_once('=')
        {
            claves.insert(clave.trim().to_string(), valor.trim().to_string());
        }
    }
    claves
}

fn arranque(m: &Mundo) -> &Arranque {
    m.arranque
        .as_ref()
        .expect("antes hay que instalar la aplicación")
}

fn orden_de_arranque(m: &Mundo) -> Vec<String> {
    let exec = arranque(m)
        .entrada
        .get("Exec")
        .expect("la entrada de arranque tiene Exec");
    exec.split_whitespace().map(str::to_string).collect()
}

/// Una consulta del coordinador, con headsetcontrol respondiendo que los G522 están encendidos
/// o apagados. Encendidos, aceptan todos los ajustes que se les envíen.
fn consultar(m: &mut Mundo, encendidos: bool) {
    if encendidos {
        m.falso
            .responder_json(&muestra("g522-success-battery_available"), true);
        // Sin perfil no se envía nada (RULE-16): si se enviara, el headsetcontrol falso no
        // tendría respuesta y el escenario fallaría.
        if m.coordinador().ajustes().perfil_activo().is_some() {
            m.falso.responder_json(&todo_con_exito(), true);
        }
    } else {
        m.falso
            .responder_json(&muestra("g522-partial-battery_unavailable"), true);
    }
    m.avanzar(1);
    m.consultar_bateria();
}

// US-17 · Arrancar con la sesión

#[given("la aplicación está instalada")]
fn instalada(m: &mut Mundo) {
    let texto = std::fs::read_to_string(carpeta_del_binario().join("Cargo.toml"))
        .expect("se puede leer el manifiesto de g522-control");
    let manifiesto: toml::Table = texto.parse().expect("el manifiesto es TOML");
    let assets = manifiesto["package"]["metadata"]["deb"]["assets"]
        .as_array()
        .expect("el paquete declara sus archivos")
        .iter()
        .map(|asset| {
            let campos = asset
                .as_array()
                .expect("cada archivo es [origen, destino, modo]");
            let texto = |i: usize| campos[i].as_str().unwrap_or_default().to_string();
            (texto(0), texto(1))
        })
        .collect();
    m.arranque = Some(Arranque {
        assets,
        entrada: BTreeMap::new(),
    });
}

#[when("inicio sesión en Cinnamon")]
fn inicio_sesion(m: &mut Mundo) {
    // Al iniciar sesión, Cinnamon lanza las entradas de /etc/xdg/autostart/.
    let arranque = m
        .arranque
        .as_mut()
        .expect("antes hay que instalar la aplicación");
    let (origen, _) = arranque
        .assets
        .iter()
        .find(|(_, destino)| {
            destino.starts_with("etc/xdg/autostart/") && destino.ends_with(".desktop")
        })
        .expect("el paquete instala una entrada en /etc/xdg/autostart/");
    let texto = std::fs::read_to_string(carpeta_del_binario().join(origen))
        .expect("existe la entrada de arranque");
    arranque.entrada = leer_desktop(&texto);
}

#[then("la aplicación arranca sola")]
fn arranca_sola(m: &mut Mundo) {
    let entrada = &arranque(m).entrada;
    let valor = |clave: &str| entrada.get(clave).map(String::as_str);
    assert_eq!(valor("Type"), Some("Application"), "{entrada:?}");
    assert_ne!(valor("Hidden"), Some("true"), "{entrada:?}");
    assert_ne!(
        valor("X-GNOME-Autostart-enabled"),
        Some("false"),
        "{entrada:?}"
    );
    if let Some(solo) = valor("OnlyShowIn") {
        assert!(solo.split(';').any(|e| e == "X-Cinnamon"), "{entrada:?}");
    }
    if let Some(no) = valor("NotShowIn") {
        assert!(!no.split(';').any(|e| e == "X-Cinnamon"), "{entrada:?}");
    }
    // Lanza el programa que instala el paquete.
    let orden = orden_de_arranque(m);
    let programa = format!("/{}", orden[0]);
    assert!(
        arranque(m)
            .assets
            .iter()
            .any(|(origen, destino)| origen.ends_with(&programa) && destino == "usr/bin/"),
        "el paquete instala {programa} en /usr/bin"
    );
}

#[then("su icono aparece en la bandeja")]
fn icono_en_la_bandeja(m: &mut Mundo) {
    // `--bandeja` arranca solo el icono, sin abrir la ventana. Que Cinnamon lo muestre en el
    // panel se comprueba a mano, como en US-04.
    let orden = orden_de_arranque(m);
    assert!(orden.iter().any(|a| a == "--bandeja"), "{orden:?}");
}

#[given(regex = r"^el perfil activo es (\S+) y los G522 están (conectados|apagados)$")]
fn activo_y_g522(m: &mut Mundo, perfil: String, estado: String) {
    con_juegos_y_peliculas(m);
    assert_eq!(
        perfil, "Juegos",
        "el perfil guardado de antes que está activo"
    );
    m.encendidos = estado == "conectados";
    if !m.encendidos {
        // La aplicación ya está en marcha y los ve apagados.
        consultar(m, false);
    }
}

#[when("la aplicación arranca")]
fn la_aplicacion_arranca(m: &mut Mundo) {
    m.llamadas_antes = m.falso.llamadas().len();
    m.reabrir();
    let encendidos = m.encendidos;
    consultar(m, encendidos);
}

// US-18 · Reaplicar al encender los auriculares

#[when("enciendo los G522")]
fn enciendo(m: &mut Mundo) {
    m.llamadas_antes = m.falso.llamadas().len();
    consultar(m, true);
}

#[then(regex = r"^en (\d+) s o menos headsetcontrol recibe todos los ajustes de (\S+)$")]
fn recibe_a_tiempo(m: &mut Mundo, segundos: u64, perfil: String) {
    // Apagados se consulta en bucle con 0,2 s de pausa, y el perfil se aplica en la misma
    // consulta que los ve encendidos, sin esperar a otra. El total con los G522 de verdad
    // (responden 4,5 s después de encenderlos) se mide a mano (NFR-02).
    assert!(ESPERA_DESCONECTADOS.as_secs() < segundos);
    let llamadas = m.falso.llamadas();
    assert_eq!(
        llamadas.len(),
        m.llamadas_antes + 2,
        "la consulta que los ve encendidos y, justo después, la que aplica: {llamadas:?}"
    );
    let ajustes = m
        .coordinador()
        .ajustes()
        .ajustes_de_perfil(&perfil)
        .expect("el perfil existe");
    recibio_en_una_llamada(m, &ajustes);
}

#[then("los ajustes se muestran aplicados")]
fn se_muestran_aplicados(m: &mut Mundo) {
    let valores: Vec<_> = m.coordinador().ajustes().valores().collect();
    assert!(!valores.is_empty());
    for (ajuste, estado) in valores {
        assert_eq!(estado, Estado::Aplicado, "{ajuste:?}");
    }
}

#[given("con los G522 apagados cambié las luces a apagadas")]
fn cambie_las_luces_apagados(m: &mut Mundo) {
    con_juegos_y_peliculas(m);
    consultar(m, false);
    // Con los auriculares apagados, headsetcontrol no consigue aplicarlo.
    m.falso.responder(Err(RunError::TimedOut));
    m.coordinador().aplicar(Setting::Lights(false));
    assert_eq!(
        m.coordinador().ajustes().estado(Clave::Luces),
        Estado::Pendiente
    );
}

#[then("headsetcontrol recibe también las luces apagadas")]
fn recibe_las_luces_apagadas(m: &mut Mundo) {
    let llamadas = m.falso.llamadas();
    let ultima = llamadas.last().expect("headsetcontrol recibió la llamada");
    let esperadas = opciones_esperadas(Setting::Lights(false));
    assert!(
        ultima.windows(2).any(|w| w == esperadas),
        "esperaba {esperadas:?} en {ultima:?}"
    );
}

#[then("las luces dejan de mostrarse pendientes")]
fn luces_no_pendientes(m: &mut Mundo) {
    assert_eq!(
        m.coordinador().ajustes().estado(Clave::Luces),
        Estado::Aplicado
    );
}

#[given("todavía no existe ningún perfil")]
fn sin_perfiles(m: &mut Mundo) {
    // La aplicación arrancó con los G522 encendidos (leyó su sidetone, que no crea ningún
    // perfil) y después se apagaron.
    consultar(m, true);
    consultar(m, false);
    assert_eq!(m.coordinador().ajustes().perfil_activo(), None);
    assert!(m.coordinador().ajustes().valores().next().is_some());
}

#[then("no se envía ningún ajuste")]
fn no_se_envia_nada(m: &mut Mundo) {
    let llamadas = m.falso.llamadas();
    let aplicar: Vec<_> = llamadas[m.llamadas_antes..]
        .iter()
        .filter(|l| !l.iter().any(|a| a == "-b"))
        .collect();
    assert!(aplicar.is_empty(), "{aplicar:?}");
}

// US-19 · Reintentar y avisar de fallos

/// La capacidad de headsetcontrol y la clave de un ajuste nombrado en un escenario.
fn ajuste_nombrado(nombre: &str) -> (&'static str, Clave) {
    match nombre {
        "el sidetone" => ("CAP_SIDETONE", Clave::Sidetone),
        "las luces" => ("CAP_LIGHTS", Clave::Luces),
        otro => panic!("ajuste sin preparar en los escenarios: {otro}"),
    }
}

/// La respuesta de los G522 a una llamada que aplica estas capacidades, con el resultado de
/// cada una: la respuesta real a un preset, con sus `actions` cambiadas.
fn respuesta_con(resultados: &[(&str, bool)]) -> String {
    let mut json: serde_json::Value =
        serde_json::from_str(&muestra("g522-preset-aplicar")).expect("la muestra es JSON");
    json["actions"] = resultados
        .iter()
        .map(|(capacidad, aplicada)| {
            serde_json::json!({
                "capability": capacidad,
                "device": "Logitech G522 LIGHTSPEED",
                "status": if *aplicada { "success" } else { "failure" },
            })
        })
        .collect();
    json.to_string()
}

#[given("los G522 acaban de reconectarse")]
fn acaban_de_reconectarse(m: &mut Mundo) {
    // Juegos, activo, con el preset 3, el sidetone en 3 y las luces apagadas. La aplicación veía
    // los G522 apagados; la consulta que los ve volver es la del paso siguiente.
    let carpeta = CarpetaTemporal::nueva();
    carpeta.escribir_perfiles(&serde_json::json!({
        "version": 1,
        "perfil_activo": "Juegos",
        "perfiles": {
            "Juegos": {
                "ecualizador": { "tipo": "preset", "numero": 3 },
                "sidetone": 3,
                "luces": false
            }
        }
    }));
    m.carpeta = Some(carpeta);
    m.monitor = None;
    consultar(m, false);
}

#[when(
    regex = r"^(el sidetone|las luces) fallan? al aplicarse y (funciona|también) en el reintento$"
)]
fn falla_al_aplicarse(m: &mut Mundo, nombre: String, reintento: String) {
    let (capacidad, _) = ajuste_nombrado(&nombre);
    m.falso
        .responder_json(&muestra("g522-success-battery_available"), true);
    let primera: Vec<(&str, bool)> = ["CAP_EQUALIZER_PRESET", "CAP_SIDETONE", "CAP_LIGHTS"]
        .into_iter()
        .map(|c| (c, c != capacidad))
        .collect();
    m.falso.responder_json(&respuesta_con(&primera), true);
    m.falso.responder_json(
        &respuesta_con(&[(capacidad, reintento == "funciona")]),
        true,
    );
    m.llamadas_antes = m.falso.llamadas().len();
    m.avanzar(1);
    m.consultar_bateria();
    assert!(
        m.falso.sin_respuestas(),
        "se aplicó una vez y se reintentó una vez"
    );
}

#[then(regex = r"^(el sidetone|las luces) se muestran? (aplicado|pendientes)$")]
fn se_muestra(m: &mut Mundo, nombre: String, estado: String) {
    let (_, clave) = ajuste_nombrado(&nombre);
    let esperado = if estado == "aplicado" {
        Estado::Aplicado
    } else {
        Estado::Pendiente
    };
    assert_eq!(m.coordinador().ajustes().estado(clave), esperado);
}

#[then("no aparece ninguna notificación")]
fn ninguna_notificacion(m: &mut Mundo) {
    assert!(m.no_aplicados.is_empty(), "{:?}", m.no_aplicados);
    assert!(m.avisos.is_empty(), "{:?}", m.avisos);
}

#[then(regex = r"^aparece una notificación que dice que (.+)$")]
fn notificacion_que_dice(m: &mut Mundo, texto: String) {
    let claves = m.no_aplicados.last().expect("apareció una notificación");
    let aviso = aviso_de_no_aplicados(claves, Idioma::Espanol);
    assert!(
        aviso.detalle.to_lowercase().contains(&texto.to_lowercase()),
        "esperaba «{texto}» en {aviso:?}"
    );
}

// US-20 · Reaplicar al salir de suspensión o a mano

/// La salida de suspensión (el vigilante de logind) y la opción de la bandeja mandan al
/// coordinador la orden `Reaplicar`, que hace esto. La consulta siguiente, que llega enseguida,
/// vuelve a aplicar el perfil si los G522 están conectados.
fn pedir_reaplicar(m: &mut Mundo) {
    m.llamadas_antes = m.falso.llamadas().len();
    m.coordinador().pedir_reaplicar();
    consultar(m, true);
}

#[when("el PC sale de suspensión con los G522 encendidos")]
fn sale_de_suspension(m: &mut Mundo) {
    // Antes de suspender, la aplicación estaba en marcha con los G522 encendidos: ya les había
    // aplicado el perfil al verlos.
    consultar(m, true);
    pedir_reaplicar(m);
}

#[given("cambié el sidetone con headsetcontrol en la terminal")]
fn cambie_el_sidetone_en_la_terminal(m: &mut Mundo) {
    con_juegos_y_peliculas(m);
    consultar(m, true);
    // Por ejemplo, `headsetcontrol -s 128`: la consulta siguiente lee el sidetone nuevo y la
    // ventana lo muestra (FR-19).
    m.falso
        .responder_json(&muestra("g522-success-battery_available"), true);
    m.avanzar(2);
    m.consultar_bateria();
}

#[when("elijo volver a aplicar el perfil en el menú de la bandeja")]
fn vuelvo_a_aplicar(m: &mut Mundo) {
    pedir_reaplicar(m);
}

#[then("headsetcontrol recibe todos los ajustes del perfil activo")]
fn recibe_los_del_activo(m: &mut Mundo) {
    let activo = m
        .coordinador()
        .ajustes()
        .perfil_activo()
        .expect("hay un perfil activo")
        .to_string();
    let ajustes = m
        .coordinador()
        .ajustes()
        .ajustes_de_perfil(&activo)
        .expect("el perfil existe");
    recibio_en_una_llamada(m, &ajustes);
}
