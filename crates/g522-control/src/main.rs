//! G522 Control: proceso residente con icono en la bandeja y ventana de ajustes.
//!
//! Hilos (`docs/architecture.md`): GTK en el principal, la bandeja (ksni) en el suyo, y el resto
//! habla con GTK por canales.

mod avisos;
mod editor_parametrico;
mod icon;
mod idioma;
mod suspension;
mod tray;
mod window;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};

use g522_core::ajustes::Ajustes;
use g522_core::almacen::Almacen;
use g522_core::compat::Compatibility;
use g522_core::connection::EstadoDeLosAuriculares;
use g522_core::engine::{Device, HeadsetControlEngine, ProcessRunner};
use g522_core::monitor::{Evento, Informe, Monitor, Orden, SystemClock};
use g522_core::textos::Idioma;
use gtk::glib;
use gtk::prelude::*;
use ksni::blocking::{Handle, TrayMethods};

use tray::Bandeja;

const APP_ID: &str = "io.github.LazaroTupo.G522Control";

/// Lo que el coordinador manda a la ventana.
enum ALaVentana {
    /// Los ajustes cambiaron.
    Ajustes(Box<Ajustes>),
    /// El resultado de exportar o importar.
    Informe(Informe),
    /// El estado de los auriculares, para el subtítulo.
    Estado(EstadoDeLosAuriculares),
    /// El resultado de comprobar headsetcontrol al arrancar (US-01).
    Compatibilidad(Compatibility),
}

/// El coordinador vive en su propio hilo y es el único que llama a headsetcontrol, así que las
/// llamadas nunca se solapan. Actualiza el icono y muestra los avisos directamente: la bandeja
/// tiene su propio hilo. Recibe las órdenes de la ventana por `buzon` y le devuelve los ajustes por
/// `a_la_ventana`, así que el bucle de GTK nunca espera a headsetcontrol (NFR-04). Termina con el
/// proceso.
fn arrancar_coordinador(
    bandeja: Handle<Bandeja>,
    buzon: Receiver<Orden>,
    a_la_ventana: async_channel::Sender<ALaVentana>,
) {
    let motor = HeadsetControlEngine::new(ProcessRunner::headsetcontrol(), Device::from_env());
    // Los ajustes se guardan en las carpetas XDG del usuario (FR-25). Sin carpeta personal, la
    // aplicación funciona igual, pero no recuerda nada al cerrarla.
    let mut monitor = Monitor::new(motor);
    match Almacen::del_usuario() {
        Some(almacen) => monitor = monitor.con_almacen(almacen),
        None => eprintln!("No se encuentra la carpeta personal: los ajustes no se guardarán."),
    }
    let lanzado = std::thread::Builder::new()
        .name("coordinador".into())
        .spawn(move || {
            // Al arrancar se comprueba que headsetcontrol está y es compatible (US-01), en este
            // hilo para no hacer esperar a la ventana (NFR-04).
            let motor =
                HeadsetControlEngine::new(ProcessRunner::headsetcontrol(), Device::from_env());
            let compat = Compatibility::check(&motor);
            if let Some(aviso) = compat.notice(Idioma::Espanol) {
                eprintln!("{aviso}");
            }
            let _ = a_la_ventana.send_blocking(ALaVentana::Compatibilidad(compat));
            // El idioma de los últimos ajustes, para la bandeja y los avisos (FT-07).
            let mut idioma = Idioma::default();
            monitor.run(
                &SystemClock,
                &buzon,
                |evento| match evento {
                    Evento::Vista(vista) => {
                        bandeja.update(|b| b.vista = Some(vista));
                    }
                    Evento::Aviso(aviso) => avisos::mostrar(&aviso, idioma),
                    Evento::NoAplicados(claves) => avisos::mostrar_no_aplicados(&claves, idioma),
                    Evento::Ajustes(ajustes) => {
                        // El menú de la bandeja muestra los perfiles y el activo (FR-31).
                        let perfiles = ajustes.nombres_de_perfiles();
                        let activo = ajustes.perfil_activo().map(str::to_owned);
                        idioma = ajustes.idioma();
                        bandeja.update(|b| {
                            b.perfiles = perfiles;
                            b.activo = activo;
                            b.idioma = idioma;
                        });
                        let _ = a_la_ventana.send_blocking(ALaVentana::Ajustes(ajustes));
                    }
                    Evento::EstadoAuriculares(estado) => {
                        let _ = a_la_ventana.send_blocking(ALaVentana::Estado(estado));
                    }
                    Evento::Informe(informe) => {
                        let _ = a_la_ventana.send_blocking(ALaVentana::Informe(informe));
                    }
                },
                || !bandeja.is_closed(),
            );
        });
    if let Err(e) = lanzado {
        eprintln!("No se pudo arrancar el coordinador: {e}");
    }
}

fn main() -> glib::ExitCode {
    // Desde el arranque de la sesión se lanza con `--bandeja`: solo el icono, sin abrir la ventana.
    let solo_bandeja = std::env::args().any(|a| a == "--bandeja");
    let app = gtk::Application::builder().application_id(APP_ID).build();
    let (ordenes, buzon) = mpsc::channel();
    // Al salir de suspensión, el vigilante pide al coordinador volver a aplicar el perfil (FR-40).
    suspension::vigilar(ordenes.clone());
    let ventana = window::Ventana::new(ordenes);
    // El buzón pasa al coordinador cuando arranca.
    let buzon = Cell::new(Some(buzon));

    let ventana_inicio = ventana.clone();
    app.connect_startup(move |app| {
        let ventana = ventana_inicio.clone();
        let (ordenes, recibidas) = async_channel::unbounded();
        let mut nueva = Bandeja::new(ordenes);
        // La fuente del escritorio (Cinnamon la pasa a GTK), para que el número se vea como el
        // texto del panel.
        if let Some(nombre) = gtk::Settings::default().and_then(|s| s.gtk_font_name()) {
            nueva.fuente = icon::familia_de_fuente(&nombre);
        }
        let bandeja = match nueva.spawn() {
            Ok(bandeja) => Some(bandeja),
            Err(e) => {
                eprintln!("No se pudo mostrar el icono en la bandeja: {e}");
                None
            }
        };
        let (a_la_ventana, ajustes_nuevos) = async_channel::unbounded();
        if let (Some(bandeja), Some(buzon)) = (bandeja.clone(), buzon.take()) {
            arrancar_coordinador(bandeja, buzon, a_la_ventana);
        }
        glib::spawn_future_local({
            let ventana = ventana.clone();
            async move {
                while let Ok(mensaje) = ajustes_nuevos.recv().await {
                    match mensaje {
                        ALaVentana::Ajustes(ajustes) => ventana.recibir(*ajustes),
                        ALaVentana::Informe(informe) => ventana.informar(&informe),
                        ALaVentana::Estado(estado) => ventana.mostrar_estado(estado),
                        ALaVentana::Compatibilidad(compat) => {
                            ventana.mostrar_compatibilidad(compat)
                        }
                    }
                }
            }
        });
        // La aplicación sigue viva sin ventanas mientras esté en la bandeja.
        let retencion = app.hold();
        let app = app.clone();
        glib::spawn_future_local(async move {
            let _retencion = retencion;
            while let Ok(orden) = recibidas.recv().await {
                match orden {
                    tray::Orden::AbrirVentana => ventana.mostrar(&app),
                    tray::Orden::ActivarPerfil(nombre) => ventana.activar_perfil(&nombre),
                    tray::Orden::Reaplicar => ventana.reaplicar(),
                    tray::Orden::Salir => {
                        if let Some(bandeja) = &bandeja {
                            bandeja.shutdown();
                        }
                        app.quit();
                    }
                }
            }
        });
    });

    // La primera activación con `--bandeja` no abre la ventana; las siguientes (volver a lanzar la
    // aplicación desde el menú) sí.
    let primera = Rc::new(Cell::new(true));
    app.connect_activate(move |app| {
        if !(primera.replace(false) && solo_bandeja) {
            ventana.mostrar(app);
        }
    });

    // GTK no conoce `--bandeja`: se le pasa solo el nombre del programa.
    let programa: Vec<String> = std::env::args().take(1).collect();
    app.run_with_args(&programa)
}
