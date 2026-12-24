//! Guardar y cargar los ajustes entre sesiones (FR-25), con el formato de `docs/architecture.md`
//! ("Data"): los valores y las curvas en `~/.config/g522-control/perfiles.json`, y el estado de
//! cada ajuste en `~/.local/state/g522-control/estado.json`. Se escribe de forma atómica
//! (NFR-10): archivo temporal, `fsync` y renombrar.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ajustes::{Ajustes, Estado, PerfilGuardado};
use crate::ecualizador::{Curva, CurvaPropia};
use crate::parametrico::{FRECUENCIA_MAX, FRECUENCIA_MIN, Filtro, Parametrico, Q_MAX, Q_MIN};
use crate::settings::{Clave, Setting};
use crate::textos::{Idioma, Texto};

/// La versión del formato de los archivos.
pub const VERSION: u32 = 1;
pub use crate::ajustes::PERFIL_INICIAL;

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
        let guardado = leer::<ArchivoEstado>(&self.estado);
        // El idioma vale aunque todavía no haya perfiles (FR-48).
        ajustes.poner_idioma(guardado.as_ref().map(|e| e.idioma).unwrap_or_default());
        let Some(archivo) = leer::<ArchivoPerfiles>(&self.perfiles) else {
            return ajustes;
        };
        let vista_parametrica = guardado.as_ref().is_some_and(|e| e.vista_parametrica);
        let estados = guardado.map(|e| e.estados).unwrap_or_default();
        if let Some(perfil) = archivo.perfiles.get(&archivo.perfil_activo) {
            // Primero el último valor de 10 bandas; si el activo es de bandas, lo sustituye.
            if let Some(bandas) = perfil
                .ultimo_de_bandas
                .as_ref()
                .and_then(Ecualizador::a_ajuste)
            {
                ajustes.recordar_bandas(bandas);
            }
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
        if archivo.perfiles.contains_key(&archivo.perfil_activo) {
            ajustes.poner_perfil_activo(Some(archivo.perfil_activo.clone()));
        }
        for (nombre, perfil) in &archivo.perfiles {
            if *nombre != archivo.perfil_activo {
                ajustes.poner_otro_perfil(nombre, perfil.guardado());
            }
        }
        // Un ajuste paramétrico solo se puede ver en la vista paramétrica.
        let parametrico = crate::ecualizador::es_parametrico(ajustes.valor(Clave::Ecualizador));
        ajustes.poner_vista(vista_parametrica || parametrico);
        for (nombre, guardada) in archivo.curvas {
            let propia = match guardada {
                CurvaGuardada::Bandas(curva) => {
                    curva_valida(&curva).then_some(CurvaPropia::Bandas(curva))
                }
                CurvaGuardada::Parametrica { filtros } => {
                    filtros_validos(&filtros).map(CurvaPropia::Parametrica)
                }
            };
            if let Some(propia) = propia {
                let _ = ajustes.curvas_mut().guardar(&nombre, propia);
            }
        }
        ajustes
    }

    /// Guarda los ajustes, de forma atómica (NFR-10).
    pub fn guardar(&self, ajustes: &Ajustes) -> std::io::Result<()> {
        let (archivo, estados) = archivo_de_perfiles(ajustes);
        escribir_atomico(&self.perfiles, &a_json(&archivo)?)?;
        escribir_atomico(
            &self.estado,
            &a_json(&ArchivoEstado {
                version: VERSION,
                estados,
                vista_parametrica: ajustes.vista_parametrica(),
                idioma: ajustes.idioma(),
            })?,
        )
    }
}

/// Exporta todos los perfiles y las curvas propias a `ruta`, con el formato de `perfiles.json`
/// (FR-32).
pub fn exportar(ajustes: &Ajustes, ruta: &Path) -> std::io::Result<()> {
    let (archivo, _) = archivo_de_perfiles(ajustes);
    escribir_atomico(ruta, &a_json(&archivo)?)
}

/// Por qué no se puede importar un archivo.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErrorDeImportacion {
    #[error("No se puede leer el archivo: {0}")]
    NoSeLee(String),
    #[error(
        "El archivo no es válido: está dañado o trae valores fuera de rango. No se ha añadido ni cambiado ningún perfil."
    )]
    NoEsValido,
}

impl ErrorDeImportacion {
    /// Lo que se le dice al usuario, en su idioma.
    pub fn texto(&self, idioma: Idioma) -> String {
        match self {
            Self::NoSeLee(motivo) => Texto::ArchivoNoSeLee.con(idioma, &[motivo]),
            Self::NoEsValido => Texto::ArchivoNoValido.en(idioma).into(),
        }
    }
}

/// Lee los perfiles de un archivo exportado. Si está dañado o trae algún valor fuera de rango, se
/// rechaza entero (FR-33).
pub fn importar(ruta: &Path) -> Result<Vec<(String, PerfilGuardado)>, ErrorDeImportacion> {
    let texto =
        std::fs::read_to_string(ruta).map_err(|e| ErrorDeImportacion::NoSeLee(e.to_string()))?;
    let archivo: ArchivoPerfiles =
        serde_json::from_str(&texto).map_err(|_| ErrorDeImportacion::NoEsValido)?;
    let curvas_validas = archivo.curvas.values().all(|curva| match curva {
        CurvaGuardada::Bandas(bandas) => curva_valida(bandas),
        CurvaGuardada::Parametrica { filtros } => filtros_validos(filtros).is_some(),
    });
    if !curvas_validas || !archivo.perfiles.values().all(Perfil::es_valido) {
        return Err(ErrorDeImportacion::NoEsValido);
    }
    Ok(archivo
        .perfiles
        .iter()
        .map(|(nombre, perfil)| (nombre.clone(), perfil.guardado()))
        .collect())
}

/// `perfiles.json` con todos los perfiles, y el estado de los ajustes del activo.
fn archivo_de_perfiles(ajustes: &Ajustes) -> (ArchivoPerfiles, BTreeMap<Clave, Estado>) {
    {
        let mut perfil = Perfil::default();
        let mut estados = BTreeMap::new();
        for (ajuste, estado) in ajustes.valores() {
            perfil.poner(ajuste);
            estados.insert(ajuste.clave(), estado);
        }
        perfil.ultimo_de_bandas = ajustes.ultima_de_bandas().and_then(Ecualizador::desde);
        let curvas = ajustes
            .curvas()
            .nombres()
            .into_iter()
            .filter_map(|n| {
                let guardada = match ajustes.curvas().curva(n)? {
                    CurvaPropia::Bandas(curva) => CurvaGuardada::Bandas(curva),
                    CurvaPropia::Parametrica(filtros) => CurvaGuardada::Parametrica {
                        filtros: filtros.map(FiltroGuardado::from),
                    },
                };
                Some((n.to_string(), guardada))
            })
            .collect();
        let activo = ajustes
            .perfil_activo()
            .unwrap_or(Texto::PerfilInicial.en(ajustes.idioma()))
            .to_string();
        let mut perfiles = BTreeMap::from([(activo.clone(), perfil)]);
        for (nombre, guardado) in ajustes.otros_perfiles() {
            perfiles.insert(nombre.to_string(), Perfil::desde(guardado));
        }
        let archivo = ArchivoPerfiles {
            version: VERSION,
            perfil_activo: activo,
            perfiles,
            curvas,
        };
        (archivo, estados)
    }
}

/// JSON con sangría, con el error como `io::Error`.
fn a_json(valor: &impl Serialize) -> std::io::Result<String> {
    serde_json::to_string_pretty(valor).map_err(std::io::Error::other)
}

impl Perfil {
    /// Si todos los valores del perfil están dentro de rango (para importar, FR-33).
    fn es_valido(&self) -> bool {
        let ecualizador_valido =
            |e: &Option<Ecualizador>| e.as_ref().is_none_or(|e| e.a_ajuste().is_some());
        ecualizador_valido(&self.ecualizador)
            && ecualizador_valido(&self.ultimo_de_bandas)
            && self.sidetone.is_none_or(|n| n <= 9)
            && self.apagado_automatico.is_none_or(|m| m <= 90)
            && self.led_microfono.is_none_or(|n| n <= 3)
    }

    /// Un perfil que no es el activo, para guardarlo.
    fn desde(guardado: &PerfilGuardado) -> Self {
        let mut perfil = Self::default();
        for ajuste in guardado.valores.values() {
            perfil.poner(*ajuste);
        }
        perfil.ultimo_de_bandas = guardado.ultima_de_bandas.and_then(Ecualizador::desde);
        perfil
    }

    /// El perfil cargado como uno que no es el activo.
    fn guardado(&self) -> PerfilGuardado {
        PerfilGuardado {
            valores: self.ajustes().into_iter().map(|a| (a.clave(), a)).collect(),
            ultima_de_bandas: self
                .ultimo_de_bandas
                .as_ref()
                .and_then(Ecualizador::a_ajuste),
        }
    }

    /// Los valores del perfil que están dentro de rango; los demás no se cargan.
    fn ajustes(&self) -> Vec<Setting> {
        let ecualizador = self.ecualizador.as_ref().and_then(Ecualizador::a_ajuste);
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
            Setting::EqualizerPreset(_)
            | Setting::EqualizerCurve(_)
            | Setting::EqualizerParametric(_) => self.ecualizador = Ecualizador::desde(ajuste),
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
    curvas: BTreeMap<String, CurvaGuardada>,
}

/// Una curva propia guardada: las 10 ganancias de una curva de bandas, o los 10 filtros de un
/// ajuste paramétrico.
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum CurvaGuardada {
    Bandas(Curva),
    Parametrica { filtros: [FiltroGuardado; 10] },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct FiltroGuardado {
    frecuencia: u16,
    ganancia: f32,
    q: f32,
}

impl From<Filtro> for FiltroGuardado {
    fn from(f: Filtro) -> Self {
        Self {
            frecuencia: f.frecuencia,
            ganancia: f.ganancia,
            q: f.q,
        }
    }
}

/// Los filtros guardados, si todos están dentro de los límites (FR-42).
fn filtros_validos(filtros: &[FiltroGuardado; 10]) -> Option<Parametrico> {
    let validos = filtros.iter().all(|f| {
        (FRECUENCIA_MIN..=FRECUENCIA_MAX).contains(&f.frecuencia)
            && f.ganancia.is_finite()
            && (-6.0..=6.0).contains(&f.ganancia)
            && f.q.is_finite()
            && (Q_MIN..=Q_MAX).contains(&f.q)
    });
    validos.then(|| {
        filtros.map(|f| Filtro {
            frecuencia: f.frecuencia,
            ganancia: f.ganancia,
            q: f.q,
        })
    })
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
    /// El último valor de 10 bandas, para volver a él desde el paramétrico (RULE-20).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ultimo_de_bandas: Option<Ecualizador>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum Ecualizador {
    Preset { numero: u8 },
    Curva { bandas: Curva },
    Parametrico { filtros: [FiltroGuardado; 10] },
}

impl Ecualizador {
    fn desde(ajuste: Setting) -> Option<Self> {
        match ajuste {
            Setting::EqualizerPreset(numero) => Some(Self::Preset { numero }),
            Setting::EqualizerCurve(bandas) => Some(Self::Curva { bandas }),
            Setting::EqualizerParametric(filtros) => Some(Self::Parametrico {
                filtros: filtros.map(FiltroGuardado::from),
            }),
            _ => None,
        }
    }

    /// El ajuste guardado, si está dentro de rango.
    fn a_ajuste(&self) -> Option<Setting> {
        match self {
            Self::Preset { numero } if *numero < 5 => Some(Setting::EqualizerPreset(*numero)),
            Self::Curva { bandas } if curva_valida(bandas) => {
                Some(Setting::EqualizerCurve(*bandas))
            }
            Self::Parametrico { filtros } => {
                filtros_validos(filtros).map(Setting::EqualizerParametric)
            }
            _ => None,
        }
    }
}

/// `estado.json`.
#[derive(Debug, Serialize, Deserialize)]
struct ArchivoEstado {
    version: u32,
    estados: BTreeMap<Clave, Estado>,
    /// La vista del ecualizador que eligió el usuario (RULE-19).
    #[serde(default)]
    vista_parametrica: bool,
    /// El idioma de la interfaz (FR-48); sin él, español (RULE-22).
    #[serde(default)]
    idioma: Idioma,
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[test]
    fn el_error_de_importar_se_lee_en_los_dos_idiomas() {
        assert_eq!(
            ErrorDeImportacion::NoEsValido.texto(Idioma::Espanol),
            ErrorDeImportacion::NoEsValido.to_string()
        );
        assert!(
            ErrorDeImportacion::NoEsValido
                .texto(Idioma::Ingles)
                .starts_with("The file is not valid")
        );
    }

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
        ajustes.poner_perfil_activo(Some(PERFIL_INICIAL.into()));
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
        ajustes.poner_perfil_activo(Some(PERFIL_INICIAL.into()));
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

    fn un_parametrico() -> crate::parametrico::Parametrico {
        crate::parametrico::con_filtro(
            crate::parametrico::desde_bandas([0.0; 10]),
            2,
            180.0,
            4.0,
            1.4,
        )
    }

    #[test]
    fn un_parametrico_elegido_se_conserva() {
        let carpeta = Carpeta::nueva();
        let mut ajustes = Ajustes::default();
        ajustes.poner_perfil_activo(Some(PERFIL_INICIAL.into()));
        ajustes.poner(
            Setting::EqualizerParametric(un_parametrico()),
            Estado::Aplicado,
        );
        carpeta.almacen().guardar(&ajustes).unwrap();
        assert_eq!(carpeta.almacen().cargar(), ajustes);
    }

    #[test]
    fn una_curva_propia_parametrica_se_conserva() {
        let carpeta = Carpeta::nueva();
        let mut ajustes = algunos_ajustes();
        ajustes
            .curvas_mut()
            .guardar("Voz clara", un_parametrico())
            .unwrap();
        carpeta.almacen().guardar(&ajustes).unwrap();
        assert_eq!(carpeta.almacen().cargar(), ajustes);
    }

    #[test]
    fn el_ultimo_valor_de_bandas_se_conserva_con_el_parametrico_activo() {
        let carpeta = Carpeta::nueva();
        let mut ajustes = Ajustes::default();
        ajustes.poner(Setting::EqualizerCurve([1.0; 10]), Estado::Aplicado);
        ajustes.poner(
            Setting::EqualizerParametric(un_parametrico()),
            Estado::Aplicado,
        );
        carpeta.almacen().guardar(&ajustes).unwrap();
        assert_eq!(
            carpeta.almacen().cargar().de_vuelta_a_bandas(),
            Setting::EqualizerCurve([1.0; 10])
        );
    }

    #[test]
    fn un_filtro_fuera_de_rango_no_se_carga() {
        let carpeta = Carpeta::nueva();
        std::fs::create_dir_all(carpeta.0.join("config")).unwrap();
        let filtros: Vec<String> = (0..10)
            .map(|i| {
                let frecuencia = if i == 3 { 30_000 } else { 1000 };
                format!("{{\"frecuencia\":{frecuencia},\"ganancia\":0.0,\"q\":0.7}}")
            })
            .collect();
        let json = format!(
            "{{\"version\":1,\"perfil_activo\":\"Predeterminado\",\"perfiles\":{{\"Predeterminado\":{{\"ecualizador\":{{\"tipo\":\"parametrico\",\"filtros\":[{}]}}}}}}}}",
            filtros.join(",")
        );
        std::fs::write(carpeta.0.join("config/perfiles.json"), json).unwrap();
        assert_eq!(carpeta.almacen().cargar().valor(Clave::Ecualizador), None);
    }

    #[test]
    fn los_perfiles_se_conservan() {
        let carpeta = Carpeta::nueva();
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::Sidetone(3));
        ajustes.crear_perfil("Juegos").unwrap();
        ajustes.elegir(Setting::EqualizerPreset(3));
        carpeta.almacen().guardar(&ajustes).unwrap();
        let cargados = carpeta.almacen().cargar();
        assert_eq!(cargados.perfil_activo(), Some("Juegos"));
        assert_eq!(cargados.nombres_de_perfiles(), ["Juegos", PERFIL_INICIAL]);
        assert_eq!(
            cargados.ajustes_de_perfil(PERFIL_INICIAL),
            Some(vec![Setting::Sidetone(3)])
        );
        assert_eq!(cargados, ajustes);
    }

    #[test]
    fn el_idioma_elegido_se_conserva_aunque_no_haya_perfiles() {
        let carpeta = Carpeta::nueva();
        let mut ajustes = Ajustes::default();
        ajustes.poner_idioma(Idioma::Ingles);
        carpeta.almacen().guardar(&ajustes).unwrap();
        std::fs::remove_file(carpeta.0.join("config/perfiles.json")).unwrap();
        assert_eq!(carpeta.almacen().cargar().idioma(), Idioma::Ingles);
    }

    #[test]
    fn la_vista_elegida_se_conserva() {
        let carpeta = Carpeta::nueva();
        let mut ajustes = algunos_ajustes();
        ajustes.poner_vista(true);
        carpeta.almacen().guardar(&ajustes).unwrap();
        assert!(carpeta.almacen().cargar().vista_parametrica());
    }

    fn con_dos_perfiles() -> Ajustes {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::Sidetone(2));
        ajustes.crear_perfil("Cine").unwrap();
        ajustes.crear_perfil("Juegos").unwrap();
        ajustes.elegir(Setting::EqualizerPreset(3));
        ajustes
    }

    #[test]
    fn lo_exportado_se_puede_importar() {
        let carpeta = Carpeta::nueva();
        let ruta = carpeta.0.join("perfiles-g522.json");
        exportar(&con_dos_perfiles(), &ruta).unwrap();
        let importados = importar(&ruta).unwrap();
        let nombres: Vec<&str> = importados.iter().map(|(n, _)| n.as_str()).collect();
        // El primer cambio creó "Predeterminado" (RULE-11).
        assert_eq!(nombres, ["Cine", "Juegos", PERFIL_INICIAL]);
        assert_eq!(
            importados[1].1.valores.get(&Clave::Ecualizador),
            Some(&Setting::EqualizerPreset(3))
        );
    }

    #[test]
    fn un_archivo_con_un_valor_fuera_de_rango_se_rechaza_entero() {
        let carpeta = Carpeta::nueva();
        let ruta = carpeta.0.join("raro.json");
        let json = serde_json::json!({
            "version": 1,
            "perfil_activo": "A",
            "perfiles": { "A": { "sidetone": 3 }, "B": { "sidetone": 200 } }
        });
        std::fs::write(&ruta, json.to_string()).unwrap();
        assert_eq!(importar(&ruta), Err(ErrorDeImportacion::NoEsValido));
    }

    #[test]
    fn un_archivo_danado_o_que_no_existe_no_se_importa() {
        let carpeta = Carpeta::nueva();
        let ruta = carpeta.0.join("roto.json");
        std::fs::write(&ruta, "{ esto no es JSON").unwrap();
        assert_eq!(importar(&ruta), Err(ErrorDeImportacion::NoEsValido));
        assert!(matches!(
            importar(&carpeta.0.join("no-existe.json")),
            Err(ErrorDeImportacion::NoSeLee(_))
        ));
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
