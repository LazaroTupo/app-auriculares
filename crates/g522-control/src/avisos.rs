//! US-07: notificaciones del escritorio cuando la batería baja del 20 % y del 10 % (FR-12), con
//! notify-rust. Cuándo avisar lo decide la biblioteca (RULE-04); aquí solo se muestran.

use g522_core::battery::Aviso;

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

pub fn notificacion_de(aviso: &Aviso) -> Notificacion {
    let grave = aviso.umbral <= 10;
    Notificacion {
        titulo: format!(
            "Batería de los auriculares por debajo del {} %",
            aviso.umbral
        ),
        cuerpo: format!("Los G522 están al {} %. Ponlos a cargar.", aviso.nivel),
        icono: if grave {
            "battery-empty"
        } else {
            "battery-caution"
        },
        urgente: grave,
    }
}

/// Muestra la notificación del aviso. Si el escritorio no la acepta, queda solo en el registro.
pub fn mostrar(aviso: &Aviso) {
    let n = notificacion_de(aviso);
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
        eprintln!("No se pudo mostrar el aviso de batería: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_aviso_del_20_dice_el_nivel_y_que_los_cargues() {
        let n = notificacion_de(&Aviso {
            umbral: 20,
            nivel: 19,
        });
        assert_eq!(n.titulo, "Batería de los auriculares por debajo del 20 %");
        assert_eq!(n.cuerpo, "Los G522 están al 19 %. Ponlos a cargar.");
        assert!(!n.urgente);
    }

    #[test]
    fn el_aviso_del_10_es_urgente() {
        let n = notificacion_de(&Aviso {
            umbral: 10,
            nivel: 9,
        });
        assert_eq!(n.titulo, "Batería de los auriculares por debajo del 10 %");
        assert_eq!(n.cuerpo, "Los G522 están al 9 %. Ponlos a cargar.");
        assert!(n.urgente);
        assert_ne!(
            n.icono,
            notificacion_de(&Aviso {
                umbral: 20,
                nivel: 19
            })
            .icono
        );
    }

    /// Muestra de verdad los dos avisos, para verlos en el escritorio:
    /// `cargo test -p g522-control -- --ignored avisos_de_prueba`.
    #[test]
    #[ignore = "muestra notificaciones en el escritorio"]
    fn avisos_de_prueba() {
        mostrar(&Aviso {
            umbral: 20,
            nivel: 19,
        });
        mostrar(&Aviso {
            umbral: 10,
            nivel: 9,
        });
    }
}
