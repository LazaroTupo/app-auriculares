//! Dibuja el estado de la batería dentro del icono de la bandeja. StatusNotifierItem no admite
//! texto junto al icono, así que el porcentaje va dentro, escrito con cairo (la biblioteca de dibujo
//! de GTK) con la fuente del sistema y bordes suavizados (ADR-0003, NFR-14).

use g522_core::battery::TrayView;
use gtk::cairo;

/// Tamaños que se ofrecen; el panel elige el que mejor le encaja.
pub const LADOS: [i32; 3] = [22, 32, 48];

/// Colores RGBA de 0 a 1.
type Rgba = (f64, f64, f64, f64);
/// Fondo normal: gris muy oscuro y translúcido, sin borde.
const FONDO: Rgba = (0.13, 0.13, 0.13, 0.55);
/// Cargando: verde translúcido (FR-10).
const FONDO_CARGA: Rgba = (0.16, 0.56, 0.26, 0.55);
const TEXTO: Rgba = (1.0, 1.0, 1.0, 1.0);
/// Desconectados: raya gris en lugar de un porcentaje (FR-11, RULE-05).
const RAYA: Rgba = (0.72, 0.72, 0.72, 1.0);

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

/// Un icono cuadrado de `lado` píxeles en ARGB32, en el orden de bytes de red que pide ksni,
/// con el número escrito en la familia `fuente`.
pub fn dibujar(vista: &TrayView, lado: i32, fuente: &str) -> ksni::Icon {
    let lado = lado.max(1);
    let datos = pintar(vista, lado, fuente).unwrap_or_else(|| vec![0; (lado * lado * 4) as usize]);
    ksni::Icon {
        width: lado,
        height: lado,
        data: datos,
    }
}

fn pintar(vista: &TrayView, lado: i32, fuente: &str) -> Option<Vec<u8>> {
    let mut superficie = cairo::ImageSurface::create(cairo::Format::ARgb32, lado, lado).ok()?;
    {
        let cr = cairo::Context::new(&superficie).ok()?;
        let n = f64::from(lado);
        rectangulo_redondeado(&cr, 0.5, n - 1.0, n * 0.22);
        color(&cr, if vista.charging { FONDO_CARGA } else { FONDO });
        cr.fill().ok()?;
        match vista.level {
            Some(nivel) => numero(&cr, &nivel.to_string(), n, fuente)?,
            None => {
                color(&cr, RAYA);
                cr.set_line_cap(cairo::LineCap::Round);
                cr.set_line_width(n / 9.0);
                cr.move_to(n * 0.3, n / 2.0);
                cr.line_to(n * 0.7, n / 2.0);
                cr.stroke().ok()?;
            }
        }
    }
    superficie.flush();
    let fila = superficie.stride() as usize;
    let datos = superficie.data().ok()?;
    let lado = lado as usize;
    let mut argb = Vec::with_capacity(lado * lado * 4);
    for y in 0..lado {
        for x in 0..lado {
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

/// Un cuadrado de lado `l` desde (`m`, `m`), con las esquinas de radio `r`.
fn rectangulo_redondeado(cr: &cairo::Context, m: f64, l: f64, r: f64) {
    use std::f64::consts::{FRAC_PI_2, PI};
    cr.new_sub_path();
    cr.arc(m + l - r, m + r, r, -FRAC_PI_2, 0.0);
    cr.arc(m + l - r, m + l - r, r, 0.0, FRAC_PI_2);
    cr.arc(m + r, m + l - r, r, FRAC_PI_2, PI);
    cr.arc(m + r, m + r, r, PI, 3.0 * FRAC_PI_2);
    cr.close_path();
}

/// El número en blanco y en negrita (como el texto del panel en Mint-Y), centrado, y como mucho
/// al 80 % del ancho del icono.
fn numero(cr: &cairo::Context, texto: &str, n: f64, fuente: &str) -> Option<()> {
    cr.select_font_face(fuente, cairo::FontSlant::Normal, cairo::FontWeight::Bold);
    cr.set_font_size(n * 0.62);
    let medida = cr.text_extents(texto).ok()?;
    let ancho_max = n * 0.8;
    if medida.width() > ancho_max {
        cr.set_font_size(n * 0.62 * ancho_max / medida.width());
    }
    let medida = cr.text_extents(texto).ok()?;
    cr.move_to(
        (n - medida.width()) / 2.0 - medida.x_bearing(),
        (n - medida.height()) / 2.0 - medida.y_bearing(),
    );
    color(cr, TEXTO);
    cr.show_text(texto).ok()?;
    Some(())
}

/// El icono en todos los tamaños de [`LADOS`].
pub fn iconos(vista: &TrayView, fuente: &str) -> Vec<ksni::Icon> {
    LADOS
        .iter()
        .map(|&lado| dibujar(vista, lado, fuente))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vista(level: Option<u8>, charging: bool) -> TrayView {
        TrayView { level, charging }
    }

    /// Dibuja con la fuente de este escritorio (Ubuntu).
    fn dib(v: &TrayView, lado: i32) -> ksni::Icon {
        dibujar(v, lado, "Ubuntu")
    }

    #[test]
    fn la_familia_sale_del_nombre_de_fuente_de_gtk() {
        assert_eq!(familia_de_fuente("Ubuntu 10"), "Ubuntu");
        assert_eq!(familia_de_fuente("Noto Sans Bold 9"), "Noto Sans");
        assert_eq!(familia_de_fuente("DejaVu Sans"), "DejaVu Sans");
        assert_eq!(familia_de_fuente(""), "Sans");
    }

    #[test]
    fn no_hay_borde_el_fondo_llega_hasta_el_filo() {
        // Junto al filo izquierdo, a media altura: el mismo gris oscuro que el resto del fondo.
        let icono = dib(&vista(Some(64), false), 32);
        let [a1, r1, ..] = pixel(&icono, 1, 16);
        let [a2, r2, ..] = pixel(&icono, 4, 16);
        assert!(
            a1.abs_diff(a2) <= 8 && r1.abs_diff(r2) <= 8,
            "{a1}/{r1} frente a {a2}/{r2}"
        );
    }

    /// (A, R, G, B) del píxel.
    fn pixel(icono: &ksni::Icon, x: i32, y: i32) -> [u8; 4] {
        let i = ((y * icono.width + x) * 4) as usize;
        icono.data[i..i + 4].try_into().unwrap()
    }

    /// Píxeles casi blancos y opacos: los del número.
    fn blancos(icono: &ksni::Icon) -> usize {
        icono
            .data
            .chunks(4)
            .filter(|p| p[0] > 200 && p[1] > 200 && p[2] > 200 && p[3] > 200)
            .count()
    }

    #[test]
    fn cada_icono_tiene_el_tamano_pedido() {
        for icono in iconos(&vista(Some(64), false), "Ubuntu") {
            assert_eq!(icono.width, icono.height);
            assert_eq!(icono.data.len(), (icono.width * icono.height * 4) as usize);
        }
    }

    #[test]
    fn las_esquinas_son_redondeadas_y_transparentes() {
        let icono = dib(&vista(Some(64), false), 22);
        assert_eq!(pixel(&icono, 0, 0)[0], 0);
        assert_eq!(pixel(&icono, 21, 21)[0], 0);
    }

    #[test]
    fn el_fondo_es_translucido() {
        // Cerca del borde izquierdo, a media altura: dentro del fondo y lejos del número.
        let [a, ..] = pixel(&dib(&vista(Some(64), false), 32), 3, 16);
        assert!((110..=170).contains(&a), "alfa {a}");
    }

    #[test]
    fn cargando_el_fondo_es_verde() {
        let [_, r, g, b] = pixel(&dib(&vista(Some(50), true), 32), 3, 16);
        assert!(g > r && g > b, "({r}, {g}, {b})");
    }

    #[test]
    fn con_nivel_se_ve_el_numero_en_blanco() {
        assert!(blancos(&dib(&vista(Some(64), false), 22)) > 20);
    }

    #[test]
    fn el_100_cabe_sin_tocar_los_bordes() {
        let icono = dib(&vista(Some(100), false), 22);
        assert!(blancos(&icono) > 10);
        for y in 0..22 {
            for x in [0, 21] {
                let [a, r, ..] = pixel(&icono, x, y);
                assert!(
                    !(a > 200 && r > 200),
                    "el número toca el borde en ({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn desconectados_se_dibuja_una_raya_sin_numero() {
        let icono = dib(&vista(None, false), 22);
        assert_eq!(blancos(&icono), 0);
        let [a, r, g, b] = pixel(&icono, 11, 11);
        assert!(
            a > 200 && (150..230).contains(&r) && r == g && g == b,
            "{a} {r} {g} {b}"
        );
    }

    #[test]
    fn a_mas_tamano_los_numeros_son_mas_grandes() {
        let v = vista(Some(64), false);
        assert!(blancos(&dib(&v, 48)) > blancos(&dib(&v, 22)));
    }

    /// Vista previa para revisar a ojo la legibilidad (NFR-14): escribe un `.pam` por estado y
    /// tamaño en `target/iconos/`. `cargo test -p g522-control -- --ignored vista_previa`.
    #[test]
    #[ignore = "genera imágenes para revisarlas a mano"]
    fn vista_previa_de_iconos() {
        let carpeta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/iconos");
        std::fs::create_dir_all(&carpeta).unwrap();
        let vistas = [1, 5, 9, 10, 19, 20, 50, 64, 99, 100]
            .map(|n| (format!("{n:03}"), vista(Some(n), false)))
            .into_iter()
            .chain([
                ("carga".to_string(), vista(Some(64), true)),
                ("desconectado".to_string(), vista(None, false)),
            ]);
        for (nombre, v) in vistas {
            for lado in LADOS {
                let icono = dib(&v, lado);
                let mut pam = format!(
                    "P7\nWIDTH {lado}\nHEIGHT {lado}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n"
                )
                .into_bytes();
                for argb in icono.data.chunks(4) {
                    pam.extend_from_slice(&[argb[1], argb[2], argb[3], argb[0]]);
                }
                std::fs::write(carpeta.join(format!("{nombre}-{lado}.pam")), pam).unwrap();
            }
        }
    }
}
