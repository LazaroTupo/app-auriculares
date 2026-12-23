//! La ventana principal. Por ahora solo existe para poder abrirla desde la bandeja (US-04);
//! los ajustes llegan con FT-03.

use gtk::prelude::*;

/// Muestra la ventana principal, creándola si todavía no existe.
pub fn mostrar(app: &gtk::Application) {
    if let Some(ventana) = app.windows().first() {
        ventana.present();
        return;
    }
    let ventana = gtk::ApplicationWindow::builder()
        .application(app)
        .title("G522 Control")
        .default_width(480)
        .default_height(360)
        .build();
    let aviso = gtk::Label::new(Some(
        "Aquí estarán los ajustes de los auriculares.\nTodavía están en construcción.",
    ));
    aviso.set_justify(gtk::Justification::Center);
    ventana.set_child(Some(&aviso));
    ventana.present();
}
