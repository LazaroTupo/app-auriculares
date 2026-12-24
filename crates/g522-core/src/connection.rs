//! US-03: saber si los G522 están conectados, apagados o sin receptor (FR-05, RULE-17).

use crate::report::Report;
use crate::textos::{Idioma, Texto};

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

/// Lo que trae cada consulta: la conexión y, si los auriculares lo informan, su paso de sidetone
/// (0–9), que es el único ajuste que se puede leer (FR-19).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lectura {
    pub conexion: Connection,
    pub sidetone: Option<u8>,
}

impl Lectura {
    pub fn from_report(report: &Report) -> Self {
        let sidetone = report
            .devices
            .first()
            .and_then(|dispositivo| dispositivo.sidetone.as_ref())
            .and_then(|s| u8::try_from(s.device_level).ok())
            .filter(|paso| *paso <= 9);
        Self {
            conexion: Connection::from_report(report),
            sidetone,
        }
    }
}

/// Lo que dice la ventana de los auriculares, debajo del título (`docs/ui/style-guide.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDeLosAuriculares {
    Conectados { nivel: u8, cargando: bool },
    Apagados,
    SinReceptor,
}

impl EstadoDeLosAuriculares {
    /// El texto del subtítulo: "Conectados · 47 %", "Apagados" o "Sin receptor".
    pub fn texto(self, idioma: Idioma) -> String {
        match self {
            Self::Conectados {
                nivel,
                cargando: false,
            } => Texto::Conectados.con(idioma, &[&nivel.to_string()]),
            Self::Conectados {
                nivel,
                cargando: true,
            } => Texto::ConectadosCargando.con(idioma, &[&nivel.to_string()]),
            Self::Apagados => Texto::Apagados.en(idioma).into(),
            Self::SinReceptor => Texto::SinReceptor.en(idioma).into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::tests::muestra;

    #[test]
    fn el_estado_de_los_auriculares_se_lee_en_ingles() {
        let conectados = EstadoDeLosAuriculares::Conectados {
            nivel: 47,
            cargando: true,
        };
        assert_eq!(
            conectados.texto(Idioma::Ingles),
            "Connected · 47 % · charging"
        );
        assert_eq!(
            EstadoDeLosAuriculares::Apagados.texto(Idioma::Ingles),
            "Off"
        );
        assert_eq!(
            EstadoDeLosAuriculares::SinReceptor.texto(Idioma::Ingles),
            "No receiver"
        );
    }

    #[test]
    fn el_estado_de_los_auriculares_se_lee_en_el_subtitulo() {
        let conectados = |cargando| EstadoDeLosAuriculares::Conectados {
            nivel: 47,
            cargando,
        };
        assert_eq!(
            conectados(false).texto(Idioma::Espanol),
            "Conectados · 47 %"
        );
        assert_eq!(
            conectados(true).texto(Idioma::Espanol),
            "Conectados · 47 % · cargando"
        );
        assert_eq!(
            EstadoDeLosAuriculares::Apagados.texto(Idioma::Espanol),
            "Apagados"
        );
        assert_eq!(
            EstadoDeLosAuriculares::SinReceptor.texto(Idioma::Espanol),
            "Sin receptor"
        );
    }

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

    fn lectura(json: &str) -> Lectura {
        Lectura::from_report(&Report::parse(json).unwrap())
    }

    #[test]
    fn encendidos_se_lee_el_paso_de_sidetone() {
        let l = lectura(&muestra("g522-success-battery_available"));
        assert!(matches!(l.conexion, Connection::Connected(_)));
        assert_eq!(l.sidetone, Some(7));
    }

    #[test]
    fn apagados_o_sin_receptor_no_hay_sidetone() {
        assert_eq!(
            lectura(&muestra("g522-partial-battery_unavailable")).sidetone,
            None
        );
        assert_eq!(lectura(&muestra("sin-receptor")).sidetone, None);
    }

    #[test]
    fn un_paso_de_sidetone_fuera_de_0_a_9_no_se_toma() {
        let json = muestra("g522-success-battery_available").replacen(
            "\"device_level\": 7",
            "\"device_level\": 12",
            1,
        );
        assert_eq!(lectura(&json).sidetone, None);
    }
}
