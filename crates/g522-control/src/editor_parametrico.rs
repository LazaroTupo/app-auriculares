//! El editor del ecualizador paramétrico (FT-06): la gráfica de la curva con un punto por filtro
//! que se arrastra, la campana del filtro elegido, y los campos de frecuencia, ganancia y Q
//! (`docs/ui/style-guide.md`). Lo que se edita se envía al soltar o tras una pausa (RULE-06).

use std::cell::{Cell, RefCell};
use std::f64::consts::PI;
use std::rc::Rc;
use std::time::Duration;

use g522_core::parametrico::{
    FRECUENCIA_MAX, FRECUENCIA_MIN, Filtro, Parametrico, Q_MAX, Q_MIN, con_filtro, desde_bandas,
    respuesta_db,
};
use g522_core::textos::Texto;
use gtk::prelude::*;
use gtk::{cairo, gdk, glib};

use crate::idioma::{self, t};

/// Márgenes de la zona de la curva dentro de la gráfica: izquierda, derecha, arriba y abajo.
const MARGEN: (f64, f64, f64, f64) = (34.0, 12.0, 10.0, 20.0);
/// La gráfica va de −9 a +9 dB, para que se vea cuando los filtros vecinos suman más de 6.
const DB_VISIBLE: f64 = 9.0;
/// A cuántos píxeles de un punto se puede empezar a arrastrarlo.
const RADIO_DE_AGARRE: f64 = 14.0;

/// La posición horizontal de una frecuencia (escala logarítmica de 20 Hz a 20 kHz).
fn x_de(f: f64, ancho: f64) -> f64 {
    MARGEN.0 + (f / 20.0).log10() / 3.0 * ancho_util(ancho)
}

fn ancho_util(ancho: f64) -> f64 {
    ancho - MARGEN.0 - MARGEN.1
}

fn alto_util(alto: f64) -> f64 {
    alto - MARGEN.2 - MARGEN.3
}

/// La frecuencia en una posición horizontal.
fn f_de(x: f64, ancho: f64) -> f64 {
    20.0 * 10f64.powf((x - MARGEN.0) / ancho_util(ancho) * 3.0)
}

/// La posición vertical de una ganancia.
fn y_de(db: f64, alto: f64) -> f64 {
    MARGEN.2 + alto_util(alto) / 2.0 * (1.0 - db / DB_VISIBLE)
}

/// La ganancia en una posición vertical.
fn db_de(y: f64, alto: f64) -> f64 {
    DB_VISIBLE * (1.0 - (y - MARGEN.2) / (alto_util(alto) / 2.0))
}

/// La frecuencia redondeada a un paso cómodo al arrastrar: 1 Hz por debajo de 100, 5 Hz hasta
/// 1 kHz, 50 Hz hasta 10 kHz y 100 Hz por encima.
fn redondear_hz(f: f64) -> f64 {
    let paso = match f {
        f if f < 100.0 => 1.0,
        f if f < 1_000.0 => 5.0,
        f if f < 10_000.0 => 50.0,
        _ => 100.0,
    };
    (f / paso).round() * paso
}

/// El filtro cuyo punto está bajo (x, y), si hay alguno a menos de `RADIO_DE_AGARRE` píxeles. Si
/// hay varios, el más cercano.
fn punto_bajo(filtros: &[(u16, f32)], x: f64, y: f64, ancho: f64, alto: f64) -> Option<usize> {
    filtros
        .iter()
        .enumerate()
        .map(|(i, &(f, db))| {
            let dx = x_de(f64::from(f), ancho) - x;
            let dy = y_de(f64::from(db), alto) - y;
            (i, dx.hypot(dy))
        })
        .filter(|&(_, distancia)| distancia <= RADIO_DE_AGARRE)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// Tras escribir en un campo, cuánto se espera antes de enviar (RULE-06).
const PAUSA_CAMPOS: Duration = Duration::from_millis(350);

/// Lo que el editor recuerda mientras se usa.
struct Estado {
    /// Los filtros tal como se ven, con lo que el usuario esté cambiando.
    filtros: Cell<Parametrico>,
    elegido: Cell<usize>,
    /// El filtro agarrado al empezar a arrastrar, si se empezó sobre un punto.
    agarrado: Cell<Option<usize>>,
    /// El envío pendiente tras escribir en un campo.
    pausa: RefCell<Option<glib::SourceId>>,
    /// Mientras se pintan los filtros que llegan de fuera, los cambios no son del usuario.
    pintando: Cell<bool>,
    al_cambiar: Box<dyn Fn(Parametrico)>,
}

impl Estado {
    fn cancelar_pausa(&self) {
        if let Some(pausa) = self.pausa.borrow_mut().take() {
            pausa.remove();
        }
    }
}

/// Los campos del filtro elegido.
#[derive(Clone)]
struct Campos {
    filtro: gtk::DropDown,
    hz: gtk::SpinButton,
    db: gtk::SpinButton,
    q: gtk::SpinButton,
}

impl Campos {
    /// Muestra los valores del filtro elegido, sin que cuenten como cambios del usuario.
    fn mostrar(&self, estado: &Estado) {
        let i = estado.elegido.get();
        let filtro = estado.filtros.get()[i];
        estado.pintando.set(true);
        self.filtro.set_selected(i as u32);
        self.hz.set_value(f64::from(filtro.frecuencia));
        self.db.set_value(f64::from(filtro.ganancia));
        self.q.set_value(f64::from(filtro.q));
        estado.pintando.set(false);
    }
}

/// El editor del paramétrico: la gráfica, los campos y una nota.
pub struct EditorParametrico {
    raiz: gtk::Box,
    grafica: gtk::DrawingArea,
    campos: Campos,
    estado: Rc<Estado>,
}

impl EditorParametrico {
    /// `al_cambiar` recibe los filtros cuando hay que enviarlos: al soltar un punto o tras una
    /// pausa escribiendo en un campo.
    pub fn new(al_cambiar: impl Fn(Parametrico) + 'static) -> Self {
        let estado = Rc::new(Estado {
            filtros: Cell::new(desde_bandas([0.0; 10])),
            elegido: Cell::new(0),
            agarrado: Cell::new(None),
            pausa: RefCell::default(),
            pintando: Cell::new(false),
            al_cambiar: Box::new(al_cambiar),
        });

        let grafica = gtk::DrawingArea::new();
        grafica.set_content_height(190);
        grafica.set_hexpand(true);
        grafica.update_property(&[gtk::accessible::Property::Label(t(
            Texto::CurvaDelParametrico,
        ))]);
        let e = estado.clone();
        grafica.set_draw_func(move |area, cr, ancho, alto| {
            dibujar(area, cr, f64::from(ancho), f64::from(alto), &e);
        });

        let numeros: Vec<String> = (1..=10).map(|n| n.to_string()).collect();
        let numeros: Vec<&str> = numeros.iter().map(String::as_str).collect();
        let campos = Campos {
            filtro: gtk::DropDown::from_strings(&numeros),
            hz: campo(
                f64::from(FRECUENCIA_MIN),
                f64::from(FRECUENCIA_MAX),
                1.0,
                0,
                t(Texto::FrecuenciaDelFiltro),
            ),
            db: campo(-6.0, 6.0, 0.5, 1, t(Texto::GananciaDelFiltro)),
            q: campo(
                f64::from(Q_MIN),
                f64::from(Q_MAX),
                0.1,
                1,
                t(Texto::QDelFiltro),
            ),
        };
        let fila = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let etiqueta = gtk::Label::with_mnemonic(t(Texto::Filtro));
        etiqueta.set_mnemonic_widget(Some(&campos.filtro));
        let hueco = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        hueco.set_width_request(10);
        fila.append(&etiqueta);
        fila.append(&campos.filtro);
        fila.append(&hueco);
        fila.append(&campos.hz);
        fila.append(&gtk::Label::new(Some("Hz")));
        fila.append(&campos.db);
        fila.append(&gtk::Label::new(Some("dB")));
        fila.append(&gtk::Label::new(Some("Q")));
        fila.append(&campos.q);
        let nota = gtk::Label::new(Some(t(Texto::NotaDelEditor)));
        nota.add_css_class("dim-label");
        nota.set_xalign(0.0);

        let raiz = gtk::Box::new(gtk::Orientation::Vertical, 8);
        raiz.append(&grafica);
        raiz.append(&fila);
        raiz.append(&nota);

        let editor = Self {
            raiz,
            grafica,
            campos,
            estado,
        };
        editor.conectar_arrastre();
        editor.conectar_campos();
        editor
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.raiz
    }

    /// El usuario está cambiando algo que todavía no se ha enviado.
    pub fn ocupado(&self) -> bool {
        self.estado.agarrado.get().is_some() || self.estado.pausa.borrow().is_some()
    }

    /// Muestra los filtros que tiene el ecualizador.
    pub fn mostrar(&self, filtros: Parametrico) {
        self.estado.filtros.set(filtros);
        self.campos.mostrar(&self.estado);
        self.grafica.queue_draw();
    }

    fn conectar_arrastre(&self) {
        let arrastre = gtk::GestureDrag::new();
        let (estado, grafica, campos) = (
            self.estado.clone(),
            self.grafica.clone(),
            self.campos.clone(),
        );
        arrastre.connect_drag_begin(move |_, x, y| {
            let puntos: Vec<(u16, f32)> = estado
                .filtros
                .get()
                .iter()
                .map(|f| (f.frecuencia, f.ganancia))
                .collect();
            let ancho = f64::from(grafica.width());
            let alto = f64::from(grafica.height());
            let agarrado = punto_bajo(&puntos, x, y, ancho, alto);
            estado.agarrado.set(agarrado);
            if let Some(i) = agarrado {
                estado.cancelar_pausa();
                estado.elegido.set(i);
                campos.mostrar(&estado);
                grafica.queue_draw();
            }
        });
        let (estado, grafica, campos) = (
            self.estado.clone(),
            self.grafica.clone(),
            self.campos.clone(),
        );
        arrastre.connect_drag_update(move |gesto, dx, dy| {
            let (Some(i), Some((x0, y0))) = (estado.agarrado.get(), gesto.start_point()) else {
                return;
            };
            let ancho = f64::from(grafica.width());
            let alto = f64::from(grafica.height());
            let filtros = estado.filtros.get();
            let frecuencia = redondear_hz(f_de(x0 + dx, ancho));
            let ganancia = db_de(y0 + dy, alto) as f32;
            estado
                .filtros
                .set(con_filtro(filtros, i, frecuencia, ganancia, filtros[i].q));
            campos.mostrar(&estado);
            grafica.queue_draw();
        });
        let estado = self.estado.clone();
        arrastre.connect_drag_end(move |_, _, _| {
            if estado.agarrado.take().is_some() {
                (estado.al_cambiar)(estado.filtros.get());
            }
        });
        self.grafica.add_controller(arrastre);
    }

    fn conectar_campos(&self) {
        let (estado, grafica, campos) = (
            self.estado.clone(),
            self.grafica.clone(),
            self.campos.clone(),
        );
        self.campos
            .filtro
            .connect_selected_notify(move |desplegable| {
                let fila = desplegable.selected() as usize;
                if estado.pintando.get() || fila >= 10 {
                    return;
                }
                estado.elegido.set(fila);
                campos.mostrar(&estado);
                grafica.queue_draw();
            });
        for campo in [&self.campos.hz, &self.campos.db, &self.campos.q] {
            let (estado, grafica, campos) = (
                self.estado.clone(),
                self.grafica.clone(),
                self.campos.clone(),
            );
            campo.connect_value_changed(move |_| {
                if estado.pintando.get() {
                    return;
                }
                let i = estado.elegido.get();
                estado.filtros.set(con_filtro(
                    estado.filtros.get(),
                    i,
                    campos.hz.value(),
                    campos.db.value() as f32,
                    campos.q.value() as f32,
                ));
                grafica.queue_draw();
                estado.cancelar_pausa();
                let e = estado.clone();
                let id = glib::timeout_add_local_once(PAUSA_CAMPOS, move || {
                    e.pausa.borrow_mut().take();
                    (e.al_cambiar)(e.filtros.get());
                });
                *estado.pausa.borrow_mut() = Some(id);
            });
        }
    }
}

/// Un número escrito con coma o con punto decimal.
fn leer_numero(texto: &str) -> Option<f64> {
    texto.trim().replace(',', ".").parse().ok()
}

/// Un campo numérico con nombre accesible (NFR-16).
fn campo(min: f64, max: f64, paso: f64, digitos: u32, nombre: &str) -> gtk::SpinButton {
    let campo = gtk::SpinButton::with_range(min, max, paso);
    campo.set_digits(digitos);
    campo.set_width_chars(5);
    // Con la coma o el punto del idioma elegido, no del sistema (RULE-24), y se acepta escribir
    // cualquiera de los dos.
    let decimales = digitos as usize;
    campo.connect_output(move |c| {
        c.set_text(&idioma::actual().numero(c.value(), decimales));
        glib::Propagation::Stop
    });
    campo.connect_input(|c| Some(leer_numero(&c.text()).ok_or(())));
    campo.update_property(&[gtk::accessible::Property::Label(nombre)]);
    campo
}

fn color(cr: &cairo::Context, c: &gdk::RGBA, alfa: f64) {
    cr.set_source_rgba(
        f64::from(c.red()),
        f64::from(c.green()),
        f64::from(c.blue()),
        f64::from(c.alpha()) * alfa,
    );
}

/// Dibuja la gráfica: rejilla, campana del filtro elegido, curva total y un punto por filtro,
/// con los colores del tema (`docs/ui/style-guide.md`).
#[allow(deprecated)] // StyleContext es la única forma de leer colores del tema en GTK 4.14.
fn dibujar(area: &gtk::DrawingArea, cr: &cairo::Context, ancho: f64, alto: f64, estado: &Estado) {
    let tinta = area.color();
    let estilo = area.style_context();
    let acento = estilo
        .lookup_color("theme_selected_bg_color")
        .unwrap_or(gdk::RGBA::new(0.12, 0.62, 0.87, 1.0));
    let fondo = estilo
        .lookup_color("theme_bg_color")
        .unwrap_or(gdk::RGBA::new(0.18, 0.18, 0.2, 1.0));
    let filtros = estado.filtros.get();
    let elegido = estado.elegido.get();
    let (izq, der, arriba, abajo) = MARGEN;
    let familia = gtk::Settings::default()
        .and_then(|s| s.gtk_font_name())
        .map_or_else(
            || "Sans".to_string(),
            |f| crate::icon::familia_de_fuente(&f),
        );
    cr.select_font_face(
        &familia,
        cairo::FontSlant::Normal,
        cairo::FontWeight::Normal,
    );
    if let Ok(mut opciones) = cairo::FontOptions::new() {
        opciones.set_antialias(cairo::Antialias::Gray);
        cr.set_font_options(&opciones);
    }

    // Rejilla y rótulos.
    cr.set_font_size(10.0);
    cr.set_line_width(1.0);
    for db in [-6.0, -3.0, 0.0, 3.0, 6.0] {
        let y = y_de(db, alto).round() + 0.5;
        color(cr, &tinta, if db == 0.0 { 0.35 } else { 0.12 });
        cr.move_to(izq, y);
        cr.line_to(ancho - der, y);
        let _ = cr.stroke();
        if db != -3.0 && db != 3.0 {
            color(cr, &tinta, 0.6);
            let texto = match db {
                d if d > 0.0 => format!("+{d:.0}"),
                d if d < 0.0 => format!("−{:.0}", -d),
                _ => "0".into(),
            };
            cr.move_to(4.0, y_de(db, alto) + 3.5);
            let _ = cr.show_text(&texto);
        }
    }
    for (f, rotulo) in [
        (20.0, "20"),
        (50.0, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (500.0, "500"),
        (1000.0, "1k"),
        (2000.0, "2k"),
        (5000.0, "5k"),
        (10000.0, "10k"),
        (20000.0, "20k"),
    ] {
        let x = x_de(f, ancho).round() + 0.5;
        color(cr, &tinta, 0.12);
        cr.move_to(x, arriba);
        cr.line_to(x, alto - abajo);
        let _ = cr.stroke();
        color(cr, &tinta, 0.6);
        let mitad = cr.text_extents(rotulo).map_or(0.0, |e| e.width() / 2.0);
        let pos = (x_de(f, ancho) - mitad).clamp(izq - 6.0, ancho - der - 2.0 * mitad);
        cr.move_to(pos, alto - 5.0);
        let _ = cr.show_text(rotulo);
    }

    // La campana del filtro elegido, en tenue, y encima la curva de todos juntos.
    let puntos = |lista: &[Filtro]| -> Vec<(f64, f64)> {
        (0..=240)
            .map(|i| {
                let f = 20.0 * 1000f64.powf(f64::from(i) / 240.0);
                let db = respuesta_db(f, lista).clamp(-DB_VISIBLE, DB_VISIBLE);
                (x_de(f, ancho), y_de(db, alto))
            })
            .collect()
    };
    let total = puntos(&filtros);
    let propia = puntos(&filtros[elegido..=elegido]);
    let area_bajo = |pts: &[(f64, f64)]| {
        cr.new_path();
        cr.move_to(izq, y_de(0.0, alto));
        for &(x, y) in pts {
            cr.line_to(x, y);
        }
        cr.line_to(ancho - der, y_de(0.0, alto));
        cr.close_path();
    };
    let linea = |pts: &[(f64, f64)]| {
        cr.new_path();
        cr.move_to(pts[0].0, pts[0].1);
        for &(x, y) in &pts[1..] {
            cr.line_to(x, y);
        }
    };
    area_bajo(&propia);
    color(cr, &tinta, 0.10);
    let _ = cr.fill();
    area_bajo(&total);
    color(cr, &acento, 0.18);
    let _ = cr.fill();
    linea(&propia);
    color(cr, &tinta, 0.55);
    cr.set_line_width(1.5);
    cr.set_dash(&[4.0, 3.0], 0.0);
    let _ = cr.stroke();
    cr.set_dash(&[], 0.0);
    linea(&total);
    color(cr, &acento, 1.0);
    cr.set_line_width(2.0);
    let _ = cr.stroke();

    // Un punto numerado por filtro; el elegido, relleno del acento.
    cr.set_font_size(9.5);
    for (i, filtro) in filtros.iter().enumerate() {
        let x = x_de(f64::from(filtro.frecuencia), ancho);
        let y = y_de(f64::from(filtro.ganancia), alto);
        cr.new_path();
        cr.arc(x, y, 8.0, 0.0, 2.0 * PI);
        color(cr, if i == elegido { &acento } else { &fondo }, 1.0);
        let _ = cr.fill_preserve();
        color(cr, &acento, 1.0);
        cr.set_line_width(1.5);
        let _ = cr.stroke();
        let numero = (i + 1).to_string();
        let (mw, mh) = cr
            .text_extents(&numero)
            .map_or((3.0, 3.5), |e| (e.width() / 2.0, e.height() / 2.0));
        color(cr, &tinta, 1.0);
        cr.move_to(x - mw - 0.5, y + mh);
        let _ = cr.show_text(&numero);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANCHO: f64 = 684.0;
    const ALTO: f64 = 190.0;

    #[test]
    fn la_escala_horizontal_es_logaritmica_de_20_hz_a_20_khz() {
        assert_eq!(x_de(20.0, ANCHO), MARGEN.0);
        assert_eq!(x_de(20_000.0, ANCHO), ANCHO - MARGEN.1);
        // 632 Hz está en el centro de la escala logarítmica (raíz de 20 × 20 000).
        let centro = (MARGEN.0 + ANCHO - MARGEN.1) / 2.0;
        assert!((x_de(632.46, ANCHO) - centro).abs() < 0.01);
    }

    #[test]
    fn de_posicion_a_frecuencia_y_vuelta() {
        for f in [20.0, 180.0, 1000.0, 12_345.0, 20_000.0] {
            assert!((f_de(x_de(f, ANCHO), ANCHO) - f).abs() < 0.01, "{f}");
        }
    }

    #[test]
    fn de_posicion_a_ganancia_y_vuelta() {
        assert_eq!(y_de(0.0, ALTO), (MARGEN.2 + ALTO - MARGEN.3) / 2.0);
        assert!(
            y_de(6.0, ALTO) < y_de(0.0, ALTO),
            "más ganancia, más arriba"
        );
        for db in [-9.0, -2.5, 0.0, 4.0, 9.0] {
            assert!((db_de(y_de(db, ALTO), ALTO) - db).abs() < 1e-9, "{db}");
        }
    }

    #[test]
    fn al_arrastrar_la_frecuencia_va_en_pasos_comodos() {
        assert_eq!(redondear_hz(57.4), 57.0);
        assert_eq!(redondear_hz(182.0), 180.0);
        assert_eq!(redondear_hz(2_524.0), 2_500.0);
        assert_eq!(redondear_hz(12_345.0), 12_300.0);
    }

    #[test]
    fn se_agarra_el_punto_mas_cercano_bajo_el_raton() {
        let filtros = [(100, 0.0), (1000, 3.0), (1100, 3.0)];
        let (x, y) = (x_de(1000.0, ANCHO), y_de(3.0, ALTO));
        assert_eq!(punto_bajo(&filtros, x + 2.0, y, ANCHO, ALTO), Some(1));
        assert_eq!(punto_bajo(&filtros, x, y + 40.0, ANCHO, ALTO), None);
    }
}
