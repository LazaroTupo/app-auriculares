//! La ventana de ajustes (FT-03), con el aspecto de `docs/ui/style-guide.md`: una sola página
//! con el tema del escritorio y sin CSS propio (NFR-15). Habla con el coordinador por canales,
//! así que nunca espera a headsetcontrol (NFR-04).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::Sender;

use g522_core::ajustes::Ajustes;
use g522_core::monitor::Orden;
use g522_core::settings::{Clave, PRESETS, Setting};
use gtk::prelude::*;

/// Qué fila del desplegable de presets corresponde al valor del ecualizador. Sin un preset
/// elegido (nada aplicado todavía, o una curva), no se marca ninguna.
fn fila_del_preset(valor: Option<Setting>) -> u32 {
    match valor {
        Some(Setting::EqualizerPreset(numero)) => u32::from(numero),
        _ => gtk::INVALID_LIST_POSITION,
    }
}

/// GTK escribe "(None)" en un desplegable sin nada elegido y no deja cambiarlo. Se busca su
/// etiqueta interna (la página "empty") y se le pone `texto`. Si otra versión de GTK la cambia, se
/// queda el texto de GTK.
fn texto_sin_eleccion(desplegable: &gtk::DropDown, texto: &str) {
    let mut pendientes = vec![desplegable.clone().upcast::<gtk::Widget>()];
    while let Some(widget) = pendientes.pop() {
        if let Some(pila) = widget.downcast_ref::<gtk::Stack>()
            && let Some(etiqueta) = pila.child_by_name("empty").and_downcast::<gtk::Label>()
        {
            etiqueta.set_text(texto);
            return;
        }
        let mut hijo = widget.first_child();
        while let Some(h) = hijo {
            hijo = h.next_sibling();
            pendientes.push(h);
        }
    }
}

/// Los controles de la ventana, que existen desde que se abre por primera vez.
struct Controles {
    ventana: gtk::ApplicationWindow,
    preset: gtk::DropDown,
    estado_eq: gtk::Label,
    /// Mientras se pinta el estado que manda el coordinador, los cambios no son del usuario.
    pintando: Rc<Cell<bool>>,
}

/// La ventana y lo último que se sabe de los ajustes, para pintarla al abrirla.
pub struct Ventana {
    ordenes: Sender<Orden>,
    ajustes: RefCell<Ajustes>,
    controles: RefCell<Option<Controles>>,
}

impl Ventana {
    pub fn new(ordenes: Sender<Orden>) -> Rc<Self> {
        Rc::new(Self {
            ordenes,
            ajustes: RefCell::default(),
            controles: RefCell::default(),
        })
    }

    /// Muestra la ventana, creándola la primera vez. Al cerrarla solo se oculta.
    pub fn mostrar(&self, app: &gtk::Application) {
        if self.controles.borrow().is_none() {
            *self.controles.borrow_mut() = Some(self.construir(app));
            self.pintar();
        }
        if let Some(c) = self.controles.borrow().as_ref() {
            c.ventana.present();
        }
    }

    /// El coordinador manda el estado nuevo de los ajustes.
    pub fn recibir(&self, ajustes: Ajustes) {
        *self.ajustes.borrow_mut() = ajustes;
        self.pintar();
    }

    fn pintar(&self) {
        let controles = self.controles.borrow();
        let Some(c) = controles.as_ref() else {
            return;
        };
        let ajustes = self.ajustes.borrow();
        c.pintando.set(true);
        c.preset
            .set_selected(fila_del_preset(ajustes.valor(Clave::Ecualizador)));
        c.pintando.set(false);
        c.estado_eq
            .set_text(ajustes.estado(Clave::Ecualizador).texto());
    }

    fn construir(&self, app: &gtk::Application) -> Controles {
        let ventana = gtk::ApplicationWindow::builder()
            .application(app)
            .title("G522 Control")
            .default_width(720)
            .hide_on_close(true)
            .build();
        let pintando = Rc::new(Cell::new(false));

        let caja = gtk::Box::new(gtk::Orientation::Vertical, 12);
        caja.set_margin_top(14);
        caja.set_margin_bottom(18);
        caja.set_margin_start(18);
        caja.set_margin_end(18);

        let titulo = gtk::Label::new(None);
        titulo.set_markup("<b>Ecualizador</b>");
        titulo.set_xalign(0.0);
        caja.append(&titulo);

        // Preset: etiqueta con atajo (Alt+P) que da nombre accesible al desplegable (NFR-16).
        let fila = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let etiqueta = gtk::Label::with_mnemonic("_Preset o curva");
        etiqueta.set_xalign(0.0);
        etiqueta.set_hexpand(true);
        let preset = gtk::DropDown::from_strings(&PRESETS);
        texto_sin_eleccion(&preset, "Elige un preset");
        preset.set_selected(gtk::INVALID_LIST_POSITION);
        etiqueta.set_mnemonic_widget(Some(&preset));
        let estado_eq = gtk::Label::new(None);
        estado_eq.add_css_class("dim-label");
        estado_eq.set_width_chars(12);
        estado_eq.set_xalign(1.0);
        fila.append(&etiqueta);
        fila.append(&preset);
        fila.append(&estado_eq);
        caja.append(&fila);

        // Elegir un preset lo envía al coordinador; el estado llega de vuelta con `recibir`.
        let ordenes = self.ordenes.clone();
        let (pintando_c, estado_c) = (pintando.clone(), estado_eq.clone());
        preset.connect_selected_notify(move |desplegable| {
            let fila = desplegable.selected();
            if pintando_c.get() || fila == gtk::INVALID_LIST_POSITION {
                return;
            }
            let Ok(numero) = u8::try_from(fila) else {
                return;
            };
            estado_c.set_text("… Aplicando");
            if ordenes
                .send(Orden::Aplicar(Setting::EqualizerPreset(numero)))
                .is_err()
            {
                eprintln!("El coordinador no está en marcha: no se puede aplicar el preset.");
            }
        });

        ventana.set_child(Some(&caja));
        Controles {
            ventana,
            preset,
            estado_eq,
            pintando,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_preset_elegido_marca_su_fila() {
        assert_eq!(fila_del_preset(Some(Setting::EqualizerPreset(3))), 3);
    }

    #[test]
    fn sin_preset_no_se_marca_ninguna_fila() {
        assert_eq!(fila_del_preset(None), gtk::INVALID_LIST_POSITION);
        assert_eq!(
            fila_del_preset(Some(Setting::EqualizerCurve([0.0; 10]))),
            gtk::INVALID_LIST_POSITION
        );
    }
}
