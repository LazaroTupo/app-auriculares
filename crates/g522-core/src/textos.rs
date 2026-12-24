//! Los textos de la interfaz en español y en inglés (FT-07, ADR-0004). Cada texto se escribe en
//! los dos idiomas a la vez: la macro `catalogo!` no admite uno sin el otro.

use serde::{Deserialize, Serialize};

/// El idioma de la interfaz (FR-45). Mientras no se elija, español (RULE-22).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Idioma {
    #[default]
    Espanol,
    Ingles,
}

impl Idioma {
    pub const TODOS: [Idioma; 2] = [Idioma::Espanol, Idioma::Ingles];

    /// El nombre del idioma, escrito en su propia lengua: "Español" o "English".
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Espanol => "Español",
            Self::Ingles => "English",
        }
    }

    /// Un número con `decimales` decimales: con coma en español y con punto en inglés (RULE-24).
    pub fn numero(self, valor: f64, decimales: usize) -> String {
        let texto = format!("{valor:.decimales$}");
        match self {
            Self::Espanol => texto.replace('.', ","),
            Self::Ingles => texto,
        }
    }
}

macro_rules! catalogo {
    ($($clave:ident => $es:literal, $en:literal;)*) => {
        /// Cada texto visible de la aplicación.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Texto {
            $($clave,)*
        }

        impl Texto {
            /// Todos los textos, para recorrerlos en las pruebas (NFR-17).
            pub const TODOS: &'static [Texto] = &[$(Texto::$clave,)*];

            /// El texto en ese idioma, tal cual: con `{0}`, `{1}`… si lleva datos.
            pub fn en(self, idioma: Idioma) -> &'static str {
                match (self, idioma) {
                    $(
                        (Texto::$clave, Idioma::Espanol) => $es,
                        (Texto::$clave, Idioma::Ingles) => $en,
                    )*
                }
            }
        }
    };
}

catalogo! {
    // Ventana: secciones y filas (`docs/ui/style-guide.md`).
    Ecualizador => "Ecualizador", "Equalizer";
    VistaBandas => "10 _bandas", "10 _bands";
    VistaParametrica => "Pa_ramétrico", "Pa_rametric";
    PresetOCurva => "_Preset o curva", "_Preset or curve";
    EligeUnPreset => "Elige un preset", "Choose a preset";
    GuardarCurvaBoton => "_Guardar curva…", "_Save curve…";
    BandaDe => "Banda de {0}", "{0} band";
    EjeDeBandas => "Hz · de −6 a +6 dB", "Hz · from −6 to +6 dB";
    Microfono => "Micrófono", "Microphone";
    Sidetone => "_Sidetone (te oyes al hablar)", "_Sidetone (hear yourself talk)";
    LedDeSilencio => "LED de silencio del _micrófono", "_Microphone mute LED";
    EnergiaLucesYVoz => "Energía, luces y voz", "Power, lights and voice";
    ApagadoAutomatico => "_Apagado automático", "_Automatic shutdown";
    MinutosNunca => "min (0 = nunca)", "min (0 = never)";
    Luces => "_Luces", "_Lights";
    NotaDeLuces => "Al encenderlas vuelve el aspecto por defecto de G HUB.", "Turning them on brings back the default G HUB look.";
    AvisosDeVoz => "Avisos de _voz", "_Voice prompts";
    Aplicacion => "Aplicación", "Application";
    IdiomaDeLaInterfaz => "_Idioma", "_Language";
    Aplicando => "Aplicando…", "Applying…";

    // Estado de cada ajuste (FR-24).
    SinAplicar => "Sin aplicar", "Not applied";
    Pendiente => "Pendiente", "Pending";
    Aplicado => "Aplicado", "Applied";

    // Estado de los auriculares, debajo del título.
    Conectados => "Conectados · {0} %", "Connected · {0} %";
    ConectadosCargando => "Conectados · {0} % · cargando", "Connected · {0} % · charging";
    Apagados => "Apagados", "Off";
    SinReceptor => "Sin receptor", "No receiver";

    // Menú de perfiles de la barra de título.
    SinPerfil => "Sin perfil", "No profile";
    PerfilActivo => "Perfil activo", "Active profile";
    Perfiles => "Perfiles", "Profiles";
    GuardarComoPerfilNuevoMenu => "Guardar como perfil nuevo…", "Save as new profile…";
    RenombrarPerfilMenu => "Renombrar perfil…", "Rename profile…";
    ExportarPerfilesMenu => "Exportar perfiles…", "Export profiles…";
    ImportarPerfilesMenu => "Importar perfiles…", "Import profiles…";
    BorrarElPerfil => "Borrar «{0}»", "Delete “{0}”";
    PreguntaBorrarPerfil => "¿Borrar el perfil «{0}»?", "Delete the profile “{0}”?";
    DetalleBorrarPerfil => "Sus ajustes se pierden. El perfil activo no cambia.", "Its settings are lost. The active profile does not change.";
    TituloRenombrarPerfil => "Renombrar perfil", "Rename profile";
    NuevoNombreDelPerfil => "Nuevo nombre para el perfil «{0}».", "New name for the profile “{0}”.";
    TituloGuardarPerfil => "Guardar como perfil nuevo", "Save as new profile";
    ExplicacionGuardarPerfil => "Guarda los ajustes de ahora con un nombre. El perfil nuevo queda activo.", "Saves the current settings with a name. The new profile becomes active.";
    TituloExportarPerfiles => "Exportar perfiles", "Export profiles";
    TituloImportarPerfiles => "Importar perfiles", "Import profiles";
    FiltroDePerfiles => "Perfiles de G522 Control (JSON)", "G522 Control profiles (JSON)";
    PerfilInicial => "Predeterminado", "Default";
    PerfilImportado => "Perfil importado", "Imported profile";

    // Curvas propias del ecualizador.
    TituloGuardarCurva => "Guardar curva", "Save curve";
    ExplicacionGuardarCurva => "Guarda la curva actual del ecualizador con un nombre, para elegirla después.", "Saves the current equalizer curve with a name, to choose it later.";
    TituloRenombrarCurva => "Renombrar curva", "Rename curve";
    NuevoNombreDeLaCurva => "Nuevo nombre para la curva «{0}».", "New name for the curve “{0}”.";
    PreguntaBorrarCurva => "¿Borrar la curva «{0}»?", "Delete the curve “{0}”?";
    DetalleBorrarCurva => "El sonido de los auriculares no cambia: la curva solo deja de estar en la lista.", "The headset sound does not change: the curve is only removed from the list.";
    RenombrarCurvaMenu => "Renombrar curva…", "Rename curve…";
    BorrarCurvaMenu => "Borrar curva", "Delete curve";
    MenuDeLaCurva => "Renombrar o borrar la curva propia", "Rename or delete the custom curve";
    PresetNumero => "Preset {0}", "Preset {0}";
    CurvaPropia => "Curva propia: {0}", "Custom curve: {0}";
    CurvaPropiaParametrica => "Curva propia: {0} (paramétrica)", "Custom curve: {0} (parametric)";
    CurvaAMano => "Curva ajustada a mano (sin guardar)", "Hand-tuned curve (not saved)";
    ParametricoAMano => "Ajuste paramétrico a mano (sin guardar)", "Hand-tuned parametric setting (not saved)";

    // Editor del paramétrico.
    CurvaDelParametrico => "Curva del ecualizador paramétrico. Los filtros se ajustan también con los campos de debajo", "Parametric equalizer curve. The filters can also be adjusted with the fields below";
    Filtro => "_Filtro", "_Filter";
    FrecuenciaDelFiltro => "Frecuencia del filtro en Hz", "Filter frequency in Hz";
    GananciaDelFiltro => "Ganancia del filtro en dB", "Filter gain in dB";
    QDelFiltro => "Q del filtro (el ancho)", "Filter Q (the width)";
    NotaDelEditor => "Arrastra un punto o escribe sus valores. Discontinua: el filtro elegido. Continua: todos juntos.", "Drag a point or type its values. Dashed: the chosen filter. Solid: all together.";

    // Botones de los diálogos.
    Cancelar => "Cancelar", "Cancel";
    Borrar => "Borrar", "Delete";
    Aceptar => "Aceptar", "OK";
    Guardar => "Guardar", "Save";
    Renombrar => "Renombrar", "Rename";
    Exportar => "Exportar", "Export";
    Importar => "Importar", "Import";
    VentanaCerrada => "La ventana ya no existe.", "The window no longer exists.";

    // Nombres que no son válidos (FR-16, FR-26).
    EscribeUnNombre => "Escribe un nombre.", "Type a name.";
    CurvaRepetida => "Ya hay una curva con ese nombre.", "There is already a curve with that name.";
    PerfilRepetido => "Ya hay un perfil con ese nombre.", "There is already a profile with that name.";
    PerfilActivoNoSeBorra => "Es el perfil activo: antes de borrarlo, activa otro.", "It is the active profile: activate another one before deleting it.";
    PerfilNoExiste => "Ese perfil no existe.", "That profile does not exist.";

    // Exportar e importar (FR-32, FR-33).
    ExportadosTitulo => "Perfiles exportados", "Profiles exported";
    ExportadosDetalle => "Se guardaron en {0}.", "They were saved in {0}.";
    ExportarFalloTitulo => "No se pudieron exportar los perfiles", "The profiles could not be exported";
    ExportarFalloDetalle => "No se puede escribir {0}: {1}", "Cannot write {0}: {1}";
    ImportarFalloTitulo => "No se pudieron importar los perfiles", "The profiles could not be imported";
    ArchivoNoSeLee => "No se puede leer el archivo: {0}", "Cannot read the file: {0}";
    ArchivoNoValido => "El archivo no es válido: está dañado o trae valores fuera de rango. No se ha añadido ni cambiado ningún perfil.", "The file is not valid: it is damaged or has out-of-range values. No profile was added or changed.";
    NingunPerfilTitulo => "No se importó ningún perfil", "No profile was imported";
    NingunPerfilDetalle => "El archivo no trae ningún perfil.", "The file has no profiles.";
    ImportadosTitulo => "Perfiles importados", "Profiles imported";
    ImportadoUno => "Se importó el perfil {0}.", "The profile {0} was imported.";
    ImportadosVarios => "Se importaron {0} perfiles: {1}.", "{0} profiles were imported: {1}.";

    // Ajustes que no se aplicaron al volver a aplicar el perfil (FR-39).
    NoAplicadosTitulo => "Ajustes sin aplicar", "Settings not applied";
    NoAplicadoUno => "{0} no se aplicó. Queda pendiente y se volverá a aplicar al reconectar los auriculares.", "{0} was not applied. It remains pending and will be applied again when the headset reconnects.";
    NoAplicadosVarios => "{0} no se aplicaron. Quedan pendientes y se volverán a aplicar al reconectar los auriculares.", "{0} were not applied. They remain pending and will be applied again when the headset reconnects.";
    Y => "{0} y {1}", "{0} and {1}";
    NombreEcualizador => "el ecualizador", "the equalizer";
    NombreSidetone => "el sidetone", "the sidetone";
    NombreApagadoAutomatico => "el apagado automático", "the automatic shutdown";
    NombreLuces => "las luces", "the lights";
    NombreAvisosDeVoz => "los avisos de voz", "the voice prompts";
    NombreLedDeSilencio => "el LED de silencio del micrófono", "the microphone mute LED";

    // Avisos de batería (FR-12).
    BateriaBajaTitulo => "Batería de los auriculares por debajo del {0} %", "Headset battery below {0} %";
    BateriaBajaDetalle => "Los G522 están al {0} %. Ponlos a cargar.", "The G522 are at {0} %. Put them on charge.";

    // Bandeja (FR-07, FR-31, FR-41).
    SinLectura => "Sin lectura de batería", "No battery reading";
    AuricularesDesconectados => "Auriculares desconectados", "Headset disconnected";
    BateriaCargando => "Batería: {0} % (cargando)", "Battery: {0} % (charging)";
    Bateria => "Batería: {0} %", "Battery: {0} %";
    VolverAAplicar => "Volver a aplicar el perfil", "Reapply the profile";
    AbrirVentana => "Abrir G522 Control", "Open G522 Control";
    Salir => "Salir", "Quit";

    // Comprobación de headsetcontrol al arrancar (FR-01).
    HeadsetcontrolNoInstalado => "No se encuentra headsetcontrol. Instálalo desde su PPA: sudo add-apt-repository ppa:sapd/headsetcontrol && sudo apt install headsetcontrol", "headsetcontrol was not found. Install it from its PPA: sudo add-apt-repository ppa:sapd/headsetcontrol && sudo apt install headsetcontrol";
    HeadsetcontrolIncompatible => "Este headsetcontrol usa la versión {0} de su formato, incompatible con G522 Control, que necesita la 1.x. Actualiza G522 Control o vuelve a una versión anterior de headsetcontrol.", "This headsetcontrol uses version {0} of its format, which is not compatible with G522 Control: it needs 1.x. Update G522 Control or go back to an earlier version of headsetcontrol.";
    HeadsetcontrolInutilizable => "headsetcontrol no responde como se esperaba ({0}). Los controles quedan desactivados.", "headsetcontrol does not respond as expected ({0}). The controls are disabled.";
}

impl Texto {
    /// El texto con sus datos: `{0}`, `{1}`… se cambian por `datos`, en orden.
    pub fn con(self, idioma: Idioma, datos: &[&str]) -> String {
        datos
            .iter()
            .enumerate()
            .fold(self.en(idioma).to_string(), |texto, (i, dato)| {
                texto.replace(&format!("{{{i}}}"), dato)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Los huecos `{N}` de un texto.
    fn huecos(texto: &str) -> Vec<String> {
        let mut huecos: Vec<String> = texto
            .match_indices('{')
            .filter_map(|(i, _)| {
                texto[i..]
                    .find('}')
                    .map(|fin| texto[i..=i + fin].to_string())
            })
            .collect();
        huecos.sort();
        huecos
    }

    #[test]
    fn cada_texto_esta_en_los_dos_idiomas_con_los_mismos_datos() {
        for texto in Texto::TODOS {
            let (es, en) = (texto.en(Idioma::Espanol), texto.en(Idioma::Ingles));
            assert!(!es.trim().is_empty() && !en.trim().is_empty(), "{texto:?}");
            assert_eq!(huecos(es), huecos(en), "{texto:?}");
        }
    }

    #[test]
    fn ningun_texto_en_ingles_se_quedo_en_espanol() {
        for texto in Texto::TODOS {
            let en = texto.en(Idioma::Ingles);
            assert!(
                !en.contains(['á', 'é', 'í', 'ó', 'ú', 'ñ', '¿', '¡', '«', '»']),
                "{texto:?}: {en}"
            );
        }
    }

    #[test]
    fn los_datos_se_ponen_en_su_sitio() {
        assert_eq!(
            Texto::Conectados.con(Idioma::Ingles, &["47"]),
            "Connected · 47 %"
        );
        assert_eq!(
            Texto::ImportadosVarios.con(Idioma::Espanol, &["2", "Cine, Juegos (2)"]),
            "Se importaron 2 perfiles: Cine, Juegos (2)."
        );
        assert_eq!(Texto::Apagados.con(Idioma::Espanol, &[]), "Apagados");
    }

    #[test]
    fn los_numeros_siguen_el_idioma() {
        assert_eq!(Idioma::Espanol.numero(3.5, 1), "3,5");
        assert_eq!(Idioma::Ingles.numero(3.5, 1), "3.5");
        assert_eq!(Idioma::Ingles.numero(0.70, 1), "0.7");
        assert_eq!(Idioma::Espanol.numero(20.0, 0), "20");
    }

    #[test]
    fn cada_idioma_se_nombra_en_su_lengua() {
        assert_eq!(Idioma::TODOS.map(Idioma::nombre), ["Español", "English"]);
    }
}
