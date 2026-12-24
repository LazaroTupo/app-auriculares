//! Los ajustes que se pueden enviar a los G522, con sus opciones de headsetcontrol.

use crate::parametrico::Parametrico;
use crate::textos::{Idioma, Texto};

/// Un ajuste de los G522. Los rangos ya están validados por quien lo crea.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Setting {
    /// Uno de los 5 presets de los auriculares (0–4).
    EqualizerPreset(u8),
    /// Curva de 10 bandas, de −6 a +6 dB.
    EqualizerCurve([f32; 10]),
    /// Ecualizador paramétrico: 10 filtros peaking (FT-06).
    EqualizerParametric(Parametrico),
    /// Sidetone en los 10 pasos que guarda el auricular (0 = apagado, 9 = máximo).
    Sidetone(u8),
    /// Apagado automático en minutos (0 = nunca, hasta 90).
    InactiveTime(u8),
    Lights(bool),
    VoicePrompts(bool),
    /// El LED de silencio del micrófono, encendido o apagado: los G522 no tienen niveles de
    /// brillo (request 0005).
    MicMuteLed(bool),
}

impl Setting {
    /// Las opciones de headsetcontrol que lo envían.
    pub fn args(&self) -> Vec<String> {
        let (opcion, valor) = match *self {
            Self::EqualizerPreset(n) => ("-p", n.to_string()),
            Self::EqualizerCurve(curva) => ("-e", texto_de_curva(&curva)),
            Self::EqualizerParametric(filtros) => {
                ("--parametric-equalizer", texto_de_parametrico(&filtros))
            }
            Self::Sidetone(nivel) => ("-s", sidetone_en_escala_128(nivel).to_string()),
            Self::InactiveTime(minutos) => ("-i", minutos.to_string()),
            Self::Lights(on) => ("-l", u8::from(on).to_string()),
            Self::VoicePrompts(on) => ("-v", u8::from(on).to_string()),
            Self::MicMuteLed(on) => ("--microphone-mute-led-brightness", u8::from(on).to_string()),
        };
        vec![opcion.to_string(), valor]
    }

    /// La capacidad con la que headsetcontrol informa su resultado en `actions`.
    pub fn capability(&self) -> &'static str {
        match self {
            Self::EqualizerPreset(_) => "CAP_EQUALIZER_PRESET",
            Self::EqualizerCurve(_) => "CAP_EQUALIZER",
            Self::EqualizerParametric(_) => "CAP_PARAMETRIC_EQUALIZER",
            Self::Sidetone(_) => "CAP_SIDETONE",
            Self::InactiveTime(_) => "CAP_INACTIVE_TIME",
            Self::Lights(_) => "CAP_LIGHTS",
            Self::VoicePrompts(_) => "CAP_VOICE_PROMPTS",
            Self::MicMuteLed(_) => "CAP_MICROPHONE_MUTE_LED_BRIGHTNESS",
        }
    }

    /// Qué ajuste de los auriculares cambia.
    pub fn clave(&self) -> Clave {
        match self {
            Self::EqualizerPreset(_) | Self::EqualizerCurve(_) | Self::EqualizerParametric(_) => {
                Clave::Ecualizador
            }
            Self::Sidetone(_) => Clave::Sidetone,
            Self::InactiveTime(_) => Clave::ApagadoAutomatico,
            Self::Lights(_) => Clave::Luces,
            Self::VoicePrompts(_) => Clave::AvisosDeVoz,
            Self::MicMuteLed(_) => Clave::LedMicrofono,
        }
    }
}

/// Los 5 presets de los G522, con el nombre que les da G HUB, en el orden en que los numera
/// headsetcontrol (`-p 0` a `-p 4`).
pub const PRESETS: [&str; 5] = ["Default", "Bass Boost", "Gaming", "Gaming - FPS", "Media"];

/// El número de un preset a partir de su nombre.
pub fn preset_por_nombre(nombre: &str) -> Option<u8> {
    PRESETS
        .iter()
        .position(|p| *p == nombre)
        .and_then(|i| u8::try_from(i).ok())
}

/// Cada ajuste de los auriculares. El ecualizador es uno solo, sea un preset o una curva, porque
/// los auriculares solo tienen un valor activo (RULE-10).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Clave {
    Ecualizador,
    Sidetone,
    ApagadoAutomatico,
    Luces,
    AvisosDeVoz,
    LedMicrofono,
}

impl Clave {
    /// Cómo se nombra el ajuste en un texto, con su artículo: "las luces", "the lights".
    pub fn nombre(self, idioma: Idioma) -> &'static str {
        match self {
            Self::Ecualizador => Texto::NombreEcualizador,
            Self::Sidetone => Texto::NombreSidetone,
            Self::ApagadoAutomatico => Texto::NombreApagadoAutomatico,
            Self::Luces => Texto::NombreLuces,
            Self::AvisosDeVoz => Texto::NombreAvisosDeVoz,
            Self::LedMicrofono => Texto::NombreLedDeSilencio,
        }
        .en(idioma)
    }

    /// Si su nombre va en plural, para concordar el verbo.
    pub fn es_plural(self) -> bool {
        matches!(self, Self::Luces | Self::AvisosDeVoz)
    }
}

/// headsetcontrol recibe el sidetone de 0 a 128; el auricular guarda 10 pasos (0–9).
fn sidetone_en_escala_128(nivel: u8) -> u32 {
    (f32::from(nivel) * 128.0 / 9.0).round() as u32
}

/// Los 10 filtros como los pide headsetcontrol: `FREQ,GAIN,Q,peaking;…`.
fn texto_de_parametrico(filtros: &Parametrico) -> String {
    filtros
        .iter()
        .map(|f| {
            let ganancia = if f.ganancia == 0.0 { 0.0 } else { f.ganancia };
            format!("{},{ganancia},{},peaking", f.frecuencia, f.q)
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn texto_de_curva(curva: &[f32; 10]) -> String {
    curva
        .iter()
        // Evita enviar "-0" si un cálculo deja un cero negativo.
        .map(|v| if *v == 0.0 { 0.0 } else { *v }.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: Setting) -> Vec<String> {
        s.args()
    }

    #[test]
    fn el_sidetone_va_en_10_pasos_que_se_envian_en_la_escala_0_a_128() {
        assert_eq!(args(Setting::Sidetone(0)), ["-s", "0"]);
        assert_eq!(args(Setting::Sidetone(7)), ["-s", "100"]);
        assert_eq!(args(Setting::Sidetone(9)), ["-s", "128"]);
    }

    #[test]
    fn la_curva_se_envia_como_diez_valores_separados_por_comas() {
        let curva = [6.0, 6.0, 6.0, 3.0, 0.0, -3.0, -6.0, -6.0, -6.0, -1.5];
        assert_eq!(
            args(Setting::EqualizerCurve(curva)),
            ["-e", "6,6,6,3,0,-3,-6,-6,-6,-1.5"]
        );
    }

    #[test]
    fn cada_ajuste_usa_su_opcion() {
        assert_eq!(args(Setting::EqualizerPreset(3)), ["-p", "3"]);
        assert_eq!(args(Setting::InactiveTime(30)), ["-i", "30"]);
        assert_eq!(args(Setting::Lights(false)), ["-l", "0"]);
        assert_eq!(args(Setting::VoicePrompts(true)), ["-v", "1"]);
        assert_eq!(
            args(Setting::MicMuteLed(true)),
            ["--microphone-mute-led-brightness", "1"]
        );
        assert_eq!(
            args(Setting::MicMuteLed(false)),
            ["--microphone-mute-led-brightness", "0"]
        );
    }

    #[test]
    fn cada_ajuste_se_confirma_con_su_capacidad() {
        assert_eq!(Setting::Sidetone(1).capability(), "CAP_SIDETONE");
        assert_eq!(Setting::Lights(true).capability(), "CAP_LIGHTS");
        assert_eq!(Setting::InactiveTime(0).capability(), "CAP_INACTIVE_TIME");
        assert_eq!(
            Setting::VoicePrompts(true).capability(),
            "CAP_VOICE_PROMPTS"
        );
        assert_eq!(
            Setting::EqualizerPreset(0).capability(),
            "CAP_EQUALIZER_PRESET"
        );
        assert_eq!(
            Setting::EqualizerCurve([0.0; 10]).capability(),
            "CAP_EQUALIZER"
        );
        assert_eq!(
            Setting::MicMuteLed(false).capability(),
            "CAP_MICROPHONE_MUTE_LED_BRIGHTNESS"
        );
    }

    #[test]
    fn los_presets_se_numeran_como_en_headsetcontrol() {
        assert_eq!(preset_por_nombre("Default"), Some(0));
        assert_eq!(preset_por_nombre("Gaming - FPS"), Some(3));
        assert_eq!(preset_por_nombre("Media"), Some(4));
        assert_eq!(preset_por_nombre("Jazz"), None);
    }

    #[test]
    fn el_parametrico_se_envia_con_sus_10_filtros() {
        use crate::parametrico::{con_filtro, desde_bandas};
        let filtros = con_filtro(desde_bandas([0.0; 10]), 2, 180.0, 4.0, 1.4);
        let ajuste = Setting::EqualizerParametric(filtros);
        let enviado = args(ajuste);
        assert_eq!(enviado[0], "--parametric-equalizer");
        let partes: Vec<&str> = enviado[1].split(';').collect();
        assert_eq!(partes.len(), 10);
        assert_eq!(partes[0], "20,0,0.7,peaking");
        assert_eq!(partes[2], "180,4,1.4,peaking");
        assert_eq!(partes[9], "20000,0,0.7,peaking");
        assert_eq!(ajuste.capability(), "CAP_PARAMETRIC_EQUALIZER");
        assert_eq!(ajuste.clave(), Clave::Ecualizador);
    }

    #[test]
    fn preset_y_curva_cambian_el_mismo_ajuste() {
        assert_eq!(Setting::EqualizerPreset(3).clave(), Clave::Ecualizador);
        assert_eq!(
            Setting::EqualizerCurve([0.0; 10]).clave(),
            Clave::Ecualizador
        );
        assert_eq!(Setting::Sidetone(3).clave(), Clave::Sidetone);
        assert_eq!(Setting::Lights(true).clave(), Clave::Luces);
    }
}
