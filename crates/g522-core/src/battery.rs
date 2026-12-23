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
    /// Procesa una lectura. Devuelve la nueva vista si el icono tiene que cambiar. Los cambios de
    /// conexión o de carga se muestran enseguida; el nivel, como mucho cada 60 s, porque oscila.
    pub fn update(&mut self, conexion: Connection, ahora: Instant) -> Option<TrayView> {
        let nueva = match conexion {
            Connection::Connected(bateria) => {
                // RULE-18 (request 0003): la carga, en tiempo real, tal como la dice cada lectura.
                // Los G522 mandan a ratos una lectura suelta de "no cargo": el usuario prefiere
                // verla a esperar.
                let charging = bateria.charging;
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

/// Umbrales de los avisos de batería baja, del menos al más grave (FR-12).
pub const UMBRALES: [u8; 2] = [20, 10];
/// Un aviso solo se vuelve a armar cuando la batería sube estos puntos por encima de su umbral
/// (RULE-04): el nivel que informan los auriculares oscila varios puntos.
pub const MARGEN_DE_REARME: u8 = 5;

/// Un aviso de batería baja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aviso {
    /// El umbral que acaba de cruzar: 20 o 10.
    pub umbral: u8,
    pub nivel: u8,
}

/// Decide cuándo avisar de batería baja, lectura a lectura.
#[derive(Debug)]
pub struct Avisos {
    /// Si el aviso de cada umbral de [`UMBRALES`] puede volver a salir.
    armados: [bool; 2],
}

impl Default for Avisos {
    fn default() -> Self {
        Self { armados: [true; 2] }
    }
}

impl Avisos {
    /// Procesa una lectura. Si cruza uno o más umbrales armados, devuelve el aviso del más grave.
    pub fn revisar(&mut self, conexion: Connection) -> Option<Aviso> {
        let Connection::Connected(bateria) = conexion else {
            return None;
        };
        let nivel = bateria.level;
        let mut aviso = None;
        for (armado, &umbral) in self.armados.iter_mut().zip(&UMBRALES) {
            if *armado && nivel < umbral {
                *armado = false;
                // UMBRALES va de menos a más grave: el último cruzado es el que se avisa.
                aviso = Some(Aviso { umbral, nivel });
            } else if !*armado && nivel >= umbral + MARGEN_DE_REARME {
                *armado = true;
            }
        }
        aviso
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

    /// RULE-18 (request 0003): la carga se muestra en tiempo real, lectura a lectura.
    #[test]
    fn la_carga_sigue_cada_lectura_en_tiempo_real() {
        let mut b = BatteryMonitor::default();
        let t0 = Instant::now();
        b.update(cargando(50), t0);
        let vista = b.update(conectados(50), t0 + Duration::from_millis(1500));
        assert_eq!(vista.map(|v| v.charging), Some(false));
        let vista = b.update(cargando(50), t0 + segundos(3));
        assert_eq!(vista.map(|v| v.charging), Some(true));
    }

    // US-07: avisos de batería baja (FR-12, RULE-04)

    fn revisar_todas(avisos: &mut Avisos, niveles: &[u8]) -> Vec<Aviso> {
        niveles
            .iter()
            .filter_map(|&n| avisos.revisar(conectados(n)))
            .collect()
    }

    fn aviso(umbral: u8, nivel: u8) -> Aviso {
        Aviso { umbral, nivel }
    }

    #[test]
    fn avisa_al_bajar_del_20() {
        let mut a = Avisos::default();
        assert_eq!(revisar_todas(&mut a, &[21, 19]), [aviso(20, 19)]);
    }

    #[test]
    fn el_aviso_no_se_repite() {
        let mut a = Avisos::default();
        assert_eq!(revisar_todas(&mut a, &[21, 19, 18, 17]), [aviso(20, 19)]);
    }

    #[test]
    fn se_vuelve_a_armar_al_subir_5_puntos_por_encima() {
        let mut a = Avisos::default();
        assert_eq!(
            revisar_todas(&mut a, &[21, 19, 25, 19]),
            [aviso(20, 19), aviso(20, 19)]
        );
    }

    #[test]
    fn no_se_vuelve_a_armar_por_oscilaciones() {
        let mut a = Avisos::default();
        assert_eq!(
            revisar_todas(&mut a, &[21, 19, 22, 24, 19]),
            [aviso(20, 19)]
        );
    }

    #[test]
    fn avisa_al_bajar_del_10() {
        let mut a = Avisos::default();
        assert_eq!(
            revisar_todas(&mut a, &[21, 19, 11, 9]),
            [aviso(20, 19), aviso(10, 9)]
        );
    }

    #[test]
    fn si_cruza_los_dos_de_golpe_solo_avisa_del_mas_grave() {
        let mut a = Avisos::default();
        assert_eq!(revisar_todas(&mut a, &[21, 9, 8]), [aviso(10, 9)]);
    }

    #[test]
    fn al_arrancar_ya_por_debajo_avisa_una_vez() {
        let mut a = Avisos::default();
        assert_eq!(revisar_todas(&mut a, &[15, 14]), [aviso(20, 15)]);
    }

    #[test]
    fn sin_conexion_no_hay_avisos() {
        let mut a = Avisos::default();
        assert_eq!(a.revisar(Connection::Off), None);
        assert_eq!(a.revisar(Connection::NoReceiver), None);
        assert_eq!(revisar_todas(&mut a, &[19]), [aviso(20, 19)]);
    }
}
