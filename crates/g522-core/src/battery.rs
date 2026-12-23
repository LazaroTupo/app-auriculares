//! FT-02: qué muestra el icono de la bandeja a partir de las lecturas de batería.

use std::time::{Duration, Instant};

use crate::connection::Connection;

/// El porcentaje del icono se refresca como mucho cada 60 s (FR-08).
pub const REFRESCO: Duration = Duration::from_secs(60);

/// Lo que dibuja el icono de la bandeja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayView {
    /// `None` mientras los auriculares no están conectados.
    pub level: Option<u8>,
    pub charging: bool,
}

/// Decide qué muestra el icono a partir de cada lectura.
#[derive(Debug, Default)]
pub struct BatteryMonitor {
    vista: Option<TrayView>,
    refrescada: Option<Instant>,
}

impl BatteryMonitor {
    /// Procesa una lectura. Devuelve la nueva vista si el icono tiene que cambiar.
    pub fn update(&mut self, conexion: Connection, ahora: Instant) -> Option<TrayView> {
        let Connection::Connected(bateria) = conexion else {
            return None;
        };
        // El nivel oscila varios puntos: el icono solo se refresca cada 60 s (FR-08).
        if self
            .refrescada
            .is_some_and(|t| ahora.duration_since(t) < REFRESCO)
        {
            return None;
        }
        self.refrescada = Some(ahora);
        let nueva = TrayView {
            level: Some(bateria.level),
            charging: false,
        };
        if self.vista == Some(nueva) {
            return None;
        }
        self.vista = Some(nueva);
        Some(nueva)
    }

    /// Lo que muestra el icono ahora mismo.
    pub fn view(&self) -> Option<TrayView> {
        self.vista
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connection::Battery;

    fn conectados(level: u8) -> Connection {
        Connection::Connected(Battery {
            level,
            charging: false,
        })
    }

    #[test]
    fn la_primera_lectura_se_muestra_enseguida() {
        let mut b = BatteryMonitor::default();
        let vista = b.update(conectados(64), Instant::now());
        assert_eq!(vista.and_then(|v| v.level), Some(64));
        assert_eq!(b.view().and_then(|v| v.level), Some(64));
    }

    #[test]
    fn antes_de_60_s_un_cambio_de_nivel_no_cambia_el_icono() {
        let mut b = BatteryMonitor::default();
        let t0 = Instant::now();
        b.update(conectados(64), t0);
        assert_eq!(b.update(conectados(63), t0 + Duration::from_secs(30)), None);
        assert_eq!(b.view().and_then(|v| v.level), Some(64));
    }

    #[test]
    fn a_los_60_s_el_icono_muestra_el_nivel_nuevo() {
        let mut b = BatteryMonitor::default();
        let t0 = Instant::now();
        b.update(conectados(64), t0);
        let vista = b.update(conectados(63), t0 + REFRESCO);
        assert_eq!(vista.and_then(|v| v.level), Some(63));
    }

    #[test]
    fn si_el_nivel_no_cambia_el_icono_no_se_redibuja() {
        let mut b = BatteryMonitor::default();
        let t0 = Instant::now();
        b.update(conectados(64), t0);
        assert_eq!(b.update(conectados(64), t0 + REFRESCO), None);
    }
}
