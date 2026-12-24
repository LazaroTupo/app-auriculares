//! NFR-10: si la aplicación muere a mitad de un guardado, los perfiles y ajustes guardados no se
//! pierden ni se dañan. Un proceso hijo guarda sin parar y se mata con `SIGKILL` 50 veces, en
//! momentos distintos; tras cada muerte, lo guardado se lee entero.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use g522_core::ajustes::Ajustes;
use g522_core::almacen::Almacen;
use g522_core::settings::{Clave, Setting};

const VUELTAS: u64 = 50;
const PERFILES: [&str; 3] = ["Cine", "Juegos", "Predeterminado"];
const CARPETA: &str = "G522_CARPETA_NFR10";

/// Tres perfiles; `n` cambia el sidetone del activo para que cada guardado escriba algo distinto.
fn ajustes(n: u8) -> Ajustes {
    let mut ajustes = Ajustes::default();
    ajustes.elegir(Setting::Sidetone(1));
    ajustes.crear_perfil("Cine").expect("el nombre es válido");
    ajustes.crear_perfil("Juegos").expect("el nombre es válido");
    ajustes.elegir(Setting::Sidetone(n % 10));
    ajustes
}

fn almacen(carpeta: &Path) -> Almacen {
    Almacen::en(carpeta.join("config"), carpeta.join("estado"))
}

/// Si alguna carpeta tiene un archivo apartado como `.dañado` (lo que hace `cargar` con uno que
/// no se puede leer).
fn hay_danados(carpeta: &Path) -> bool {
    ["config", "estado"].iter().any(|sub| {
        std::fs::read_dir(carpeta.join(sub))
            .into_iter()
            .flatten()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().contains("dañado"))
    })
}

/// El proceso hijo: guarda sin parar hasta que lo matan. Solo hace algo cuando lo lanza
/// `matar_a_mitad_de_un_guardado_no_pierde_ni_dana_perfiles`.
#[test]
#[ignore = "lo lanza como proceso hijo la prueba de NFR-10"]
fn hijo_que_guarda_sin_parar() {
    let Some(carpeta) = std::env::var_os(CARPETA) else {
        return;
    };
    let almacen = almacen(Path::new(&carpeta));
    for n in (0..=u8::MAX).cycle() {
        almacen.guardar(&ajustes(n)).expect("se puede guardar");
    }
}

#[test]
fn matar_a_mitad_de_un_guardado_no_pierde_ni_dana_perfiles() {
    let carpeta: PathBuf = std::env::temp_dir().join(format!("g522-nfr10-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&carpeta);
    almacen(&carpeta)
        .guardar(&ajustes(0))
        .expect("se puede guardar");
    let mut sidetones = BTreeSet::new();
    for vuelta in 0..VUELTAS {
        let mut hijo = Command::new(std::env::current_exe().expect("la prueba sabe dónde está"))
            .args([
                "--exact",
                "hijo_que_guarda_sin_parar",
                "--ignored",
                "--test-threads=1",
            ])
            .env(CARPETA, &carpeta)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("se puede lanzar el proceso hijo");
        // Entre 20 y 120 ms, distinto en cada vuelta: el hijo ya está guardando sin parar.
        std::thread::sleep(Duration::from_millis(20 + (vuelta * 37) % 100));
        hijo.kill().expect("se puede matar al hijo"); // SIGKILL en Linux
        hijo.wait().expect("el hijo termina");

        let cargados = almacen(&carpeta).cargar();
        assert_eq!(cargados.nombres_de_perfiles(), PERFILES, "vuelta {vuelta}");
        assert!(
            !hay_danados(&carpeta),
            "vuelta {vuelta}: un archivo quedó dañado"
        );
        let Some(Setting::Sidetone(nivel)) = cargados.valor(Clave::Sidetone) else {
            panic!("vuelta {vuelta}: se perdió el sidetone del perfil activo");
        };
        sidetones.insert(nivel);
    }
    let _ = std::fs::remove_dir_all(&carpeta);
    // Si siempre se leyera el mismo valor, el hijo no habría llegado a guardar y la prueba no
    // demostraría nada.
    assert!(
        sidetones.len() > 1,
        "el hijo no llegó a guardar: {sidetones:?}"
    );
}
