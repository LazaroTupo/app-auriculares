//! La salida `-o json` de headsetcontrol (api_version 1.x), tal como la necesita la aplicación.

use std::collections::BTreeMap;

use serde::Deserialize;

/// Una respuesta completa de headsetcontrol.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Report {
    pub version: String,
    pub api_version: String,
    #[serde(default)]
    pub device_count: u32,
    #[serde(default)]
    pub devices: Vec<DeviceReport>,
    #[serde(default)]
    pub actions: Vec<Action>,
}

/// Lo que headsetcontrol informa de un dispositivo.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DeviceReport {
    pub status: String,
    #[serde(default)]
    pub battery: Option<BatteryReport>,
    #[serde(default)]
    pub sidetone: Option<SidetoneReport>,
    #[serde(default)]
    pub errors: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BatteryReport {
    pub status: String,
    pub level: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SidetoneReport {
    pub level: i32,
    pub device_level: i32,
}

/// El resultado de un ajuste enviado (`actions`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Action {
    pub capability: String,
    pub status: String,
    #[serde(default)]
    pub error_message: Option<String>,
}

impl Report {
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn muestra(nombre: &str) -> String {
        let ruta = format!(
            "{}/../../tests/fixtures/headsetcontrol/{nombre}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read_to_string(ruta).expect("la muestra existe")
    }

    #[test]
    fn lee_version_y_bateria_de_los_g522_encendidos() {
        let r = Report::parse(&muestra("g522-success-battery_charging")).unwrap();
        assert_eq!(r.version, "4.4.0");
        assert_eq!(r.api_version, "1.10");
        let bateria = r.devices[0].battery.clone().unwrap();
        assert_eq!(bateria.status, "BATTERY_CHARGING");
        assert!((0..=100).contains(&bateria.level));
    }

    #[test]
    fn lee_los_errores_de_los_g522_apagados() {
        let r = Report::parse(&muestra("g522-partial-battery_unavailable")).unwrap();
        let d = &r.devices[0];
        assert_eq!(d.status, "partial");
        assert_eq!(d.battery.as_ref().unwrap().level, -1);
        assert!(d.errors.as_ref().unwrap().contains_key("battery"));
    }

    #[test]
    fn sin_receptor_no_hay_dispositivos() {
        let r = Report::parse(&muestra("sin-receptor")).unwrap();
        assert_eq!(r.device_count, 0);
        assert!(r.devices.is_empty());
    }

    #[test]
    fn rechaza_lo_que_no_es_json() {
        assert!(Report::parse("Error: algo").is_err());
    }
}
