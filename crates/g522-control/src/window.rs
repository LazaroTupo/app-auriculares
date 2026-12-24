//! La ventana de ajustes (FT-03), con el aspecto de `docs/ui/style-guide.md`: una sola página
//! con el tema del escritorio y sin CSS propio (NFR-15). Habla con el coordinador por canales,
//! así que nunca espera a headsetcontrol (NFR-04).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::mpsc::Sender;
use std::time::Duration;

use g522_core::ajustes::{Ajustes, Estado};
use g522_core::compat::Compatibility;
use g522_core::connection::EstadoDeLosAuriculares;
use g522_core::ecualizador::{
    self, BANDAS, Opcion, con_banda, curva_de, es_parametrico, filtros_de, nombre_de_banda,
    rotulo_de_banda, texto_de_ganancia,
};
use g522_core::monitor::{Informe, Orden};
use g522_core::parametrico::Parametrico;
use g522_core::settings::{Clave, Setting};
use g522_core::textos::{Idioma, Texto};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};

use crate::editor_parametrico::EditorParametrico;
use crate::idioma::{self, t, tc};

/// Tras el último cambio de una banda con el teclado o la rueda, cuánto se espera antes de
/// enviar la curva. Con el ratón se envía al soltar (RULE-06).
const PAUSA_TECLADO: Duration = Duration::from_millis(350);

/// La fila del desplegable que corresponde a la opción elegida, o ninguna.
fn fila_elegida(elegida: Option<usize>) -> u32 {
    elegida
        .and_then(|i| u32::try_from(i).ok())
        .unwrap_or(gtk::INVALID_LIST_POSITION)
}

/// Los dB de una banda como se muestran: "+3,5" en español y "+3.5" en inglés (RULE-24).
fn texto_db(db: f32) -> String {
    texto_de_ganancia(db, idioma::actual())
}

/// Lo que la ventana hace con la comprobación de headsetcontrol al arrancar (US-01): el aviso que
/// muestra, si hay alguno, y si los controles quedan activos (FR-01, FR-02).
fn aviso_de_compatibilidad(compat: &Compatibility, idioma: Idioma) -> (Option<String>, bool) {
    (compat.notice(idioma), compat.controls_enabled())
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

/// Una entrada del menú de perfiles: su texto y lo que hace.
type AccionDelMenu = (Texto, fn(&Rc<Ventana>));

/// El diálogo de archivos para exportar o importar perfiles, que muestra los JSON.
fn dialogo_de_perfiles(titulo: &str, aceptar: &str) -> gtk::FileDialog {
    let filtro = gtk::FileFilter::new();
    filtro.set_name(Some(t(Texto::FiltroDePerfiles)));
    filtro.add_suffix("json");
    let filtros = gio::ListStore::new::<gtk::FileFilter>();
    filtros.append(&filtro);
    gtk::FileDialog::builder()
        .title(titulo)
        .accept_label(aceptar)
        .modal(true)
        .filters(&filtros)
        .default_filter(&filtro)
        .build()
}

/// Un diálogo que pide un nombre. `validar` devuelve el nombre limpio o el texto del error, que se
/// muestra sin cerrar el diálogo.
fn pedir_nombre(
    padre: &gtk::Window,
    titulo: &str,
    explicacion: &str,
    inicial: &str,
    boton: &str,
    validar: impl Fn(&str) -> Result<String, String> + 'static,
    aceptar: impl Fn(String) + 'static,
) {
    let dialogo = gtk::Window::builder()
        .title(titulo)
        .modal(true)
        .transient_for(padre)
        .resizable(false)
        .default_width(360)
        .build();
    let caja = gtk::Box::new(gtk::Orientation::Vertical, 10);
    caja.set_margin_top(18);
    caja.set_margin_bottom(18);
    caja.set_margin_start(18);
    caja.set_margin_end(18);
    let texto = gtk::Label::new(Some(explicacion));
    texto.set_wrap(true);
    texto.set_xalign(0.0);
    let campo = gtk::Entry::new();
    campo.set_text(inicial);
    campo.set_activates_default(true);
    campo.update_property(&[gtk::accessible::Property::Label(titulo)]);
    let error = gtk::Label::new(None);
    error.add_css_class("error");
    error.set_xalign(0.0);
    let botones = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    botones.set_halign(gtk::Align::End);
    let cancelar = gtk::Button::with_label(t(Texto::Cancelar));
    let confirmar = gtk::Button::with_label(boton);
    confirmar.add_css_class("suggested-action");
    botones.append(&cancelar);
    botones.append(&confirmar);
    caja.append(&texto);
    caja.append(&campo);
    caja.append(&error);
    caja.append(&botones);
    dialogo.set_child(Some(&caja));
    dialogo.set_default_widget(Some(&confirmar));

    let d = dialogo.clone();
    cancelar.connect_clicked(move |_| d.close());
    let d = dialogo.clone();
    confirmar.connect_clicked(move |_| match validar(&campo.text()) {
        Ok(nombre) => {
            aceptar(nombre);
            d.close();
        }
        Err(e) => error.set_text(&e),
    });
    dialogo.present();
}

/// Un control que se arrastra: se envía al soltar el ratón, o tras una pausa con el teclado o la
/// rueda (RULE-06). Cada control lleva el suyo, para que mover uno no cancele el envío de otro.
#[derive(Default)]
struct Deslizador {
    arrastrando: Cell<bool>,
    pausa: RefCell<Option<glib::SourceId>>,
}

impl Deslizador {
    /// El usuario lo está moviendo, o falta enviar lo último que movió.
    fn ocupado(&self) -> bool {
        self.arrastrando.get() || self.pausa.borrow().is_some()
    }

    fn cancelar_pausa(&self) {
        if let Some(pausa) = self.pausa.borrow_mut().take() {
            pausa.remove();
        }
    }
}

/// Cuál es el deslizador de un control, y cómo se envía su valor.
type CualDeslizador = fn(&Controles) -> &Deslizador;
type Enviar = fn(&Ventana);

/// La etiqueta discreta con el estado de un ajuste, alineada a la derecha.
fn etiqueta_de_estado() -> gtk::Label {
    let etiqueta = gtk::Label::new(None);
    etiqueta.add_css_class("dim-label");
    etiqueta.set_width_chars(12);
    etiqueta.set_xalign(1.0);
    etiqueta
}

/// Una escala horizontal de niveles enteros de 0 a `maximo`, con una marca por nivel y el número
/// del nivel a la derecha.
fn escala_de_niveles(maximo: u8) -> gtk::Scale {
    let escala = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, f64::from(maximo), 1.0);
    escala.set_increments(1.0, 1.0);
    escala.set_round_digits(0);
    escala.set_digits(0);
    escala.set_draw_value(true);
    escala.set_value_pos(gtk::PositionType::Right);
    escala.set_width_request(200);
    for nivel in 0..=maximo {
        escala.add_mark(f64::from(nivel), gtk::PositionType::Bottom, None);
    }
    escala
}

/// Una fila de ajuste: la etiqueta con atajo, el control y su estado. La etiqueta da nombre
/// accesible al control (NFR-16).
fn fila_de_ajuste(
    texto: &str,
    control: &impl IsA<gtk::Widget>,
    foco: &impl IsA<gtk::Widget>,
    estado: &gtk::Label,
) -> gtk::Box {
    let fila = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let etiqueta = gtk::Label::with_mnemonic(texto);
    etiqueta.set_xalign(0.0);
    etiqueta.set_hexpand(true);
    etiqueta.set_mnemonic_widget(Some(foco));
    fila.append(&etiqueta);
    fila.append(control);
    fila.append(estado);
    fila
}

/// El título en negrita de una sección.
fn titulo_de_seccion(texto: &str) -> gtk::Label {
    let titulo = gtk::Label::new(None);
    titulo.set_markup(&format!("<b>{texto}</b>"));
    titulo.set_xalign(0.0);
    titulo
}

/// Los controles de la ventana, que existen desde que se abre por primera vez.
struct Controles {
    ventana: gtk::ApplicationWindow,
    /// El menú de perfiles de la barra de título, con el nombre del activo (FR-31).
    menu_perfil: gtk::MenuButton,
    /// La lista de perfiles dentro del menú, que se rehace al pintar.
    lista_perfiles: gtk::Box,
    /// Debajo del título, el estado de los auriculares: "Conectados · 47 %", "Apagados"…
    subtitulo: gtk::Label,
    /// Encima de los ajustes, el aviso de la comprobación de headsetcontrol (US-01).
    aviso: gtk::Label,
    /// Todos los ajustes: se desactivan si headsetcontrol falta o no es compatible (FR-02).
    contenido: gtk::Box,
    eq: gtk::DropDown,
    /// Lo que ofrece cada fila del desplegable, en el mismo orden.
    opciones: RefCell<Vec<Opcion>>,
    estado_eq: gtk::Label,
    menu_curva: gtk::MenuButton,
    escalas: Vec<gtk::Scale>,
    valores: Vec<gtk::Label>,
    /// Mientras se pinta el estado que manda el coordinador, los cambios no son del usuario.
    pintando: Cell<bool>,
    bandas: Deslizador,
    /// El modo del ecualizador: 10 bandas o paramétrico (FR-43).
    modo_bandas: gtk::ToggleButton,
    modo_parametrico: gtk::ToggleButton,
    /// Las dos páginas del ecualizador: "bandas" y "parametrico".
    pila: gtk::Stack,
    editor: EditorParametrico,
    sidetone: gtk::Scale,
    estado_sidetone: gtk::Label,
    arrastre_sidetone: Deslizador,
    /// El LED de silencio: los G522 solo lo encienden o apagan (request 0005).
    led: gtk::Switch,
    estado_led: gtk::Label,
    apagado: gtk::SpinButton,
    estado_apagado: gtk::Label,
    /// El apagado automático se envía tras una pausa, no con cada pulsación.
    espera_apagado: Deslizador,
    luces: gtk::Switch,
    estado_luces: gtk::Label,
    voz: gtk::Switch,
    estado_voz: gtk::Label,
}

/// La ventana y lo último que se sabe de los ajustes, para pintarla al abrirla.
pub struct Ventana {
    /// La propia ventana, para los controles que se crean al pintar.
    yo: Weak<Ventana>,
    ordenes: Sender<Orden>,
    ajustes: RefCell<Ajustes>,
    /// Lo último que se sabe de los auriculares, para el subtítulo.
    estado_auriculares: Cell<Option<EstadoDeLosAuriculares>>,
    /// El resultado de comprobar headsetcontrol al arrancar.
    compatibilidad: RefCell<Option<Compatibility>>,
    controles: RefCell<Option<Controles>>,
}

impl Ventana {
    pub fn new(ordenes: Sender<Orden>) -> Rc<Self> {
        Rc::new_cyclic(|yo| Self {
            yo: yo.clone(),
            ordenes,
            ajustes: RefCell::default(),
            estado_auriculares: Cell::default(),
            compatibilidad: RefCell::default(),
            controles: RefCell::default(),
        })
    }

    /// Muestra la ventana, creándola la primera vez. Al cerrarla solo se oculta.
    pub fn mostrar(self: &Rc<Self>, app: &gtk::Application) {
        if self.controles.borrow().is_none() {
            let controles = self.construir(app);
            *self.controles.borrow_mut() = Some(controles);
            self.pintar();
            self.pintar_estado();
            self.pintar_compatibilidad();
        }
        if let Some(c) = self.controles.borrow().as_ref() {
            c.ventana.present();
        }
    }

    /// El coordinador manda el estado nuevo de los ajustes. Si cambió el idioma, la ventana se
    /// vuelve a construir en el idioma nuevo (FR-47).
    pub fn recibir(&self, ajustes: Ajustes) {
        let nuevo = ajustes.idioma();
        *self.ajustes.borrow_mut() = ajustes;
        if nuevo != idioma::actual() {
            idioma::poner(nuevo);
            if let Some(v) = self.yo.upgrade() {
                // Fuera de la señal que lo pidió, que pertenece a los controles que se cambian.
                glib::idle_add_local_once(move || v.reconstruir());
                return;
            }
        }
        self.pintar();
    }

    /// Vuelve a poner los controles en la misma ventana, en el idioma de ahora.
    fn reconstruir(self: &Rc<Self>) {
        let ventana = self.controles.borrow().as_ref().map(|c| c.ventana.clone());
        if let Some(ventana) = ventana {
            let controles = self.construir_en(ventana);
            *self.controles.borrow_mut() = Some(controles);
            self.pintar_estado();
            self.pintar_compatibilidad();
        }
        self.pintar();
    }

    /// El coordinador manda el estado nuevo de los auriculares.
    pub fn mostrar_estado(&self, estado: EstadoDeLosAuriculares) {
        self.estado_auriculares.set(Some(estado));
        self.pintar_estado();
    }

    /// El coordinador manda el resultado de comprobar headsetcontrol al arrancar (US-01).
    pub fn mostrar_compatibilidad(&self, compat: Compatibility) {
        *self.compatibilidad.borrow_mut() = Some(compat);
        self.pintar_compatibilidad();
    }

    fn pintar_compatibilidad(&self) {
        let controles = self.controles.borrow();
        let (Some(c), Some(compat)) = (controles.as_ref(), self.compatibilidad.borrow().clone())
        else {
            return;
        };
        let (aviso, activos) = aviso_de_compatibilidad(&compat, idioma::actual());
        c.aviso.set_label(aviso.as_deref().unwrap_or_default());
        c.aviso.set_visible(aviso.is_some());
        c.contenido.set_sensitive(activos);
    }

    fn pintar_estado(&self) {
        if let (Some(c), Some(estado)) = (
            self.controles.borrow().as_ref(),
            self.estado_auriculares.get(),
        ) {
            c.subtitulo.set_label(&estado.texto(idioma::actual()));
        }
    }

    /// Activa un perfil elegido en el menú de la bandeja o en el de la ventana (FR-29).
    pub fn activar_perfil(&self, nombre: &str) {
        self.enviar(Orden::ActivarPerfil(nombre.to_string()));
    }

    /// Vuelve a aplicar el perfil activo, pedido desde el menú de la bandeja (FR-41).
    pub fn reaplicar(&self) {
        self.enviar(Orden::Reaplicar);
    }

    fn enviar(&self, orden: Orden) {
        if self.ordenes.send(orden).is_err() {
            eprintln!("El coordinador no está en marcha: no se puede aplicar el cambio.");
        }
    }

    fn pintar(&self) {
        let controles = self.controles.borrow();
        let Some(c) = controles.as_ref() else {
            return;
        };
        let ajustes = self.ajustes.borrow();
        let valor = ajustes.valor(Clave::Ecualizador);
        let (lista, elegida) = ecualizador::opciones(valor, ajustes.curvas());
        let textos: Vec<String> = lista.iter().map(|o| o.texto(idioma::actual())).collect();
        let textos: Vec<&str> = textos.iter().map(String::as_str).collect();

        c.pintando.set(true);
        c.eq.set_model(Some(&gtk::StringList::new(&textos)));
        c.eq.set_selected(fila_elegida(elegida));
        // La vista la elige el usuario; la paramétrica muestra los filtros de lo aplicado
        // (RULE-19), también los exactos de un preset (RULE-21).
        let parametrico = ajustes.vista_parametrica();
        c.pila
            .set_visible_child_name(if parametrico { "parametrico" } else { "bandas" });
        c.modo_bandas.set_active(!parametrico);
        c.modo_parametrico.set_active(parametrico);
        if parametrico && !c.editor.ocupado() {
            c.editor.mostrar(filtros_de(valor));
        }
        // Si el usuario está moviendo una banda, no se le cambian las barras bajo el ratón.
        if !c.bandas.ocupado() {
            let curva = curva_de(valor);
            for ((escala, etiqueta), db) in c.escalas.iter().zip(&c.valores).zip(curva) {
                escala.set_value(f64::from(db));
                etiqueta.set_text(&texto_db(db));
            }
        }
        if !c.arrastre_sidetone.ocupado() {
            let nivel = match ajustes.valor(Clave::Sidetone) {
                Some(Setting::Sidetone(nivel)) => nivel,
                _ => 0,
            };
            c.sidetone.set_value(f64::from(nivel));
        }
        c.led.set_active(matches!(
            ajustes.valor(Clave::LedMicrofono),
            Some(Setting::MicMuteLed(true))
        ));
        if !c.espera_apagado.ocupado() {
            let minutos = match ajustes.valor(Clave::ApagadoAutomatico) {
                Some(Setting::InactiveTime(minutos)) => minutos,
                _ => 0,
            };
            c.apagado.set_value(f64::from(minutos));
        }
        c.luces.set_active(matches!(
            ajustes.valor(Clave::Luces),
            Some(Setting::Lights(true))
        ));
        c.voz.set_active(matches!(
            ajustes.valor(Clave::AvisosDeVoz),
            Some(Setting::VoicePrompts(true))
        ));
        c.pintando.set(false);

        let propia = elegida
            .and_then(|i| lista.get(i))
            .is_some_and(|o| o.nombre_propio().is_some());
        c.menu_curva.set_sensitive(propia);
        *c.opciones.borrow_mut() = lista;
        c.estado_eq
            .set_text(ajustes.estado(Clave::Ecualizador).texto(idioma::actual()));
        self.pintar_perfiles(c, &ajustes);
        c.estado_sidetone
            .set_text(ajustes.estado(Clave::Sidetone).texto(idioma::actual()));
        for (etiqueta, clave) in [
            (&c.estado_led, Clave::LedMicrofono),
            (&c.estado_apagado, Clave::ApagadoAutomatico),
            (&c.estado_luces, Clave::Luces),
            (&c.estado_voz, Clave::AvisosDeVoz),
        ] {
            etiqueta.set_text(ajustes.estado(clave).texto(idioma::actual()));
        }
    }

    /// El usuario eligió una fila del desplegable.
    fn al_elegir(&self, fila: u32) {
        let controles = self.controles.borrow();
        let Some(c) = controles.as_ref() else {
            return;
        };
        if c.pintando.get() {
            return;
        }
        let opcion = usize::try_from(fila)
            .ok()
            .and_then(|i| c.opciones.borrow().get(i).cloned());
        let ajuste = match opcion {
            Some(Opcion::Preset(numero)) => Setting::EqualizerPreset(numero),
            Some(Opcion::Propia(nombre) | Opcion::PropiaParametrica(nombre)) => {
                match self.ajustes.borrow().curvas().curva(&nombre) {
                    Some(propia) => propia.ajuste(),
                    None => return,
                }
            }
            Some(Opcion::AMano | Opcion::AManoParametrico) | None => return,
        };
        c.estado_eq.set_text(t(Texto::Aplicando));
        self.enviar(Orden::Aplicar(ajuste));
    }

    /// El usuario eligió una vista del ecualizador (FR-43). Cambiar de vista no envía nada a los
    /// auriculares (RULE-19), salvo al volver a 10 bandas con un ajuste paramétrico propio, que
    /// aplica el último valor de 10 bandas (RULE-20). La página cambia enseguida.
    fn al_cambiar_modo(&self, parametrico: bool) {
        let controles = self.controles.borrow();
        let Some(c) = controles.as_ref() else {
            return;
        };
        if c.pintando.get() {
            return;
        }
        let valor = {
            let ajustes = self.ajustes.borrow();
            if parametrico == ajustes.vista_parametrica() {
                return;
            }
            ajustes.valor(Clave::Ecualizador)
        };
        c.pila
            .set_visible_child_name(if parametrico { "parametrico" } else { "bandas" });
        if parametrico {
            c.editor.mostrar(filtros_de(valor));
        } else if es_parametrico(valor) {
            c.estado_eq.set_text(t(Texto::Aplicando));
        }
        self.enviar(Orden::CambiarVista(parametrico));
    }

    /// El editor paramétrico pide enviar sus filtros.
    fn enviar_parametrico(&self, filtros: Parametrico) {
        let controles = self.controles.borrow();
        if let Some(c) = controles.as_ref() {
            self.enviar_si_cambia(Setting::EqualizerParametric(filtros), &c.estado_eq);
        }
    }

    /// Envía la curva de las 10 bandas, si cambió.
    fn enviar_bandas(&self) {
        let controles = self.controles.borrow();
        let Some(c) = controles.as_ref() else {
            return;
        };
        let curva = c
            .escalas
            .iter()
            .enumerate()
            .fold([0.0; 10], |curva, (i, escala)| {
                con_banda(curva, i, escala.value() as f32)
            });
        if self.ajustes.borrow().valor(Clave::Ecualizador) == Some(Setting::EqualizerCurve(curva)) {
            return;
        }
        c.estado_eq.set_text(t(Texto::Aplicando));
        self.enviar(Orden::Aplicar(Setting::EqualizerCurve(curva)));
    }

    /// Envía el nivel de sidetone, si cambió (FR-18).
    fn enviar_sidetone(&self) {
        let controles = self.controles.borrow();
        let Some(c) = controles.as_ref() else {
            return;
        };
        let nivel = c.sidetone.value().round().clamp(0.0, 9.0) as u8;
        {
            let ajustes = self.ajustes.borrow();
            if ajustes.valor(Clave::Sidetone) == Some(Setting::Sidetone(nivel))
                && ajustes.estado(Clave::Sidetone) == Estado::Aplicado
            {
                return;
            }
        }
        c.estado_sidetone.set_text(t(Texto::Aplicando));
        self.enviar(Orden::Aplicar(Setting::Sidetone(nivel)));
    }

    /// Envía un ajuste si no es ya el aplicado, y muestra "Aplicando…" en su estado.
    fn enviar_si_cambia(&self, ajuste: Setting, estado: &gtk::Label) {
        {
            let ajustes = self.ajustes.borrow();
            if ajustes.valor(ajuste.clave()) == Some(ajuste)
                && ajustes.estado(ajuste.clave()) == Estado::Aplicado
            {
                return;
            }
        }
        estado.set_text(t(Texto::Aplicando));
        self.enviar(Orden::Aplicar(ajuste));
    }

    /// Envía el apagado automático (FR-20).
    fn enviar_apagado(&self) {
        let controles = self.controles.borrow();
        let Some(c) = controles.as_ref() else {
            return;
        };
        let minutos = c.apagado.value_as_int().clamp(0, 90) as u8;
        self.enviar_si_cambia(Setting::InactiveTime(minutos), &c.estado_apagado);
    }

    /// Un interruptor cambió: se envía enseguida.
    fn al_cambiar_interruptor(&self, ajuste: Setting) {
        let controles = self.controles.borrow();
        let Some(c) = controles.as_ref() else {
            return;
        };
        if c.pintando.get() {
            return;
        }
        let estado = match ajuste {
            Setting::Lights(_) => &c.estado_luces,
            Setting::MicMuteLed(_) => &c.estado_led,
            _ => &c.estado_voz,
        };
        self.enviar_si_cambia(ajuste, estado);
    }

    /// Tras un cambio con el teclado o la rueda, envía el valor cuando se deja de tocar.
    fn programar_envio(self: &Rc<Self>, cual: CualDeslizador, enviar: Enviar) {
        let controles = self.controles.borrow();
        let Some(c) = controles.as_ref() else {
            return;
        };
        cual(c).cancelar_pausa();
        let debil = Rc::downgrade(self);
        let id = glib::timeout_add_local_once(PAUSA_TECLADO, move || {
            let Some(v) = debil.upgrade() else {
                return;
            };
            if let Some(c) = v.controles.borrow().as_ref() {
                cual(c).pausa.borrow_mut().take();
            }
            enviar(&v);
        });
        *cual(c).pausa.borrow_mut() = Some(id);
    }

    /// El nombre de la curva propia elegida en el desplegable, si lo es.
    fn curva_elegida(&self) -> Option<String> {
        let controles = self.controles.borrow();
        let c = controles.as_ref()?;
        let fila = usize::try_from(c.eq.selected()).ok()?;
        c.opciones
            .borrow()
            .get(fila)
            .and_then(Opcion::nombre_propio)
            .map(str::to_owned)
    }

    fn ventana_gtk(&self) -> Option<gtk::Window> {
        self.controles
            .borrow()
            .as_ref()
            .map(|c| c.ventana.clone().upcast())
    }

    /// El menú de perfiles: el nombre del activo y la lista, con el activo marcado (FR-31).
    fn pintar_perfiles(&self, c: &Controles, ajustes: &Ajustes) {
        let activo = ajustes.perfil_activo();
        c.menu_perfil
            .set_label(activo.unwrap_or(t(Texto::SinPerfil)));
        while let Some(hijo) = c.lista_perfiles.first_child() {
            c.lista_perfiles.remove(&hijo);
        }
        let mut grupo: Option<gtk::CheckButton> = None;
        for nombre in ajustes.nombres_de_perfiles() {
            let opcion = gtk::CheckButton::with_label(&nombre);
            opcion.set_group(grupo.as_ref());
            opcion.set_active(Some(nombre.as_str()) == activo);
            // Elegir otro perfil lo activa y aplica sus ajustes (FR-29).
            let debil = self.yo.clone();
            opcion.connect_toggled(move |opcion| {
                let Some(v) = debil.upgrade() else {
                    return;
                };
                let ya_activo = v.ajustes.borrow().perfil_activo()
                    == Some(opcion.label().unwrap_or_default().as_str());
                if opcion.is_active() && !ya_activo {
                    if let Some(c) = v.controles.borrow().as_ref() {
                        c.menu_perfil.popdown();
                    }
                    v.activar_perfil(&opcion.label().unwrap_or_default());
                }
            });
            grupo.get_or_insert(opcion.clone());
            let fila = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            opcion.set_hexpand(true);
            fila.append(&opcion);
            // El activo no se puede borrar (RULE-12): solo los demás llevan la ×.
            if Some(nombre.as_str()) != activo {
                let borrar = gtk::Button::from_icon_name("window-close-symbolic");
                borrar.add_css_class("flat");
                let texto = tc(Texto::BorrarElPerfil, &[&nombre]);
                borrar.set_tooltip_text(Some(&texto));
                borrar.update_property(&[gtk::accessible::Property::Label(&texto)]);
                let debil = self.yo.clone();
                borrar.connect_clicked(move |_| {
                    if let Some(v) = debil.upgrade() {
                        if let Some(c) = v.controles.borrow().as_ref() {
                            c.menu_perfil.popdown();
                        }
                        v.confirmar_borrado_de_perfil(nombre.clone());
                    }
                });
                fila.append(&borrar);
            }
            c.lista_perfiles.append(&fila);
        }
    }

    /// Pide confirmación y borra un perfil que no es el activo (FR-28).
    fn confirmar_borrado_de_perfil(&self, nombre: String) {
        let Some(padre) = self.ventana_gtk() else {
            return;
        };
        let alerta = gtk::AlertDialog::builder()
            .modal(true)
            .message(tc(Texto::PreguntaBorrarPerfil, &[&nombre]))
            .detail(t(Texto::DetalleBorrarPerfil))
            .buttons([t(Texto::Cancelar), t(Texto::Borrar)])
            .cancel_button(0)
            .default_button(0)
            .build();
        let debil = self.yo.clone();
        alerta.choose(Some(&padre), gio::Cancellable::NONE, move |respuesta| {
            if respuesta == Ok(1)
                && let Some(v) = debil.upgrade()
            {
                v.enviar(Orden::BorrarPerfil(nombre));
            }
        });
    }

    /// Pide dónde guardar el archivo y exporta todos los perfiles (FR-32).
    fn exportar_perfiles(self: &Rc<Self>) {
        let Some(padre) = self.ventana_gtk() else {
            return;
        };
        let dialogo = dialogo_de_perfiles(t(Texto::TituloExportarPerfiles), t(Texto::Exportar));
        dialogo.set_initial_name(Some("perfiles-g522.json"));
        let debil = Rc::downgrade(self);
        dialogo.save(Some(&padre), gio::Cancellable::NONE, move |elegido| {
            if let (Ok(archivo), Some(v)) = (elegido, debil.upgrade())
                && let Some(ruta) = archivo.path()
            {
                v.enviar(Orden::Exportar(ruta));
            }
        });
    }

    /// Pide un archivo exportado e importa sus perfiles (FR-33).
    fn importar_perfiles(self: &Rc<Self>) {
        let Some(padre) = self.ventana_gtk() else {
            return;
        };
        let debil = Rc::downgrade(self);
        dialogo_de_perfiles(t(Texto::TituloImportarPerfiles), t(Texto::Importar)).open(
            Some(&padre),
            gio::Cancellable::NONE,
            move |elegido| {
                if let (Ok(archivo), Some(v)) = (elegido, debil.upgrade())
                    && let Some(ruta) = archivo.path()
                {
                    v.enviar(Orden::Importar(ruta));
                }
            },
        );
    }

    /// Muestra el resultado de exportar o importar, por ejemplo que el archivo no es válido.
    pub fn informar(&self, informe: &Informe) {
        let Some(padre) = self.ventana_gtk() else {
            eprintln!("{}: {}", informe.titulo, informe.detalle);
            return;
        };
        gtk::AlertDialog::builder()
            .modal(true)
            .message(informe.titulo.as_str())
            .detail(informe.detalle.as_str())
            .buttons([t(Texto::Aceptar)])
            .build()
            .show(Some(&padre));
    }

    /// Pide el nombre nuevo del perfil activo (FR-27).
    fn renombrar_perfil(self: &Rc<Self>) {
        let actual = self.ajustes.borrow().perfil_activo().map(str::to_owned);
        let (Some(padre), Some(actual)) = (self.ventana_gtk(), actual) else {
            return;
        };
        let (validar, aceptar) = (Rc::downgrade(self), Rc::downgrade(self));
        let (de, para_validar) = (actual.clone(), actual.clone());
        pedir_nombre(
            &padre,
            t(Texto::TituloRenombrarPerfil),
            &tc(Texto::NuevoNombreDelPerfil, &[&actual]),
            &actual,
            t(Texto::Renombrar),
            move |nombre| {
                let Some(v) = validar.upgrade() else {
                    return Err(t(Texto::VentanaCerrada).into());
                };
                let ajustes = v.ajustes.borrow();
                ajustes
                    .validar_nombre_de_perfil(nombre, Some(&para_validar))
                    .map_err(|e| e.texto(idioma::actual()).to_string())
            },
            move |a| {
                if let Some(v) = aceptar.upgrade() {
                    v.enviar(Orden::RenombrarPerfil { de: de.clone(), a });
                }
            },
        );
    }

    fn guardar_perfil(self: &Rc<Self>) {
        let Some(padre) = self.ventana_gtk() else {
            return;
        };
        let (validar, aceptar) = (Rc::downgrade(self), Rc::downgrade(self));
        pedir_nombre(
            &padre,
            t(Texto::TituloGuardarPerfil),
            t(Texto::ExplicacionGuardarPerfil),
            "",
            t(Texto::Guardar),
            move |nombre| {
                let Some(v) = validar.upgrade() else {
                    return Err(t(Texto::VentanaCerrada).into());
                };
                let ajustes = v.ajustes.borrow();
                ajustes
                    .validar_nombre_de_perfil(nombre, None)
                    .map_err(|e| e.texto(idioma::actual()).to_string())
            },
            move |nombre| {
                if let Some(v) = aceptar.upgrade() {
                    v.enviar(Orden::CrearPerfil(nombre));
                }
            },
        );
    }

    /// El menú de perfiles de la barra de título (`docs/ui/style-guide.md`).
    fn menu_de_perfiles(self: &Rc<Self>) -> (gtk::MenuButton, gtk::Box) {
        let caja = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let titulo = gtk::Label::new(Some(t(Texto::Perfiles)));
        titulo.add_css_class("dim-label");
        titulo.set_xalign(0.0);
        caja.append(&titulo);
        let lista = gtk::Box::new(gtk::Orientation::Vertical, 2);
        caja.append(&lista);
        caja.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        let popover = gtk::Popover::new();
        let grupos: [[AccionDelMenu; 2]; 2] = [
            [
                (Texto::GuardarComoPerfilNuevoMenu, Ventana::guardar_perfil),
                (Texto::RenombrarPerfilMenu, Ventana::renombrar_perfil),
            ],
            [
                (Texto::ExportarPerfilesMenu, Ventana::exportar_perfiles),
                (Texto::ImportarPerfilesMenu, Ventana::importar_perfiles),
            ],
        ];
        for (i, grupo) in grupos.into_iter().enumerate() {
            if i > 0 {
                caja.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
            }
            for (texto, accion) in grupo {
                let boton = gtk::Button::with_label(t(texto));
                boton.add_css_class("flat");
                if let Some(l) = boton.child().and_downcast::<gtk::Label>() {
                    l.set_xalign(0.0);
                }
                let (debil, p) = (Rc::downgrade(self), popover.clone());
                boton.connect_clicked(move |_| {
                    p.popdown();
                    if let Some(v) = debil.upgrade() {
                        accion(&v);
                    }
                });
                caja.append(&boton);
            }
        }
        popover.set_child(Some(&caja));
        let menu = gtk::MenuButton::new();
        menu.set_label(t(Texto::SinPerfil));
        menu.set_popover(Some(&popover));
        menu.set_tooltip_text(Some(t(Texto::PerfilActivo)));
        menu.update_property(&[gtk::accessible::Property::Label(t(Texto::PerfilActivo))]);
        (menu, lista)
    }

    fn guardar_curva(self: &Rc<Self>) {
        let Some(padre) = self.ventana_gtk() else {
            return;
        };
        let (validar, aceptar) = (Rc::downgrade(self), Rc::downgrade(self));
        pedir_nombre(
            &padre,
            t(Texto::TituloGuardarCurva),
            t(Texto::ExplicacionGuardarCurva),
            "",
            t(Texto::Guardar),
            move |nombre| validar_nombre(&validar, nombre, None),
            move |nombre| {
                if let Some(v) = aceptar.upgrade() {
                    v.enviar(Orden::GuardarCurva(nombre));
                }
            },
        );
    }

    fn renombrar_curva(self: &Rc<Self>) {
        let (Some(padre), Some(actual)) = (self.ventana_gtk(), self.curva_elegida()) else {
            return;
        };
        let (validar, aceptar) = (Rc::downgrade(self), Rc::downgrade(self));
        let (de, para_validar) = (actual.clone(), actual.clone());
        pedir_nombre(
            &padre,
            t(Texto::TituloRenombrarCurva),
            &tc(Texto::NuevoNombreDeLaCurva, &[&actual]),
            &actual,
            t(Texto::Renombrar),
            move |nombre| validar_nombre(&validar, nombre, Some(&para_validar)),
            move |a| {
                if let Some(v) = aceptar.upgrade() {
                    v.enviar(Orden::RenombrarCurva { de: de.clone(), a });
                }
            },
        );
    }

    fn borrar_curva(self: &Rc<Self>) {
        let (Some(padre), Some(nombre)) = (self.ventana_gtk(), self.curva_elegida()) else {
            return;
        };
        let alerta = gtk::AlertDialog::builder()
            .modal(true)
            .message(tc(Texto::PreguntaBorrarCurva, &[&nombre]))
            .detail(t(Texto::DetalleBorrarCurva))
            .buttons([t(Texto::Cancelar), t(Texto::Borrar)])
            .cancel_button(0)
            .default_button(0)
            .build();
        let debil = Rc::downgrade(self);
        alerta.choose(Some(&padre), gio::Cancellable::NONE, move |respuesta| {
            if respuesta == Ok(1)
                && let Some(v) = debil.upgrade()
            {
                v.enviar(Orden::BorrarCurva(nombre));
            }
        });
    }

    fn construir(self: &Rc<Self>, app: &gtk::Application) -> Controles {
        let ventana = gtk::ApplicationWindow::builder()
            .application(app)
            .title("G522 Control")
            .default_width(720)
            .hide_on_close(true)
            .build();
        self.construir_en(ventana)
    }

    /// Pone todos los controles en `ventana`, en el idioma de ahora. Al cambiar de idioma se
    /// vuelve a llamar con la misma ventana, que se queda donde estaba (FR-47).
    fn construir_en(self: &Rc<Self>, ventana: gtk::ApplicationWindow) -> Controles {
        let caja = gtk::Box::new(gtk::Orientation::Vertical, 12);
        caja.set_margin_top(14);
        caja.set_margin_bottom(18);
        caja.set_margin_start(18);
        caja.set_margin_end(18);

        // Cabecera: el título y el modo, 10 bandas o paramétrico (FR-43).
        let cabecera = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let titulo = titulo_de_seccion(t(Texto::Ecualizador));
        titulo.set_hexpand(true);
        let modos = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        modos.add_css_class("linked");
        let modo_bandas = gtk::ToggleButton::with_mnemonic(t(Texto::VistaBandas));
        let modo_parametrico = gtk::ToggleButton::with_mnemonic(t(Texto::VistaParametrica));
        modo_parametrico.set_group(Some(&modo_bandas));
        modo_bandas.set_active(true);
        modos.append(&modo_bandas);
        modos.append(&modo_parametrico);
        cabecera.append(&titulo);
        cabecera.append(&modos);
        caja.append(&cabecera);
        for (boton, parametrico) in [(&modo_bandas, false), (&modo_parametrico, true)] {
            let debil = Rc::downgrade(self);
            boton.connect_toggled(move |boton| {
                if boton.is_active()
                    && let Some(v) = debil.upgrade()
                {
                    v.al_cambiar_modo(parametrico);
                }
            });
        }

        // Preset o curva: etiqueta con atajo (Alt+P) que da nombre al desplegable (NFR-16).
        let fila = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let etiqueta = gtk::Label::with_mnemonic(t(Texto::PresetOCurva));
        etiqueta.set_xalign(0.0);
        etiqueta.set_hexpand(true);
        let eq = gtk::DropDown::from_strings(&[]);
        texto_sin_eleccion(&eq, t(Texto::EligeUnPreset));
        etiqueta.set_mnemonic_widget(Some(&eq));
        let guardar = gtk::Button::with_mnemonic(t(Texto::GuardarCurvaBoton));
        let menu_curva = self.menu_de_curva();
        let estado_eq = etiqueta_de_estado();
        fila.append(&etiqueta);
        fila.append(&eq);
        fila.append(&guardar);
        fila.append(&menu_curva);
        fila.append(&estado_eq);
        caja.append(&fila);

        // Las 10 bandas, de −6 a +6 dB en pasos de 0,5 (FR-15).
        let columnas = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        columnas.set_homogeneous(true);
        let mut escalas = Vec::new();
        let mut valores = Vec::new();
        for i in 0..BANDAS.len() {
            let columna = gtk::Box::new(gtk::Orientation::Vertical, 2);
            let valor = gtk::Label::new(Some(&texto_db(0.0)));
            valor.add_css_class("dim-label");
            let escala = gtk::Scale::with_range(
                gtk::Orientation::Vertical,
                f64::from(ecualizador::MIN_DB),
                f64::from(ecualizador::MAX_DB),
                f64::from(ecualizador::PASO_DB),
            );
            escala.set_inverted(true);
            escala.set_increments(f64::from(ecualizador::PASO_DB), 1.0);
            escala.set_draw_value(false);
            escala.add_mark(0.0, gtk::PositionType::Right, None);
            escala.set_height_request(150);
            escala.update_property(&[gtk::accessible::Property::Label(&tc(
                Texto::BandaDe,
                &[&nombre_de_banda(i, idioma::actual())],
            ))]);
            self.vigilar(
                &escala,
                |c| &c.bandas,
                move |c, valor| {
                    let db = con_banda([0.0; 10], i, valor as f32)[i];
                    c.valores[i].set_text(&texto_db(db));
                },
                Ventana::enviar_bandas,
            );
            columna.append(&valor);
            columna.append(&escala);
            columna.append(&gtk::Label::new(Some(&rotulo_de_banda(
                i,
                idioma::actual(),
            ))));
            columnas.append(&columna);
            escalas.push(escala);
            valores.push(valor);
        }
        let pagina_bandas = gtk::Box::new(gtk::Orientation::Vertical, 6);
        pagina_bandas.append(&columnas);
        let hz = gtk::Label::new(Some(t(Texto::EjeDeBandas)));
        hz.add_css_class("dim-label");
        pagina_bandas.append(&hz);

        // El paramétrico: la gráfica con los filtros y sus campos (FR-42, FR-44).
        let debil = Rc::downgrade(self);
        let editor = EditorParametrico::new(move |filtros| {
            if let Some(v) = debil.upgrade() {
                v.enviar_parametrico(filtros);
            }
        });
        let pila = gtk::Stack::new();
        pila.set_vhomogeneous(false);
        pila.add_named(&pagina_bandas, Some("bandas"));
        pila.add_named(editor.widget(), Some("parametrico"));
        caja.append(&pila);

        // Micrófono: el sidetone en los 10 niveles que guardan los auriculares (FR-18).
        caja.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        let microfono = gtk::Label::new(None);
        microfono.set_markup(&format!("<b>{}</b>", t(Texto::Microfono)));
        microfono.set_xalign(0.0);
        caja.append(&microfono);
        let fila_sidetone = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let etiqueta_sidetone = gtk::Label::with_mnemonic(t(Texto::Sidetone));
        etiqueta_sidetone.set_xalign(0.0);
        etiqueta_sidetone.set_hexpand(true);
        let sidetone = escala_de_niveles(9);
        etiqueta_sidetone.set_mnemonic_widget(Some(&sidetone));
        self.vigilar(
            &sidetone,
            |c| &c.arrastre_sidetone,
            |_, _| {},
            Ventana::enviar_sidetone,
        );
        let estado_sidetone = etiqueta_de_estado();
        fila_sidetone.append(&etiqueta_sidetone);
        fila_sidetone.append(&sidetone);
        fila_sidetone.append(&estado_sidetone);
        caja.append(&fila_sidetone);

        // El LED de silencio, encendido o apagado (FR-23, request 0005).
        let led = gtk::Switch::new();
        led.set_valign(gtk::Align::Center);
        let estado_led = etiqueta_de_estado();
        caja.append(&fila_de_ajuste(
            t(Texto::LedDeSilencio),
            &led,
            &led,
            &estado_led,
        ));

        // Energía, luces y voz.
        caja.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        caja.append(&titulo_de_seccion(t(Texto::EnergiaLucesYVoz)));

        // Apagado automático de 0 a 90 minutos, 0 = nunca (FR-20). Se envía tras una pausa.
        let apagado = gtk::SpinButton::with_range(0.0, 90.0, 5.0);
        apagado.set_digits(0);
        apagado.set_width_chars(4);
        let control_apagado = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        control_apagado.append(&apagado);
        control_apagado.append(&gtk::Label::new(Some(t(Texto::MinutosNunca))));
        let estado_apagado = etiqueta_de_estado();
        caja.append(&fila_de_ajuste(
            t(Texto::ApagadoAutomatico),
            &control_apagado,
            &apagado,
            &estado_apagado,
        ));
        let debil = Rc::downgrade(self);
        apagado.connect_value_changed(move |_| {
            let Some(v) = debil.upgrade() else {
                return;
            };
            let pintando = v
                .controles
                .borrow()
                .as_ref()
                .is_none_or(|c| c.pintando.get());
            if !pintando {
                v.programar_envio(|c| &c.espera_apagado, Ventana::enviar_apagado);
            }
        });

        // Luces (FR-21), con el aviso de que vuelven con el aspecto de G HUB (RULE-07).
        let luces = gtk::Switch::new();
        luces.set_valign(gtk::Align::Center);
        let estado_luces = etiqueta_de_estado();
        caja.append(&fila_de_ajuste(
            t(Texto::Luces),
            &luces,
            &luces,
            &estado_luces,
        ));
        let nota_luces = gtk::Label::new(Some(t(Texto::NotaDeLuces)));
        nota_luces.add_css_class("dim-label");
        nota_luces.set_xalign(0.0);
        caja.append(&nota_luces);

        // Avisos de voz (FR-22).
        let voz = gtk::Switch::new();
        voz.set_valign(gtk::Align::Center);
        let estado_voz = etiqueta_de_estado();
        caja.append(&fila_de_ajuste(
            t(Texto::AvisosDeVoz),
            &voz,
            &voz,
            &estado_voz,
        ));

        // Aplicación: el idioma de la interfaz, cada uno escrito en su lengua (FT-07).
        caja.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        caja.append(&titulo_de_seccion(t(Texto::Aplicacion)));
        let nombres: Vec<&str> = Idioma::TODOS.iter().map(|i| i.nombre()).collect();
        let idioma_elegido = gtk::DropDown::from_strings(&nombres);
        let posicion = Idioma::TODOS
            .iter()
            .position(|i| *i == idioma::actual())
            .and_then(|i| u32::try_from(i).ok())
            .unwrap_or(0);
        idioma_elegido.set_selected(posicion);
        let debil = Rc::downgrade(self);
        idioma_elegido.connect_selected_notify(move |desplegable| {
            let elegido = usize::try_from(desplegable.selected())
                .ok()
                .and_then(|i| Idioma::TODOS.get(i).copied());
            if let (Some(v), Some(elegido)) = (debil.upgrade(), elegido)
                && elegido != idioma::actual()
            {
                v.enviar(Orden::CambiarIdioma(elegido));
            }
        });
        caja.append(&fila_de_ajuste(
            t(Texto::IdiomaDeLaInterfaz),
            &idioma_elegido,
            &idioma_elegido,
            &etiqueta_de_estado(),
        ));

        for (interruptor, ajuste) in [
            (&luces, Setting::Lights as fn(bool) -> Setting),
            (&voz, Setting::VoicePrompts),
            (&led, Setting::MicMuteLed),
        ] {
            let debil = Rc::downgrade(self);
            interruptor.connect_active_notify(move |interruptor| {
                if let Some(v) = debil.upgrade() {
                    v.al_cambiar_interruptor(ajuste(interruptor.is_active()));
                }
            });
        }

        let debil = Rc::downgrade(self);
        eq.connect_selected_notify(move |desplegable| {
            if let Some(v) = debil.upgrade() {
                v.al_elegir(desplegable.selected());
            }
        });
        let debil = Rc::downgrade(self);
        guardar.connect_clicked(move |_| {
            if let Some(v) = debil.upgrade() {
                v.guardar_curva();
            }
        });

        // Barra de título con el menú de perfiles a la izquierda (FR-31).
        let barra = gtk::HeaderBar::new();
        let (menu_perfil, lista_perfiles) = self.menu_de_perfiles();
        barra.pack_start(&menu_perfil);
        // En el centro, el nombre y, debajo, el estado de los auriculares, con las clases del tema.
        let titulo = gtk::Box::new(gtk::Orientation::Vertical, 0);
        titulo.set_valign(gtk::Align::Center);
        let nombre = gtk::Label::new(Some("G522 Control"));
        nombre.add_css_class("title");
        let subtitulo = gtk::Label::new(None);
        subtitulo.add_css_class("subtitle");
        titulo.append(&nombre);
        titulo.append(&subtitulo);
        barra.set_title_widget(Some(&titulo));
        ventana.set_titlebar(Some(&barra));
        // El aviso de headsetcontrol, si hace falta, va encima de los ajustes y no se desactiva
        // con ellos (US-01).
        let aviso = gtk::Label::new(None);
        aviso.add_css_class("error");
        aviso.set_wrap(true);
        aviso.set_xalign(0.0);
        aviso.set_selectable(true);
        aviso.set_margin_top(14);
        aviso.set_margin_start(18);
        aviso.set_margin_end(18);
        aviso.set_visible(false);
        let raiz = gtk::Box::new(gtk::Orientation::Vertical, 0);
        raiz.append(&aviso);
        raiz.append(&caja);
        ventana.set_child(Some(&raiz));
        Controles {
            aviso,
            contenido: caja,
            ventana,
            menu_perfil,
            lista_perfiles,
            subtitulo,
            eq,
            opciones: RefCell::default(),
            estado_eq,
            menu_curva,
            escalas,
            valores,
            pintando: Cell::new(false),
            bandas: Deslizador::default(),
            modo_bandas,
            modo_parametrico,
            pila,
            editor,
            sidetone,
            estado_sidetone,
            arrastre_sidetone: Deslizador::default(),
            led,
            estado_led,
            apagado,
            estado_apagado,
            espera_apagado: Deslizador::default(),
            luces,
            estado_luces,
            voz,
            estado_voz,
        }
    }

    /// El menú para renombrar o borrar la curva propia elegida, con el icono del tema.
    fn menu_de_curva(self: &Rc<Self>) -> gtk::MenuButton {
        let caja = gtk::Box::new(gtk::Orientation::Vertical, 2);
        let popover = gtk::Popover::new();
        for (texto, accion) in [
            (
                Texto::RenombrarCurvaMenu,
                Ventana::renombrar_curva as fn(&Rc<Ventana>),
            ),
            (Texto::BorrarCurvaMenu, Ventana::borrar_curva),
        ] {
            let boton = gtk::Button::with_label(t(texto));
            boton.add_css_class("flat");
            if let Some(l) = boton.child().and_downcast::<gtk::Label>() {
                l.set_xalign(0.0);
            }
            let (debil, p) = (Rc::downgrade(self), popover.clone());
            boton.connect_clicked(move |_| {
                p.popdown();
                if let Some(v) = debil.upgrade() {
                    accion(&v);
                }
            });
            caja.append(&boton);
        }
        popover.set_child(Some(&caja));
        let menu = gtk::MenuButton::new();
        menu.set_icon_name("view-more-symbolic");
        menu.set_popover(Some(&popover));
        menu.set_tooltip_text(Some(t(Texto::MenuDeLaCurva)));
        menu.update_property(&[gtk::accessible::Property::Label(t(Texto::MenuDeLaCurva))]);
        menu.set_sensitive(false);
        menu
    }

    /// Vigila un control que se arrastra: `al_mover` refleja el valor mientras cambia, y `enviar`
    /// lo manda al soltar el ratón o tras una pausa con el teclado o la rueda (RULE-06).
    fn vigilar(
        self: &Rc<Self>,
        escala: &gtk::Scale,
        cual: CualDeslizador,
        al_mover: impl Fn(&Controles, f64) + 'static,
        enviar: Enviar,
    ) {
        let debil = Rc::downgrade(self);
        escala.connect_value_changed(move |escala| {
            let Some(v) = debil.upgrade() else {
                return;
            };
            let arrastrando = {
                let controles = v.controles.borrow();
                let Some(c) = controles.as_ref() else {
                    return;
                };
                if c.pintando.get() {
                    return;
                }
                al_mover(c, escala.value());
                cual(c).arrastrando.get()
            };
            if !arrastrando {
                v.programar_envio(cual, enviar);
            }
        });

        let raton = gtk::EventControllerLegacy::new();
        raton.set_propagation_phase(gtk::PropagationPhase::Capture);
        let debil: Weak<Ventana> = Rc::downgrade(self);
        raton.connect_event(move |_, evento| {
            if let Some(v) = debil.upgrade() {
                match evento.event_type() {
                    gdk::EventType::ButtonPress | gdk::EventType::TouchBegin => {
                        if let Some(c) = v.controles.borrow().as_ref() {
                            let deslizador = cual(c);
                            deslizador.arrastrando.set(true);
                            deslizador.cancelar_pausa();
                        }
                    }
                    gdk::EventType::ButtonRelease
                    | gdk::EventType::TouchEnd
                    | gdk::EventType::TouchCancel => {
                        if let Some(c) = v.controles.borrow().as_ref() {
                            cual(c).arrastrando.set(false);
                        }
                        enviar(&v);
                    }
                    _ => {}
                }
            }
            glib::Propagation::Proceed
        });
        escala.add_controller(raton);
    }
}

/// Comprueba un nombre de curva con las curvas que conoce la ventana.
fn validar_nombre(
    ventana: &Weak<Ventana>,
    nombre: &str,
    actual: Option<&str>,
) -> Result<String, String> {
    let Some(v) = ventana.upgrade() else {
        return Err(t(Texto::VentanaCerrada).into());
    };
    let ajustes = v.ajustes.borrow();
    ajustes
        .curvas()
        .validar(nombre, actual)
        .map_err(|e| e.texto(idioma::actual()).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn con_headsetcontrol_compatible_no_hay_aviso_y_los_controles_quedan_activos() {
        let compat = Compatibility::Ready {
            version: "4.4.0".into(),
            api_version: "1.10".into(),
        };
        assert_eq!(
            aviso_de_compatibilidad(&compat, Idioma::Espanol),
            (None, true)
        );
    }

    #[test]
    fn sin_headsetcontrol_se_explica_como_instalarlo_y_los_controles_se_desactivan() {
        let (aviso, activos) =
            aviso_de_compatibilidad(&Compatibility::NotInstalled, Idioma::Ingles);
        let aviso = aviso.expect("hay aviso");
        assert!(aviso.contains("ppa:sapd/headsetcontrol"), "{aviso}");
        assert!(aviso.starts_with("headsetcontrol was not found"), "{aviso}");
        assert!(!activos);
    }

    #[test]
    fn con_una_version_incompatible_se_avisa_y_los_controles_se_desactivan() {
        let compat = Compatibility::Incompatible {
            api_version: "2.0".into(),
        };
        let (aviso, activos) = aviso_de_compatibilidad(&compat, Idioma::Espanol);
        assert!(aviso.is_some_and(|a| a.contains("2.0")));
        assert!(!activos);
    }

    #[test]
    fn se_marca_la_fila_de_la_opcion_elegida() {
        assert_eq!(fila_elegida(Some(3)), 3);
    }

    #[test]
    fn sin_opcion_elegida_no_se_marca_ninguna_fila() {
        assert_eq!(fila_elegida(None), gtk::INVALID_LIST_POSITION);
    }

    #[test]
    fn los_db_se_escriben_con_signo_y_la_coma_o_el_punto_del_idioma() {
        idioma::poner(Idioma::Espanol);
        assert_eq!(texto_db(3.5), "+3,5");
        assert_eq!(texto_db(-0.0), "+0,0");
        idioma::poner(Idioma::Ingles);
        assert_eq!(texto_db(-1.0), "−1.0");
        idioma::poner(Idioma::Espanol);
    }
}
