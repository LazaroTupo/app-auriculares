//! FT-02: qué muestra el icono de la bandeja a partir de las lecturas de batería.

use std::time::{Duration, Instant};

use crate::connection::Connection;

/// El porcentaje del icono se refresca como mucho cada 60 s (FR-08).
pub const REFRESCO: Duration = Duration::from_secs(60);

/// Se muestra "cargando" si alguna lectura de los últimos 2 minutos lo dice (RULE-18): mientras
/// cargan, headsetcontrol alterna `BATTERY_CHARGING` y `BATTERY_AVAILABLE`.
pub const VENTANA_DE_CARGA: Duration = Duration::from_secs(120);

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
    ultima_carga: Option<Instant>,
}

impl BatteryMonitor {
    /// Procesa una lectura. Devuelve la nueva vista si el icono tiene que cambiar. Los cambios de
    /// conexión o de carga se muestran enseguida; el nivel, como mucho cada 60 s, porque oscila.
    pub fn update(&mut self, conexion: Connection, ahora: Instant) -> Option<TrayView> {
        let nueva = match conexion {
            Connection::Connected(bateria) => {
                if bateria.charging {
                    self.ultima_carga = Some(ahora);
                }
                let charging = self
                    .ultima_carga
                    .is_some_and(|t| ahora.duration_since(t) < VENTANA_DE_CARGA);
                let cambia_el_estado = self
                    .vista
                    .is_none_or(|v| v.level.is_none() || v.charging != charging);
                let toca_el_nivel = self
                    .refrescada
                    .is_none_or(|t| ahora.duration_since(t) >= REFRESCO);
                if !cambia_el_estado && !toca_el_nivel {
                    return None;
                }
                self.refrescada = Some(ahora);
                TrayView {
                    level: Some(bateria.level),
                    charging,
                }
            }
            // RULE-05: sin conexión no hay porcentaje, ni siquiera el último conocido.
            Connection::Off | Connection::NoReceiver => {
                self.refrescada = None;
                self.ultima_carga = None;
                TrayView {
                    level: None,
                    charging: false,
                }
            }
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

    // US-06

    fn cargando(level: u8) -> Connection {
        Connection::Connected(Battery {
            level,
            charging: true,
        })
    }

    fn segundos(s: u64) -> Duration {
        Duration::from_secs(s)
    }

    #[test]
    fn la_carga_se_muestra_enseguida_sin_esperar_60_s() {
        let mut b = BatteryMonitor::default();
        let t0 = Instant::now();
        b.update(conectados(50), t0);
        let vista = b.update(cargando(50), t0 + segundos(3));
        assert_eq!(
            vista,
            Some(TrayView {
                level: Some(50),
                charging: true
            })
        );
    }

    #[test]
    fn apagados_no_muestran_porcentaje_y_se_ve_enseguida() {
        let mut b = BatteryMonitor::default();
        let t0 = Instant::now();
        b.update(conectados(50), t0);
        let vista = b.update(Connection::Off, t0 + segundos(3));
        assert_eq!(
            vista,
            Some(TrayView {
                level: None,
                charging: false
            })
        );
        assert_eq!(
            b.update(Connection::NoReceiver, t0 + segundos(5)),
            None,
            "sin receptor se ve igual que apagados"
        );
    }

    #[test]
    fn al_volver_se_muestra_el_nivel_enseguida() {
        let mut b = BatteryMonitor::default();
        let t0 = Instant::now();
        b.update(conectados(50), t0);
        b.update(Connection::Off, t0 + segundos(3));
        let vista = b.update(conectados(48), t0 + segundos(6));
        assert_eq!(vista.and_then(|v| v.level), Some(48));
    }

    #[test]
    fn la_carga_no_parpadea_si_una_lectura_dice_sin_cargar() {
        let mut b = BatteryMonitor::default();
        let t0 = Instant::now();
        b.update(cargando(50), t0);
        assert_eq!(b.update(conectados(50), t0 + segundos(2)), None);
        assert!(b.view().is_some_and(|v| v.charging));
    }

    #[test]
    fn la_carga_deja_de_mostrarse_tras_2_minutos_sin_lecturas_de_carga() {
        let mut b = BatteryMonitor::default();
        let t0 = Instant::now();
        b.update(cargando(50), t0);
        let vista = b.update(conectados(50), t0 + segundos(121));
        assert_eq!(vista.map(|v| v.charging), Some(false));
    }
}
