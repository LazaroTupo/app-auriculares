//! Dibuja el porcentaje de batería dentro del icono de la bandeja. StatusNotifierItem no admite
//! texto junto al icono, así que los números van dentro, con una fuente de píxeles propia de 3×5
//! escalada al tamaño de cada icono (NFR-14).

use g522_core::battery::TrayView;

/// Tamaños que se ofrecen; el panel elige el que mejor le encaja.
pub const LADOS: [i32; 3] = [22, 32, 48];

/// Dígitos de 3×5 píxeles: cada fila es una máscara de 3 bits, el bit alto a la izquierda.
const DIGITOS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b001, 0b001, 0b001],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

/// Un icono cuadrado de `lado` píxeles en ARGB32, en el orden de bytes de red que pide ksni.
pub fn dibujar(vista: &TrayView, lado: i32) -> ksni::Icon {
    let n = lado.max(1) as usize;
    let mut lienzo = Lienzo {
        n,
        datos: vec![0; n * n * 4],
    };
    let margen = (n / 16).max(1);
    let (inicio, fin) = (margen, n - margen - 1);
    let fondo = if vista.charging { VERDE } else { FONDO };
    for y in inicio..=fin {
        for x in inicio..=fin {
            let esquina = (x == inicio || x == fin) && (y == inicio || y == fin);
            if !esquina {
                lienzo.pintar(x, y, fondo);
            }
        }
    }
    match vista.level {
        // Un píxel de aire a cada lado, y el número como mucho al 65 % del alto del icono.
        Some(nivel) => lienzo.numero(nivel, n - 2 * margen - 2, n * 65 / 100),
        // Desconectados: una raya horizontal en lugar de un porcentaje (FR-11, RULE-05).
        None => {
            let (ancho, alto) = (n / 2, (n / 11).max(1));
            let (x0, y0) = ((n - ancho) / 2, (n - alto) / 2);
            for y in y0..y0 + alto {
                for x in x0..x0 + ancho {
                    lienzo.pintar(x, y, APAGADA);
                }
            }
        }
    }
    ksni::Icon {
        width: lado,
        height: lado,
        data: lienzo.datos,
    }
}

/// ARGB: gris oscuro opaco, para que el número blanco se lea sobre cualquier panel.
const FONDO: [u8; 4] = [255, 48, 48, 48];
/// ARGB: verde oscuro mientras los auriculares se cargan (FR-10).
const VERDE: [u8; 4] = [255, 46, 125, 50];
const TINTA: [u8; 4] = [255, 255, 255, 255];
/// ARGB: gris claro para la raya de "desconectado" (FR-11).
const APAGADA: [u8; 4] = [255, 150, 150, 150];

struct Lienzo {
    n: usize,
    datos: Vec<u8>,
}

impl Lienzo {
    fn pintar(&mut self, x: usize, y: usize, color: [u8; 4]) {
        let i = (y * self.n + x) * 4;
        self.datos[i..i + 4].copy_from_slice(&color);
    }

    /// Escribe `nivel` centrado, a la mayor escala entera que quepa en `ancho_max` × `alto_max`.
    fn numero(&mut self, nivel: u8, ancho_max: usize, alto_max: usize) {
        let digitos: Vec<usize> = nivel
            .to_string()
            .bytes()
            .map(|b| (b - b'0') as usize)
            .collect();
        let ancho = digitos.len() * 4 - 1;
        let escala = (ancho_max / ancho).min(alto_max / 5).max(1);
        let x0 = (self.n.saturating_sub(ancho * escala)) / 2;
        let y0 = (self.n.saturating_sub(5 * escala)) / 2;
        for (i, &d) in digitos.iter().enumerate() {
            for (fila, mascara) in DIGITOS[d].iter().enumerate() {
                for columna in 0..3 {
                    if mascara >> (2 - columna) & 1 == 1 {
                        let x = x0 + (i * 4 + columna) * escala;
                        let y = y0 + fila * escala;
                        for dy in 0..escala {
                            for dx in 0..escala {
                                self.pintar(x + dx, y + dy, TINTA);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// El icono en todos los tamaños de [`LADOS`].
pub fn iconos(vista: &TrayView) -> Vec<ksni::Icon> {
    LADOS.iter().map(|&lado| dibujar(vista, lado)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con_nivel(nivel: u8) -> TrayView {
        TrayView {
            level: Some(nivel),
            charging: false,
        }
    }

    /// Píxeles opacos y blancos: los de los números.
    fn blancos(icono: &ksni::Icon) -> usize {
        icono
            .data
            .chunks(4)
            .filter(|p| p == &[255, 255, 255, 255])
            .count()
    }

    #[test]
    fn cada_icono_tiene_el_tamano_pedido() {
        for icono in iconos(&con_nivel(64)) {
            assert_eq!(icono.width, icono.height);
            assert_eq!(icono.data.len(), (icono.width * icono.height * 4) as usize);
        }
    }

    #[test]
    fn el_64_a_22_px_se_dibuja_a_doble_tamano() {
        // "6" y "4" encienden 21 celdas de la fuente; a escala 2, cada una son 4 píxeles.
        assert_eq!(blancos(&dibujar(&con_nivel(64), 22)), 21 * 4);
    }

    #[test]
    fn el_100_cabe_en_22_px() {
        // "1", "0" y "0" encienden 32 celdas; a 22 px solo cabe a escala 1.
        assert_eq!(blancos(&dibujar(&con_nivel(100), 22)), 32);
    }

    /// Vista previa para revisar a ojo la legibilidad (NFR-14): escribe un `.pam` por nivel y
    /// tamaño en `target/iconos/`. `cargo test -p g522-control -- --ignored vista_previa`.
    #[test]
    #[ignore = "genera imágenes para revisarlas a mano"]
    fn vista_previa_de_iconos() {
        let carpeta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/iconos");
        std::fs::create_dir_all(&carpeta).unwrap();
        let cargando = TrayView {
            level: Some(64),
            charging: true,
        };
        let desconectado = TrayView {
            level: None,
            charging: false,
        };
        let vistas = [1, 5, 9, 10, 19, 20, 50, 64, 99, 100]
            .map(|n| (format!("{n:03}"), con_nivel(n)))
            .into_iter()
            .chain([
                ("carga".to_string(), cargando),
                ("desconectado".to_string(), desconectado),
            ]);
        for (nombre, vista) in vistas {
            for lado in LADOS {
                let icono = dibujar(&vista, lado);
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

    fn pixel(icono: &ksni::Icon, x: usize, y: usize) -> [u8; 4] {
        let i = (y * icono.width as usize + x) * 4;
        icono.data[i..i + 4].try_into().unwrap()
    }

    #[test]
    fn cargando_el_fondo_es_verde() {
        let vista = TrayView {
            level: Some(50),
            charging: true,
        };
        assert_eq!(pixel(&dibujar(&vista, 22), 2, 1), VERDE);
        // "5" y "0" encienden 23 celdas; el número se sigue viendo, a escala 2.
        assert_eq!(blancos(&dibujar(&vista, 22)), 23 * 4);
    }

    #[test]
    fn sin_cargar_el_fondo_es_gris_oscuro() {
        assert_eq!(pixel(&dibujar(&con_nivel(50), 22), 2, 1), FONDO);
    }

    #[test]
    fn desconectados_se_dibuja_una_raya_gris_sin_numeros() {
        let icono = dibujar(
            &TrayView {
                level: None,
                charging: false,
            },
            22,
        );
        assert_eq!(blancos(&icono), 0);
        assert!(icono.data.chunks(4).any(|p| p == APAGADA));
    }

    #[test]
    fn a_mas_tamano_los_numeros_son_mas_grandes() {
        assert!(blancos(&dibujar(&con_nivel(64), 48)) > blancos(&dibujar(&con_nivel(64), 22)));
    }
}
