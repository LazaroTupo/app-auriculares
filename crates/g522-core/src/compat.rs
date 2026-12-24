//! US-01: comprobar al arrancar que headsetcontrol está instalado y es compatible (FR-01, FR-02,
//! RULE-02).

use crate::engine::{EngineError, HeadsetControlEngine, RunError, Runner};
use crate::textos::{Idioma, Texto};

/// El resultado de la comprobación de headsetcontrol al arrancar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Compatibility {
    Ready {
        version: String,
        api_version: String,
    },
    NotInstalled,
    /// RULE-02: solo se acepta `api_version` 1.x.
    Incompatible {
        api_version: String,
    },
    /// headsetcontrol existe pero no respondió o su salida no se entiende.
    Unusable {
        reason: String,
    },
}

impl Compatibility {
    pub fn check<R: Runner>(engine: &HeadsetControlEngine<R>) -> Self {
        match engine.query() {
            Ok(r) if r.api_version.split('.').next() == Some("1") => Self::Ready {
                version: r.version,
                api_version: r.api_version,
            },
            Ok(r) => Self::Incompatible {
                api_version: r.api_version,
            },
            Err(EngineError::Run(RunError::NotFound)) => Self::NotInstalled,
            Err(e) => Self::Unusable {
                reason: e.to_string(),
            },
        }
    }

    pub fn controls_enabled(&self) -> bool {
        matches!(self, Self::Ready { .. })
    }

    /// El aviso que ve el usuario, si hay que mostrar alguno.
    pub fn notice(&self, idioma: Idioma) -> Option<String> {
        match self {
            Self::Ready { .. } => None,
            Self::NotInstalled => Some(Texto::HeadsetcontrolNoInstalado.en(idioma).into()),
            Self::Incompatible { api_version } => {
                Some(Texto::HeadsetcontrolIncompatible.con(idioma, &[api_version]))
            }
            Self::Unusable { reason } => {
                Some(Texto::HeadsetcontrolInutilizable.con(idioma, &[reason]))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::tests::{FakeRunner, muestra};
    use crate::engine::{Device, RunError};

    #[test]
    fn el_aviso_de_instalar_headsetcontrol_se_lee_en_ingles() {
        let aviso = Compatibility::NotInstalled.notice(Idioma::Ingles).unwrap();
        assert!(aviso.starts_with("headsetcontrol was not found"), "{aviso}");
        assert!(aviso.contains("ppa:sapd/headsetcontrol"));
    }

    fn con_api(api: &str) -> String {
        muestra("g522-success-battery_available").replacen(
            "\"api_version\": \"1.10\"",
            &format!("\"api_version\": \"{api}\""),
            1,
        )
    }

    fn comprobar(falso: FakeRunner) -> Compatibility {
        Compatibility::check(&HeadsetControlEngine::new(falso, Device::G522))
    }

    #[test]
    fn la_4_4_0_con_api_1_10_es_compatible_y_no_avisa() {
        let c = comprobar(FakeRunner::json(&muestra("g522-success-battery_available")));
        assert_eq!(
            c,
            Compatibility::Ready {
                version: "4.4.0".into(),
                api_version: "1.10".into()
            }
        );
        assert!(c.controls_enabled());
        assert_eq!(c.notice(Idioma::Espanol), None);
    }

    #[test]
    fn sin_headsetcontrol_avisa_de_como_instalarlo_y_desactiva_los_controles() {
        let c = comprobar(FakeRunner::con(Err(RunError::NotFound)));
        assert_eq!(c, Compatibility::NotInstalled);
        assert!(!c.controls_enabled());
        assert!(
            c.notice(Idioma::Espanol)
                .unwrap()
                .contains("ppa:sapd/headsetcontrol")
        );
    }

    #[test]
    fn una_api_2_x_es_incompatible() {
        let c = comprobar(FakeRunner::json(&con_api("2.0")));
        assert_eq!(
            c,
            Compatibility::Incompatible {
                api_version: "2.0".into()
            }
        );
        assert!(!c.controls_enabled());
        assert!(c.notice(Idioma::Espanol).unwrap().contains("2.0"));
    }

    #[test]
    fn una_api_1_x_posterior_sigue_siendo_compatible() {
        assert!(comprobar(FakeRunner::json(&con_api("1.12"))).controls_enabled());
    }

    #[test]
    fn sin_receptor_headsetcontrol_sigue_siendo_compatible() {
        let falso = FakeRunner::con(Ok(crate::engine::RunOutput {
            stdout: muestra("sin-receptor"),
            success: false,
        }));
        assert!(comprobar(falso).controls_enabled());
    }

    #[test]
    fn si_no_responde_o_no_se_entiende_desactiva_los_controles_y_avisa() {
        for c in [
            comprobar(FakeRunner::con(Err(RunError::TimedOut))),
            comprobar(FakeRunner::json("Error: algo")),
        ] {
            assert!(matches!(c, Compatibility::Unusable { .. }));
            assert!(!c.controls_enabled());
            assert!(c.notice(Idioma::Espanol).is_some());
        }
    }
}
