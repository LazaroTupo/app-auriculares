//! Guardar y cargar los ajustes entre sesiones (FR-25), con el formato de `docs/architecture.md`
//! ("Data"): los valores y las curvas en `~/.config/g522-control/perfiles.json`, y el estado de
//! cada ajuste en `~/.local/state/g522-control/estado.json`. Se escribe de forma atómica
//! (NFR-10): archivo temporal, `fsync` y renombrar.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ajustes::{Ajustes, Estado};
use crate::ecualizador::Curva;
use crate::settings::{Clave, Setting};

/// La versión del formato de los archivos.
pub const VERSION: u32 = 1;
/// El perfil activo mientras no haya perfiles con nombre (RULE-11).
pub const PERFIL_INICIAL: &str = "Predeterminado";

/// Dónde se guardan los ajustes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Almacen {
    perfiles: PathBuf,
    estado: PathBuf,
}

/// Las carpetas XDG de la aplicación: (configuración, estado). Usa `XDG_CONFIG_HOME` y
/// `XDG_STATE_HOME` si están, y si no `~/.config` y `~/.local/state`.
pub fn carpetas_xdg(
    home: Option<&Path>,
    config: Option<&Path>,
    estado: Option<&Path>,
) -> Option<(PathBuf, PathBuf)> {
    // Las variables XDG solo valen si son rutas absolutas.
    let absoluta = |p: Option<&Path>| p.filter(|p| p.is_absolute()).map(Path::to_path_buf);
    let base_config = absoluta(config).or_else(|| home.map(|h| h.join(".config")))?;
    let base_estado = absoluta(estado).or_else(|| home.map(|h| h.join(".local/state")))?;
    Some((
        base_config.join("g522-control"),
        base_estado.join("g522-control"),
    ))
}

/// Lee un archivo JSON. Si no existe, `None`; si no se puede leer, se aparta como `.dañado`
/// para no perderlo, y también `None`.
fn leer<T: serde::de::DeserializeOwned>(ruta: &Path) -> Option<T> {
    let texto = match std::fs::read_to_string(ruta) {
        Ok(texto) => texto,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(_) => {
            apartar(ruta);
            return None;
        }
    };
    match serde_json::from_str(&texto) {
        Ok(valor) => Some(valor),
        Err(_) => {
            apartar(ruta);
            None
        }
    }
}

fn apartar(ruta: &Path) {
    let mut destino = ruta.as_os_str().to_owned();
    destino.push(".dañado");
    let _ = std::fs::rename(ruta, destino);
}

/// Escribe `contenido` en `ruta` sin dejarla nunca a medias (NFR-10): un archivo temporal en la
/// misma carpeta, `fsync`, renombrar y `fsync` de la carpeta.
fn escribir_atomico(ruta: &Path, contenido: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    let carpeta = ruta.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(carpeta)?;
    let mut temporal = ruta.as_os_str().to_owned();
    temporal.push(".tmp");
    let temporal = PathBuf::from(temporal);
    {
        let mut archivo = std::fs::File::create(&temporal)?;
        archivo.write_all(contenido.as_bytes())?;
        archivo.sync_all()?;
    }
    std::fs::rename(&temporal, ruta)?;
    if let Ok(dir) = std::fs::File::open(carpeta) {
        let _ = dir.sync_all();
    }
    Ok(())
}

/// El LED de silencio guardado: 0 apagado, 1–3 encendido (una versión anterior guardaba 0–3;
/// request 0005). Fuera de rango no se carga.
fn led_de_silencio(valor: u8) -> Option<Setting> {
    (valor <= 3).then_some(Setting::MicMuteLed(valor > 0))
}

/// Si una curva guardada tiene sus 10 valores dentro de −6…+6 dB.
fn curva_valida(curva: &Curva) -> bool {
    curva
        .iter()
        .all(|v| v.is_finite() && (-6.0..=6.0).contains(v))
}

impl Almacen {
    /// Un almacén con `perfiles.json` en `carpeta_config` y `estado.json` en `carpeta_estado`.
    pub fn en(carpeta_config: impl Into<PathBuf>, carpeta_estado: impl Into<PathBuf>) -> Self {
        Self {
            perfiles: carpeta_config.into().join("perfiles.json"),
            estado: carpeta_estado.into().join("estado.json"),
        }
    }

    /// El almacén del usuario, en sus carpetas XDG.
    pub fn del_usuario() -> Option<Self> {
        let variable = |nombre| std::env::var_os(nombre).map(PathBuf::from);
        let (config, estado) = carpetas_xdg(
            variable("HOME").as_deref(),
            variable("XDG_CONFIG_HOME").as_deref(),
            variable("XDG_STATE_HOME").as_deref(),
        )?;
        Some(Self::en(config, estado))
    }

    /// Carga los ajustes guardados. Sin archivos, todo queda sin aplicar (RULE-09). Un archivo
    /// que no se puede leer se aparta con la extensión `.dañado` y se empieza de cero.
    pub fn cargar(&self) -> Ajustes {
        let mut ajustes = Ajustes::default();
        let Some(archivo) = leer::<ArchivoPerfiles>(&self.perfiles) else {
            return ajustes;
        };
        let estados = leer::<ArchivoEstado>(&self.estado)
            .map(|e| e.estados)
            .unwrap_or_default();
        if let Some(perfil) = archivo.perfiles.get(&archivo.perfil_activo) {
            for ajuste in perfil.ajustes() {
                // Un valor sin estado guardado no se sabe si llegó: queda pendiente.
                let estado = estados
                    .get(&ajuste.clave())
                    .copied()
                    .filter(|e| *e != Estado::SinAplicar)
                    .unwrap_or(Estado::Pendiente);
                ajustes.poner(ajuste, estado);
            }
        }
        for (nombre, curva) in archivo.curvas {
            if curva_valida(&curva) {
                let _ = ajustes.curvas_mut().guardar(&nombre, curva);
            }
        }
        ajustes
    }

    /// Guarda los ajustes, de forma atómica (NFR-10).
    pub fn guardar(&self, ajustes: &Ajustes) -> std::io::Result<()> {
        let mut perfil = Perfil::default();
        let mut estados = BTreeMap::new();
        for (ajuste, estado) in ajustes.valores() {
            perfil.poner(ajuste);
            estados.insert(ajuste.clave(), estado);
        }
        let curvas = ajustes
            .curvas()
            .nombres()
            .into_iter()
            .filter_map(|n| ajustes.curvas().curva(n).map(|c| (n.to_string(), c)))
            .collect();
        let archivo = ArchivoPerfiles {
            version: VERSION,
            perfil_activo: PERFIL_INICIAL.into(),
            perfiles: BTreeMap::from([(PERFIL_INICIAL.into(), perfil)]),
            curvas,
        };
        escribir_atomico(&self.perfiles, &a_json(&archivo)?)?;
        escribir_atomico(
            &self.estado,
            &a_json(&ArchivoEstado {
                version: VERSION,
                estados,
            })?,
        )
    }
}

/// JSON con sangría, con el error como `io::Error`.
fn a_json(valor: &impl Serialize) -> std::io::Result<String> {
    serde_json::to_string_pretty(valor).map_err(std::io::Error::other)
}

impl Perfil {
    /// Los valores del perfil que están dentro de rango; los demás no se cargan.
    fn ajustes(&self) -> Vec<Setting> {
        let ecualizador = self.ecualizador.as_ref().and_then(|e| match e {
            Ecualizador::Preset { numero } if *numero < 5 => {
                Some(Setting::EqualizerPreset(*numero))
            }
            Ecualizador::Curva { bandas } if curva_valida(bandas) => {
                Some(Setting::EqualizerCurve(*bandas))
            }
            _ => None,
        });
        [
            ecualizador,
            self.sidetone.filter(|n| *n <= 9).map(Setting::Sidetone),
            self.apagado_automatico
                .filter(|m| *m <= 90)
                .map(Setting::InactiveTime),
            self.luces.map(Setting::Lights),
            self.avisos_de_voz.map(Setting::VoicePrompts),
            self.led_microfono.and_then(led_de_silencio),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    fn poner(&mut self, ajuste: Setting) {
        match ajuste {
            Setting::EqualizerPreset(numero) => {
                self.ecualizador = Some(Ecualizador::Preset { numero });
            }
            Setting::EqualizerCurve(bandas) => {
                self.ecualizador = Some(Ecualizador::Curva { bandas });
            }
            Setting::Sidetone(n) => self.sidetone = Some(n),
            Setting::InactiveTime(m) => self.apagado_automatico = Some(m),
            Setting::Lights(on) => self.luces = Some(on),
            Setting::VoicePrompts(on) => self.avisos_de_voz = Some(on),
            Setting::MicMuteLed(on) => self.led_microfono = Some(u8::from(on)),
        }
    }
}

/// `perfiles.json`.
#[derive(Debug, Serialize, Deserialize)]
struct ArchivoPerfiles {
    version: u32,
    perfil_activo: String,
    perfiles: BTreeMap<String, Perfil>,
    #[serde(default)]
    curvas: BTreeMap<String, Curva>,
}

/// Los valores de un perfil. Un ajuste sin valor no se ha elegido nunca.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Perfil {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ecualizador: Option<Ecualizador>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sidetone: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    apagado_automatico: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    luces: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    avisos_de_voz: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    led_microfono: Option<u8>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum Ecualizador {
    Preset { numero: u8 },
    Curva { bandas: Curva },
}

/// `estado.json`.
#[derive(Debug, Serialize, Deserialize)]
struct ArchivoEstado {
    version: u32,
    estados: BTreeMap<Clave, Estado>,
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    /// Una carpeta temporal propia de cada prueba, que se borra al terminar.
    pub(crate) struct Carpeta(pub(crate) PathBuf);

    impl Carpeta {
        pub(crate) fn nueva() -> Self {
            static CONTADOR: AtomicUsize = AtomicUsize::new(0);
            let ruta = std::env::temp_dir().join(format!(
                "g522-almacen-{}-{}",
                std::process::id(),
                CONTADOR.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&ruta).unwrap();
            Self(ruta)
        }

        pub(crate) fn almacen(&self) -> Almacen {
            Almacen::en(self.0.join("config"), self.0.join("estado"))
        }
    }

    impl Drop for Carpeta {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn algunos_ajustes() -> Ajustes {
        let mut ajustes = Ajustes::default();
        ajustes.poner(Setting::EqualizerPreset(4), Estado::Aplicado);
        ajustes.poner(Setting::InactiveTime(30), Estado::Aplicado);
        ajustes.poner(Setting::Lights(false), Estado::Pendiente);
        ajustes.poner(Setting::Sidetone(3), Estado::Aplicado);
        ajustes
            .curvas_mut()
            .guardar("Cine", [1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.5, 0.0, 6.0])
            .unwrap();
        ajustes
    }

    #[test]
    fn sin_archivos_todo_queda_sin_aplicar() {
        let carpeta = Carpeta::nueva();
        assert_eq!(carpeta.almacen().cargar(), Ajustes::default());
    }

    #[test]
    fn lo_guardado_se_vuelve_a_cargar() {
        let carpeta = Carpeta::nueva();
        let ajustes = algunos_ajustes();
        carpeta.almacen().guardar(&ajustes).unwrap();
        assert_eq!(carpeta.almacen().cargar(), ajustes);
    }

    #[test]
    fn una_curva_elegida_tambien_se_conserva() {
        let carpeta = Carpeta::nueva();
        let mut ajustes = Ajustes::default();
        ajustes.poner(Setting::EqualizerCurve([0.5; 10]), Estado::Aplicado);
        carpeta.almacen().guardar(&ajustes).unwrap();
        assert_eq!(carpeta.almacen().cargar(), ajustes);
    }

    #[test]
    fn los_valores_van_en_el_perfil_predeterminado_con_su_version() {
        let carpeta = Carpeta::nueva();
        carpeta.almacen().guardar(&algunos_ajustes()).unwrap();
        let texto = std::fs::read_to_string(carpeta.0.join("config/perfiles.json")).unwrap();
        let json: serde_json::Value = serde_json::from_str(&texto).unwrap();
        assert_eq!(json["version"], 1);
        assert_eq!(json["perfil_activo"], PERFIL_INICIAL);
        assert_eq!(json["perfiles"][PERFIL_INICIAL]["apagado_automatico"], 30);
        assert_eq!(json["curvas"]["Cine"][9], 6.0);
    }

    #[test]
    fn guardar_no_deja_archivos_temporales() {
        let carpeta = Carpeta::nueva();
        carpeta.almacen().guardar(&algunos_ajustes()).unwrap();
        for sub in ["config", "estado"] {
            let nombres: Vec<String> = std::fs::read_dir(carpeta.0.join(sub))
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            assert_eq!(nombres.len(), 1, "{sub}: {nombres:?}");
        }
    }

    #[test]
    fn un_archivo_danado_se_aparta_y_se_empieza_de_cero() {
        let carpeta = Carpeta::nueva();
        std::fs::create_dir_all(carpeta.0.join("config")).unwrap();
        std::fs::write(carpeta.0.join("config/perfiles.json"), "{ esto no es JSON").unwrap();
        assert_eq!(carpeta.almacen().cargar(), Ajustes::default());
        assert!(carpeta.0.join("config/perfiles.json.dañado").exists());
    }

    #[test]
    fn un_valor_fuera_de_rango_no_se_carga() {
        let carpeta = Carpeta::nueva();
        std::fs::create_dir_all(carpeta.0.join("config")).unwrap();
        std::fs::write(
            carpeta.0.join("config/perfiles.json"),
            r#"{"version":1,"perfil_activo":"Predeterminado","perfiles":{"Predeterminado":{"sidetone":12,"apagado_automatico":30}}}"#,
        )
        .unwrap();
        let ajustes = carpeta.almacen().cargar();
        assert_eq!(ajustes.valor(Clave::Sidetone), None);
        assert_eq!(
            ajustes.valor(Clave::ApagadoAutomatico),
            Some(Setting::InactiveTime(30))
        );
    }

    #[test]
    fn un_led_guardado_con_brillo_cuenta_como_encendido() {
        let carpeta = Carpeta::nueva();
        std::fs::create_dir_all(carpeta.0.join("config")).unwrap();
        let archivo = |led: u8| {
            format!(
                r#"{{"version":1,"perfil_activo":"Predeterminado","perfiles":{{"Predeterminado":{{"led_microfono":{led}}}}}}}"#
            )
        };
        for (guardado, esperado) in [
            (3, Some(true)),
            (1, Some(true)),
            (0, Some(false)),
            (7, None),
        ] {
            std::fs::write(carpeta.0.join("config/perfiles.json"), archivo(guardado)).unwrap();
            assert_eq!(
                carpeta.almacen().cargar().valor(Clave::LedMicrofono),
                esperado.map(Setting::MicMuteLed),
                "guardado {guardado}"
            );
        }
    }

    #[test]
    fn sin_estado_guardado_un_valor_queda_pendiente() {
        let carpeta = Carpeta::nueva();
        carpeta.almacen().guardar(&algunos_ajustes()).unwrap();
        std::fs::remove_file(carpeta.0.join("estado/estado.json")).unwrap();
        let ajustes = carpeta.almacen().cargar();
        assert_eq!(ajustes.estado(Clave::ApagadoAutomatico), Estado::Pendiente);
    }

    #[test]
    fn las_carpetas_xdg_salen_de_las_variables_o_de_home() {
        let home = Path::new("/home/ana");
        assert_eq!(
            carpetas_xdg(Some(home), None, None),
            Some((
                PathBuf::from("/home/ana/.config/g522-control"),
                PathBuf::from("/home/ana/.local/state/g522-control")
            ))
        );
        assert_eq!(
            carpetas_xdg(Some(home), Some(Path::new("/x/c")), Some(Path::new("/x/e"))),
            Some((
                PathBuf::from("/x/c/g522-control"),
                PathBuf::from("/x/e/g522-control")
            ))
        );
        assert_eq!(carpetas_xdg(None, None, None), None);
    }
}
