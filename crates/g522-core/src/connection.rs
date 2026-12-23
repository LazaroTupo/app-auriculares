//! US-03: saber si los G522 están conectados, apagados o sin receptor (FR-05, RULE-17).

use crate::report::Report;

/// La batería tal como la informan los auriculares conectados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battery {
    /// 0–100.
    pub level: u8,
    pub charging: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    Connected(Battery),
    /// El receptor está, pero los auriculares no responden (apagados o fuera de alcance).
    Off,
    /// headsetcontrol no encuentra el receptor de los G522.
    NoReceiver,
}

impl Connection {
    pub fn from_report(report: &Report) -> Self {
        let Some(dispositivo) = report.devices.first() else {
            return Self::NoReceiver;
        };
        // RULE-17: basta con que responda la batería, aunque el estado general sea `partial`.
        match &dispositivo.battery {
            Some(b) if matches!(b.status.as_str(), "BATTERY_AVAILABLE" | "BATTERY_CHARGING") => {
                Self::Connected(Battery {
                    level: b.level.clamp(0, 100) as u8,
                    charging: b.status == "BATTERY_CHARGING",
                })
            }
            _ => Self::Off,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::tests::muestra;

    fn conexion(nombre: &str) -> Connection {
        Connection::from_report(&Report::parse(&muestra(nombre)).unwrap())
    }

    #[test]
    fn encendidos_y_cargando_estan_conectados_y_cargando() {
        assert!(matches!(
            conexion("g522-success-battery_charging"),
            Connection::Connected(Battery { charging: true, .. })
        ));
    }

    #[test]
    fn encendidos_sin_cargar_estan_conectados() {
        let c = conexion("g522-success-battery_available");
        let Connection::Connected(bateria) = c else {
            panic!("{c:?}")
        };
        assert!(!bateria.charging);
        assert!(bateria.level <= 100);
    }

    #[test]
    fn con_la_bateria_no_disponible_estan_apagados() {
        assert_eq!(
            conexion("g522-partial-battery_unavailable"),
            Connection::Off
        );
    }

    #[test]
    fn recien_encendidos_con_estado_partial_ya_estan_conectados() {
        assert!(matches!(
            conexion("g522-partial-battery_charging"),
            Connection::Connected(_)
        ));
    }

    #[test]
    fn sin_dispositivos_no_hay_receptor() {
        assert_eq!(conexion("sin-receptor"), Connection::NoReceiver);
    }
}
