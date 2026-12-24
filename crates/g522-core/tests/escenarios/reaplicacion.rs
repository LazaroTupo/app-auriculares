//! Pasos de FT-05 · Reaplicación al reconectar.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use cucumber::{given, then, when};

use crate::Mundo;
use crate::falso::muestra;
use crate::perfiles::{con_juegos_y_peliculas, todo_con_exito};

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
        m.falso.responder_json(&todo_con_exito(), true);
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
