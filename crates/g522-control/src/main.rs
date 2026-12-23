//! G522 Control: proceso residente con icono en la bandeja y ventana de ajustes.
//!
//! Hilos (`docs/architecture.md`): GTK en el principal, la bandeja (ksni) en el suyo, y el resto
//! habla con GTK por canales.

mod tray;
mod window;

use std::cell::Cell;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use ksni::blocking::TrayMethods;

use tray::{Bandeja, Orden};

const APP_ID: &str = "io.github.LazaroTupo.G522Control";

fn main() -> glib::ExitCode {
    // Desde el arranque de la sesión se lanza con `--bandeja`: solo el icono, sin abrir la ventana.
    let solo_bandeja = std::env::args().any(|a| a == "--bandeja");
    let app = gtk::Application::builder().application_id(APP_ID).build();

    app.connect_startup(|app| {
        let (ordenes, recibidas) = async_channel::unbounded();
        let bandeja = match Bandeja::new(ordenes).spawn() {
            Ok(bandeja) => Some(bandeja),
            Err(e) => {
                eprintln!("No se pudo mostrar el icono en la bandeja: {e}");
                None
            }
        };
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
