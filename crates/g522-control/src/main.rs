//! G522 Control: proceso residente con icono en la bandeja y ventana de ajustes.
//!
//! Hilos (`docs/architecture.md`): GTK en el principal, la bandeja (ksni) en el suyo, y el resto
//! habla con GTK por canales.

mod avisos;
mod icon;
mod tray;
mod window;

use std::cell::Cell;
use std::rc::Rc;

use g522_core::engine::{Device, HeadsetControlEngine, ProcessRunner};
use g522_core::monitor::{Evento, Monitor, SystemClock};
use gtk::glib;
use gtk::prelude::*;
use ksni::blocking::{Handle, TrayMethods};

use tray::{Bandeja, Orden};

const APP_ID: &str = "io.github.LazaroTupo.G522Control";

/// El coordinador vive en su propio hilo y es el único que llama a headsetcontrol, así que las
/// llamadas nunca se solapan. Actualiza el icono y muestra los avisos directamente: la bandeja
/// tiene su propio hilo y el bucle de GTK nunca espera a headsetcontrol (NFR-04). Termina con el
/// proceso.
fn arrancar_coordinador(bandeja: Handle<Bandeja>) {
    let motor = HeadsetControlEngine::new(ProcessRunner::headsetcontrol(), Device::from_env());
    let lanzado = std::thread::Builder::new()
        .name("coordinador".into())
        .spawn(move || {
            Monitor::new(motor).run(
                &SystemClock,
                |evento| match evento {
                    Evento::Vista(vista) => {
                        bandeja.update(|b| b.vista = Some(vista));
                    }
                    Evento::Aviso(aviso) => avisos::mostrar(&aviso),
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

    app.connect_startup(|app| {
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
        if let Some(bandeja) = bandeja.clone() {
            arrancar_coordinador(bandeja);
        }
        // La aplicación sigue viva sin ventanas mientras esté en la bandeja.
        let retencion = app.hold();
        let app = app.clone();
        glib::spawn_future_local(async move {
            let _retencion = retencion;
            while let Ok(orden) = recibidas.recv().await {
                match orden {
                    Orden::AbrirVentana => window::mostrar(&app),
                    Orden::Salir => {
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
            window::mostrar(app);
        }
    });

    // GTK no conoce `--bandeja`: se le pasa solo el nombre del programa.
    let programa: Vec<String> = std::env::args().take(1).collect();
    app.run_with_args(&programa)
}
