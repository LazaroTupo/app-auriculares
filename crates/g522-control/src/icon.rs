//! Dibuja el estado de la batería en el icono de la bandeja: unos auriculares minimalistas a la
//! izquierda y el porcentaje a la derecha ("47%"), para que se entienda que el número es de los
//! auriculares. StatusNotifierItem no admite texto junto al icono, así que todo va dentro de la
//! imagen, dibujada con cairo (la biblioteca de dibujo de GTK) en la fuente del panel (ADR-0003,
//! NFR-14).

use std::f64::consts::{FRAC_PI_2, PI};

use g522_core::battery::TrayView;
use gtk::cairo;

/// Altos que se ofrecen; el panel elige el que mejor le encaja.
pub const ALTOS: [i32; 3] = [22, 32, 48];

// ── Medidas, para retocar a mano. Todas son fracciones del alto del icono. ──────────────────
/// Ancho del icono: alto × este factor. Fijo, para que el panel no salte al cambiar el nivel.
const FACTOR_ANCHO: f64 = 2.7;
/// Lado del cuadrado de los auriculares.
const TAMANO_AURICULARES: f64 = 0.66;
/// Espacio entre los auriculares y el texto.
const SEPARACION: f64 = 0.12;
/// Alto de la letra del porcentaje.
const TAMANO_TEXTO: f64 = 0.62;
/// Margen mínimo a cada lado; si el texto no cabe, se reduce.
const MARGEN_MINIMO: f64 = 0.12;
/// Radio de las esquinas redondeadas del fondo.
const RADIO_ESQUINAS: f64 = 0.22;

// ── Colores RGBA de 0 a 1; el cuarto valor es la opacidad. ──────────────────────────────────
type Rgba = (f64, f64, f64, f64);
/// Fondo normal: gris muy oscuro y translúcido, sin borde.
const FONDO: Rgba = (0.13, 0.13, 0.13, 0.55);
/// Cargando: verde translúcido (FR-10).
const FONDO_CARGA: Rgba = (0.16, 0.56, 0.26, 0.55);
const TINTA: Rgba = (1.0, 1.0, 1.0, 1.0);
/// Desconectados: auriculares y raya en gris, sin porcentaje (FR-11, RULE-05).
const TINTA_APAGADA: Rgba = (0.72, 0.72, 0.72, 1.0);

/// El ancho del icono para un alto: fijo, pensado para que quepa "100%".
pub fn ancho(alto: i32) -> i32 {
    (f64::from(alto) * FACTOR_ANCHO).round() as i32
}

/// El texto del icono: "47%", o una raya si no hay conexión.
pub fn texto_de(vista: &TrayView) -> String {
    match vista.level {
        Some(nivel) => format!("{nivel}%"),
        None => "—".into(),
    }
}

/// La familia de una fuente de GTK ("Ubuntu 10", "Noto Sans Bold 9"), sin tamaño ni estilo.
pub fn familia_de_fuente(nombre: &str) -> String {
    const ESTILOS: [&str; 8] = [
        "Bold", "Italic", "Oblique", "Regular", "Medium", "Light", "Semibold", "Thin",
    ];
    let mut palabras: Vec<&str> = nombre.split_whitespace().collect();
    if palabras.last().is_some_and(|p| p.parse::<f64>().is_ok()) {
        palabras.pop();
    }
    while palabras.last().is_some_and(|p| ESTILOS.contains(p)) {
        palabras.pop();
    }
    if palabras.is_empty() {
        "Sans".into()
    } else {
        palabras.join(" ")
    }
}

/// El icono de `alto` píxeles (y [`ancho`]) en ARGB32, en el orden de bytes de red que pide ksni,
/// con el texto en la familia `fuente`.
pub fn dibujar(vista: &TrayView, alto: i32, fuente: &str) -> ksni::Icon {
    let alto = alto.max(1);
    let ancho = ancho(alto);
    let datos =
        pintar(vista, ancho, alto, fuente).unwrap_or_else(|| vec![0; (ancho * alto * 4) as usize]);
    ksni::Icon {
        width: ancho,
        height: alto,
        data: datos,
    }
}

fn pintar(vista: &TrayView, ancho: i32, alto: i32, fuente: &str) -> Option<Vec<u8>> {
    let mut superficie = cairo::ImageSurface::create(cairo::Format::ARgb32, ancho, alto).ok()?;
    {
        let cr = cairo::Context::new(&superficie).ok()?;
        let (w, h) = (f64::from(ancho), f64::from(alto));
        rectangulo_redondeado(&cr, 0.5, 0.5, w - 1.0, h - 1.0, h * RADIO_ESQUINAS);
        color(&cr, if vista.charging { FONDO_CARGA } else { FONDO });
        cr.fill().ok()?;
        let tinta = if vista.level.is_some() {
            TINTA
        } else {
            TINTA_APAGADA
        };
        // Se mide lo que ocupan de verdad los auriculares y el texto, y el conjunto se centra:
        // así el sobrante es el mismo a los dos lados con cualquier nivel.
        let cascos = Auriculares::para(h);
        let texto = texto_de(vista);
        cr.select_font_face(fuente, cairo::FontSlant::Normal, cairo::FontWeight::Bold);
        cr.set_font_size(h * TAMANO_TEXTO);
        let mut medida = cr.text_extents(&texto).ok()?;
        let cabe = w - 2.0 * h * MARGEN_MINIMO - cascos.ancho - h * SEPARACION;
        if medida.width() > cabe {
            cr.set_font_size(h * TAMANO_TEXTO * cabe / medida.width());
            medida = cr.text_extents(&texto).ok()?;
        }
        let total = cascos.ancho + h * SEPARACION + medida.width();
        let inicio = (w - total) / 2.0;
        color(&cr, tinta);
        cascos.dibujar(&cr, inicio, h)?;
        cr.move_to(
            inicio + cascos.ancho + h * SEPARACION - medida.x_bearing(),
            (h - medida.height()) / 2.0 - medida.y_bearing(),
        );
        cr.show_text(&texto).ok()?;
    }
    superficie.flush();
    let fila = superficie.stride() as usize;
    let datos = superficie.data().ok()?;
    let (ancho, alto) = (ancho as usize, alto as usize);
    let mut argb = Vec::with_capacity(ancho * alto * 4);
    for y in 0..alto {
        for x in 0..ancho {
            let i = y * fila + x * 4;
            // cairo guarda ARGB premultiplicado en el orden de bytes del procesador.
            let p = u32::from_ne_bytes(datos[i..i + 4].try_into().ok()?);
            let a = (p >> 24) as u8;
            let sin_premultiplicar = |c: u32| {
                if a == 0 {
                    0
                } else {
                    ((c & 0xff) * 255 / u32::from(a)).min(255) as u8
                }
            };
            argb.extend_from_slice(&[
                a,
                sin_premultiplicar(p >> 16),
                sin_premultiplicar(p >> 8),
                sin_premultiplicar(p),
            ]);
        }
    }
    Some(argb)
}

fn color(cr: &cairo::Context, (r, g, b, a): Rgba) {
    cr.set_source_rgba(r, g, b, a);
}

fn rectangulo_redondeado(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -FRAC_PI_2, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, FRAC_PI_2);
    cr.arc(x + r, y + h - r, r, FRAC_PI_2, PI);
    cr.arc(x + r, y + r, r, PI, 3.0 * FRAC_PI_2);
    cr.close_path();
}

/// Unos auriculares minimalistas: una diadema en arco y dos almohadillas redondeadas.
struct Auriculares {
    /// Lado del cuadrado que los contiene.
    lado: f64,
    /// Radio de la diadema.
    radio: f64,
    grosor: f64,
    ancho_almohadilla: f64,
    /// Lo que ocupan de verdad, de almohadilla a almohadilla.
    ancho: f64,
}

impl Auriculares {
    fn para(h: f64) -> Self {
        let lado = h * TAMANO_AURICULARES;
        let grosor = (h / 11.0).max(1.4);
        let (radio, ancho_almohadilla) = (lado * 0.40, grosor * 2.3);
        Self {
            lado,
            radio,
            grosor,
            ancho_almohadilla,
            ancho: 2.0 * radio + ancho_almohadilla,
        }
    }

    /// Los dibuja empezando en `x` (el borde izquierdo de la almohadilla izquierda), centrados
    /// en vertical, con el color ya elegido en `cr`.
    fn dibujar(&self, cr: &cairo::Context, x: f64, h: f64) -> Option<()> {
        let y0 = (h - self.lado) / 2.0;
        let cx = x + self.ancho / 2.0;
        let cy = y0 + self.lado * 0.55;
        cr.set_line_width(self.grosor);
        cr.set_line_cap(cairo::LineCap::Round);
        cr.new_sub_path();
        cr.arc(cx, cy, self.radio, PI, 2.0 * PI);
        cr.stroke().ok()?;
        let (aw, ah) = (self.ancho_almohadilla, self.lado * 0.42);
        let ay = cy - ah * 0.15;
        for centro in [cx - self.radio, cx + self.radio] {
            rectangulo_redondeado(cr, centro - aw / 2.0, ay, aw, ah, aw * 0.4);
            cr.fill().ok()?;
        }
        Some(())
    }
}

/// El icono en todos los altos de [`ALTOS`].
pub fn iconos(vista: &TrayView, fuente: &str) -> Vec<ksni::Icon> {
    ALTOS
        .iter()
        .map(|&alto| dibujar(vista, alto, fuente))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vista(level: Option<u8>, charging: bool) -> TrayView {
        TrayView { level, charging }
    }

    /// Dibuja con la fuente de este escritorio (Ubuntu).
    fn dib(v: &TrayView, alto: i32) -> ksni::Icon {
        dibujar(v, alto, "Ubuntu")
    }

    /// (A, R, G, B) del píxel.
    fn pixel(icono: &ksni::Icon, x: i32, y: i32) -> [u8; 4] {
        let i = ((y * icono.width + x) * 4) as usize;
        icono.data[i..i + 4].try_into().unwrap()
    }

    fn es_blanco(p: [u8; 4]) -> bool {
        p.iter().all(|&c| c > 200)
    }

    /// Píxeles casi blancos y opacos entre las columnas `desde` y `hasta`.
    fn blancos_entre(icono: &ksni::Icon, desde: i32, hasta: i32) -> usize {
        (0..icono.height)
            .flat_map(|y| (desde..hasta).map(move |x| (x, y)))
            .filter(|&(x, y)| es_blanco(pixel(icono, x, y)))
            .count()
    }

    fn blancos(icono: &ksni::Icon) -> usize {
        blancos_entre(icono, 0, icono.width)
    }

    #[test]
    fn la_familia_sale_del_nombre_de_fuente_de_gtk() {
        assert_eq!(familia_de_fuente("Ubuntu 10"), "Ubuntu");
        assert_eq!(familia_de_fuente("Noto Sans Bold 9"), "Noto Sans");
        assert_eq!(familia_de_fuente("DejaVu Sans"), "DejaVu Sans");
        assert_eq!(familia_de_fuente(""), "Sans");
    }

    #[test]
    fn el_texto_es_el_porcentaje_con_su_simbolo() {
        assert_eq!(texto_de(&vista(Some(47), false)), "47%");
        assert_eq!(texto_de(&vista(Some(100), true)), "100%");
        assert_eq!(texto_de(&vista(None, false)), "—");
    }

    #[test]
    fn cada_icono_es_mas_ancho_que_alto() {
        for (icono, alto) in iconos(&vista(Some(47), false), "Ubuntu").iter().zip(ALTOS) {
            assert_eq!(icono.height, alto);
            assert_eq!(icono.width, ancho(alto));
            assert!(icono.width > 2 * icono.height);
            assert_eq!(icono.data.len(), (icono.width * icono.height * 4) as usize);
        }
    }

    #[test]
    fn el_ancho_no_cambia_con_el_nivel() {
        assert_eq!(
            dib(&vista(Some(5), false), 22).width,
            dib(&vista(Some(100), false), 22).width
        );
    }

    #[test]
    fn las_esquinas_son_redondeadas_y_transparentes() {
        let icono = dib(&vista(Some(47), false), 22);
        assert_eq!(pixel(&icono, 0, 0)[0], 0);
        assert_eq!(pixel(&icono, icono.width - 1, 21)[0], 0);
    }

    #[test]
    fn el_fondo_es_translucido_y_verde_al_cargar() {
        // Abajo, en el centro: dentro del fondo y por debajo del texto.
        let normal = dib(&vista(Some(47), false), 32);
        let [a, ..] = pixel(&normal, normal.width / 2, 29);
        assert!((110..=170).contains(&a), "alfa {a}");
        let carga = dib(&vista(Some(47), true), 32);
        let [_, r, g, b] = pixel(&carga, carga.width / 2, 29);
        assert!(g > r && g > b, "({r}, {g}, {b})");
    }

    #[test]
    fn los_auriculares_van_a_la_izquierda_y_el_numero_a_la_derecha() {
        let icono = dib(&vista(Some(47), false), 32);
        let corte = 32 * 85 / 100;
        assert!(
            blancos_entre(&icono, 0, corte) > 20,
            "faltan los auriculares"
        );
        assert!(
            blancos_entre(&icono, corte, icono.width) > 40,
            "falta el número"
        );
    }

    #[test]
    fn el_100_por_ciento_cabe_sin_tocar_los_bordes() {
        let icono = dib(&vista(Some(100), false), 22);
        assert!(blancos(&icono) > 20);
        for y in 0..22 {
            for x in [0, icono.width - 1] {
                assert!(
                    !es_blanco(pixel(&icono, x, y)),
                    "toca el borde en ({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn desconectados_todo_en_gris_y_sin_numero() {
        let icono = dib(&vista(None, false), 22);
        assert_eq!(blancos(&icono), 0);
        let grises = icono
            .data
            .chunks(4)
            .filter(|p| p[0] > 200 && (150..230).contains(&p[1]) && p[1] == p[2] && p[2] == p[3])
            .count();
        assert!(grises > 10, "{grises} píxeles grises");
    }

    /// Columnas vacías a la izquierda y a la derecha de lo dibujado (auriculares y texto). Cuenta
    /// como tinta todo lo visible, también los bordes suavizados (el fondo tiene el rojo en 33).
    fn margenes(icono: &ksni::Icon) -> (i32, i32) {
        let tinta_en = |x: i32| (0..icono.height).any(|y| pixel(icono, x, y)[1] > 100);
        let primera = (0..icono.width).find(|&x| tinta_en(x)).unwrap();
        let ultima = (0..icono.width).rev().find(|&x| tinta_en(x)).unwrap();
        (primera, icono.width - 1 - ultima)
    }

    #[test]
    fn el_sobrante_es_el_mismo_a_los_dos_lados() {
        for nivel in [5, 47, 100] {
            for alto in ALTOS {
                let (izquierda, derecha) = margenes(&dib(&vista(Some(nivel), false), alto));
                assert!(
                    izquierda.abs_diff(derecha) <= 1,
                    "{nivel}% a {alto} px: {izquierda} px a la izquierda y {derecha} a la derecha"
                );
            }
        }
    }

    #[test]
    fn a_mas_alto_todo_es_mas_grande() {
        let v = vista(Some(47), false);
        assert!(blancos(&dib(&v, 48)) > blancos(&dib(&v, 22)));
    }

    /// Vista previa para revisar a ojo la legibilidad (NFR-14): escribe un `.pam` por estado y
    /// alto en `target/iconos/`. `cargo test -p g522-control -- --ignored vista_previa`.
    #[test]
    #[ignore = "genera imágenes para revisarlas a mano"]
    fn vista_previa_de_iconos() {
        let carpeta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/iconos");
        std::fs::create_dir_all(&carpeta).unwrap();
        let vistas = [5, 19, 47, 100]
            .map(|n| (format!("{n:03}"), vista(Some(n), false)))
            .into_iter()
            .chain([
                ("carga".to_string(), vista(Some(47), true)),
                ("desconectado".to_string(), vista(None, false)),
            ]);
        for (nombre, v) in vistas {
            for alto in ALTOS {
                let icono = dib(&v, alto);
                let mut pam = format!(
                    "P7\nWIDTH {}\nHEIGHT {alto}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
                    icono.width
                )
                .into_bytes();
                for argb in icono.data.chunks(4) {
                    pam.extend_from_slice(&[argb[1], argb[2], argb[3], argb[0]]);
                }
                std::fs::write(carpeta.join(format!("{nombre}-{alto}.pam")), pam).unwrap();
            }
        }
    }
}
