//! Notificaciones del escritorio, con notify-rust: la batería por debajo del 20 % y del 10 % (US-07,
//! FR-12) y los ajustes que no se aplicaron al volver a aplicar el perfil (US-19, FR-39). Cuándo
//! avisar y qué decir lo decide la biblioteca; aquí solo se muestran.

use g522_core::battery::Aviso;
use g522_core::monitor::{aviso_de_bateria, aviso_de_no_aplicados};
use g522_core::settings::Clave;
use g522_core::textos::Idioma;

/// Lo que dice y cómo se ve una notificación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notificacion {
    pub titulo: String,
    pub cuerpo: String,
    /// Nombre de icono de freedesktop.
    pub icono: &'static str,
    /// Las urgentes se quedan en pantalla hasta que se cierran.
    pub urgente: bool,
}

pub fn notificacion_de(aviso: &Aviso, idioma: Idioma) -> Notificacion {
    let grave = aviso.umbral <= 10;
    let textos = aviso_de_bateria(aviso, idioma);
    Notificacion {
        titulo: textos.titulo,
        cuerpo: textos.detalle,
        icono: if grave {
            "battery-empty"
        } else {
            "battery-caution"
        },
        urgente: grave,
    }
}

/// El aviso de los ajustes que no se aplicaron al volver a aplicar el perfil (FR-39).
pub fn notificacion_de_no_aplicados(claves: &[Clave], idioma: Idioma) -> Notificacion {
    let aviso = aviso_de_no_aplicados(claves, idioma);
    Notificacion {
        titulo: aviso.titulo,
        cuerpo: aviso.detalle,
        icono: "dialog-warning",
        urgente: false,
    }
}

/// Muestra el aviso de los ajustes que no se aplicaron (FR-39).
pub fn mostrar_no_aplicados(claves: &[Clave], idioma: Idioma) {
    enseñar(&notificacion_de_no_aplicados(claves, idioma));
}

/// Muestra la notificación del aviso. Si el escritorio no la acepta, queda solo en el registro.
pub fn mostrar(aviso: &Aviso, idioma: Idioma) {
    enseñar(&notificacion_de(aviso, idioma));
}

fn enseñar(n: &Notificacion) {
    let mut notificacion = notify_rust::Notification::new();
    notificacion
        .appname("G522 Control")
        .summary(&n.titulo)
        .body(&n.cuerpo)
        .icon(n.icono);
    if n.urgente {
        notificacion.urgency(notify_rust::Urgency::Critical);
    }
    if let Err(e) = notificacion.show() {
        eprintln!("No se pudo mostrar el aviso «{}»: {e}", n.titulo);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_aviso_de_ajustes_sin_aplicar_dice_cuales() {
        let n = notificacion_de_no_aplicados(&[Clave::Luces], Idioma::Espanol);
        assert_eq!(n.titulo, "Ajustes sin aplicar");
        assert!(n.cuerpo.starts_with("Las luces no se aplicaron."), "{n:?}");
        assert_eq!(n.icono, "dialog-warning");
        assert!(!n.urgente);
    }

    #[test]
    fn el_aviso_del_20_dice_el_nivel_y_que_los_cargues() {
        let n = notificacion_de(
            &Aviso {
                umbral: 20,
                nivel: 19,
            },
            Idioma::Espanol,
        );
        assert_eq!(n.titulo, "Batería de los auriculares por debajo del 20 %");
        assert_eq!(n.cuerpo, "Los G522 están al 19 %. Ponlos a cargar.");
        assert!(!n.urgente);
    }

    #[test]
    fn el_aviso_del_10_es_urgente() {
        let n = notificacion_de(
            &Aviso {
                umbral: 10,
                nivel: 9,
            },
            Idioma::Espanol,
        );
        assert_eq!(n.titulo, "Batería de los auriculares por debajo del 10 %");
        assert_eq!(n.cuerpo, "Los G522 están al 9 %. Ponlos a cargar.");
        assert!(n.urgente);
        assert_ne!(
            n.icono,
            notificacion_de(
                &Aviso {
                    umbral: 20,
                    nivel: 19
                },
                Idioma::Espanol
            )
            .icono
        );
    }

    /// Muestra de verdad los dos avisos, para verlos en el escritorio:
    /// `cargo test -p g522-control -- --ignored avisos_de_prueba`.
    #[test]
    #[ignore = "muestra notificaciones en el escritorio"]
    fn avisos_de_prueba() {
        mostrar(
            &Aviso {
                umbral: 20,
                nivel: 19,
            },
            Idioma::Espanol,
        );
        mostrar(
            &Aviso {
                umbral: 10,
                nivel: 9,
            },
            Idioma::Espanol,
        );
    }
}
