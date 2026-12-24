//! El coordinador: consulta a headsetcontrol a su ritmo, avisa cuando el icono tiene que cambiar
//! y, entre consulta y consulta, aplica lo que le pide la ventana (`docs/architecture.md`,
//! "Monitor de conexión" y "Aplicador").

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::ajustes::{Ajustes, ErrorDePerfil};
use crate::almacen::{self, Almacen, ErrorDeImportacion};
use crate::battery::{Aviso, Avisos, BatteryMonitor, TrayView};
use crate::connection::{Connection, EstadoDeLosAuriculares, Lectura};
use crate::ecualizador::{NombreInvalido, es_parametrico, propia_de};
use crate::engine::Engine;
use crate::settings::{Clave, Setting};
use crate::textos::{Idioma, Texto};

/// Con los auriculares conectados se consulta cada 1,5 s, para notar el apagado en ≤ 3 s (NFR-03).
pub const ESPERA_CONECTADOS: Duration = Duration::from_millis(1500);
/// Apagados o sin receptor, se consulta en bucle con 0,2 s de pausa (NFR-02).
pub const ESPERA_DESCONECTADOS: Duration = Duration::from_millis(200);

/// La hora, inyectable para que las pruebas no dependan del reloj.
pub trait Clock {
    fn now(&self) -> Instant;
}

/// El reloj de verdad.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

/// Lo que la ventana le pide al coordinador.
#[derive(Debug, Clone, PartialEq)]
pub enum Orden {
    /// Elegir un ajuste y enviarlo a los auriculares.
    Aplicar(Setting),
    /// Guardar la curva actual del ecualizador como curva propia (FR-16).
    GuardarCurva(String),
    RenombrarCurva {
        de: String,
        a: String,
    },
    BorrarCurva(String),
    /// Ver el ecualizador en la vista paramétrica (`true`) o en la de 10 bandas (RULE-19, RULE-20).
    CambiarVista(bool),
    /// Guardar los ajustes actuales como un perfil nuevo, que queda activo (FR-26).
    CrearPerfil(String),
    /// Activar un perfil y aplicar todos sus ajustes (FR-29).
    ActivarPerfil(String),
    RenombrarPerfil {
        de: String,
        a: String,
    },
    BorrarPerfil(String),
    /// Exportar todos los perfiles al archivo elegido (FR-32).
    Exportar(PathBuf),
    /// Importar los perfiles de un archivo exportado (FR-33).
    Importar(PathBuf),
    /// Volver a aplicar el perfil activo: al salir de suspensión (FR-40) o a mano desde la
    /// bandeja (FR-41).
    Reaplicar,
    /// Cambiar el idioma de la interfaz (FR-45). No llama a headsetcontrol.
    CambiarIdioma(Idioma),
}

/// De dónde llegan las órdenes mientras el coordinador espera a la siguiente consulta.
pub trait Buzon {
    /// Espera como mucho `duracion`. Devuelve la orden si llega antes.
    fn esperar(&self, duracion: Duration) -> Option<Orden>;
}

impl Buzon for Receiver<Orden> {
    fn esperar(&self, duracion: Duration) -> Option<Orden> {
        match self.recv_timeout(duracion) {
            Ok(orden) => Some(orden),
            Err(RecvTimeoutError::Timeout) => None,
            // Sin nadie que mande órdenes, se espera igual: si no, el bucle consultaría sin pausa.
            Err(RecvTimeoutError::Disconnected) => {
                std::thread::sleep(duracion);
                None
            }
        }
    }
}

/// El resultado de una consulta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paso {
    /// La nueva vista del icono, si cambió.
    pub vista: Option<TrayView>,
    /// El aviso de batería baja, si toca (FR-12).
    pub aviso: Option<Aviso>,
    /// Cuánto esperar hasta la siguiente consulta.
    pub espera: Duration,
    /// Los ajustes cambiaron: se leyó el sidetone (FR-19) o se volvió a aplicar el perfil.
    pub ajustes_cambiados: bool,
    /// Los ajustes que no se aplicaron al volver a aplicar el perfil, ni en el reintento (FR-39).
    pub no_aplicados: Vec<Clave>,
    /// El estado de los auriculares para la ventana, si cambió.
    pub estado: Option<EstadoDeLosAuriculares>,
}

/// Lo que el coordinador manda al resto de la aplicación.
#[derive(Debug, Clone, PartialEq)]
pub enum Evento {
    /// El icono tiene que mostrar esto.
    Vista(TrayView),
    /// Hay que avisar de batería baja.
    Aviso(Aviso),
    /// Los ajustes cambiaron: la ventana tiene que mostrar esto.
    Ajustes(Box<Ajustes>),
    /// El resultado de exportar o importar, para mostrarlo en la ventana.
    Informe(Informe),
    /// Hay que avisar de los ajustes que siguen sin aplicarse tras el reintento (FR-39).
    NoAplicados(Vec<Clave>),
    /// La ventana tiene que mostrar este estado de los auriculares debajo del título.
    EstadoAuriculares(EstadoDeLosAuriculares),
}

/// Lo que la ventana le cuenta al usuario tras exportar o importar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Informe {
    pub titulo: String,
    pub detalle: String,
}

#[derive(Debug)]
pub struct Monitor<E> {
    engine: E,
    bateria: BatteryMonitor,
    avisos: Avisos,
    ajustes: Ajustes,
    /// Dónde se guardan los ajustes tras cada cambio (FR-25). Sin almacén no se guarda nada.
    almacen: Option<Almacen>,
    /// Si los auriculares estaban conectados en la consulta anterior; `None` antes de la primera.
    conectados: Option<bool>,
    /// Lo último que se mandó a la ventana sobre el estado de los auriculares.
    estado_mostrado: Option<EstadoDeLosAuriculares>,
}

impl<E: Engine> Monitor<E> {
    pub fn new(engine: E) -> Self {
        Self {
            engine,
            bateria: BatteryMonitor::default(),
            avisos: Avisos::default(),
            ajustes: Ajustes::default(),
            almacen: None,
            conectados: None,
            estado_mostrado: None,
        }
    }

    /// Hace una consulta. Si headsetcontrol falla, cuenta como auriculares no disponibles. Apunta
    /// el sidetone que informan los auriculares.
    pub fn step(&mut self, ahora: Instant) -> Paso {
        let lectura = self.engine.leer().unwrap_or(Lectura {
            conexion: Connection::Off,
            sidetone: None,
        });
        let conexion = lectura.conexion;
        let conectados = matches!(conexion, Connection::Connected(_));
        let espera = if conectados {
            ESPERA_CONECTADOS
        } else {
            ESPERA_DESCONECTADOS
        };
        // Al arrancar con los auriculares conectados, y cada vez que vuelven, se aplica el perfil
        // activo (FR-35, FR-37). Lo leído en esta consulta es de antes de aplicarlo, así que no se
        // apunta: se impone el perfil (RULE-15).
        let recien_conectados = conectados && self.conectados != Some(true);
        self.conectados = Some(conectados);
        let (ajustes_cambiados, no_aplicados) =
            if recien_conectados && self.ajustes.perfil_activo().is_some() {
                match self.reaplicar() {
                    Some(no_aplicados) => (true, no_aplicados),
                    None => (false, Vec::new()),
                }
            } else {
                let leido = lectura
                    .sidetone
                    .is_some_and(|paso| self.ajustes.leido(Setting::Sidetone(paso)));
                if leido {
                    self.guardar();
                }
                (leido, Vec::new())
            };
        let vista = self.bateria.update(conexion, ahora);
        let estado = match conexion {
            // El mismo nivel que el icono, que se refresca cada 60 s para no bailar (FR-08).
            Connection::Connected(bateria) => {
                let mostrada = self.bateria.view();
                EstadoDeLosAuriculares::Conectados {
                    nivel: mostrada.and_then(|v| v.level).unwrap_or(bateria.level),
                    cargando: mostrada.map_or(bateria.charging, |v| v.charging),
                }
            }
            Connection::Off => EstadoDeLosAuriculares::Apagados,
            Connection::NoReceiver => EstadoDeLosAuriculares::SinReceptor,
        };
        let estado = (self.estado_mostrado != Some(estado)).then(|| {
            self.estado_mostrado = Some(estado);
            estado
        });
        Paso {
            vista,
            aviso: self.avisos.revisar(conexion),
            espera,
            ajustes_cambiados,
            no_aplicados,
            estado,
        }
    }

    /// Vuelve a aplicar todos los ajustes del perfil activo, incluidos los pendientes, en una
    /// sola llamada (FR-35, FR-37). Sin perfil no envía nada (RULE-16) y devuelve `None`; si no,
    /// devuelve los ajustes que no se aplicaron.
    pub fn reaplicar(&mut self) -> Option<Vec<Clave>> {
        let enviar = self.ajustes.para_reaplicar();
        if enviar.is_empty() {
            return None;
        }
        let mut fallidos = self.enviar_y_registrar(&enviar);
        // Lo que falla se reintenta una vez (FR-38); lo que siga fallando queda pendiente.
        if !fallidos.is_empty() {
            fallidos = self.enviar_y_registrar(&fallidos);
        }
        self.guardar();
        Some(fallidos.iter().map(|ajuste| ajuste.clave()).collect())
    }

    /// Envía los ajustes y apunta los aplicados. Devuelve los que no se aplicaron: todos, si
    /// headsetcontrol no responde.
    fn enviar_y_registrar(&mut self, ajustes: &[Setting]) -> Vec<Setting> {
        match self.engine.apply(ajustes) {
            Ok(resultados) => {
                self.ajustes.registrar(&resultados);
                resultados
                    .iter()
                    .filter(|r| !r.applied)
                    .map(|r| r.setting)
                    .collect()
            }
            Err(_) => ajustes.to_vec(),
        }
    }

    /// Pide volver a aplicar el perfil activo en la consulta siguiente, como si los auriculares
    /// acabaran de conectarse (FR-40, FR-41). Si están apagados, se aplicará cuando vuelvan.
    /// Cambia el idioma de la interfaz y lo guarda (FR-45, FR-48). No llama a headsetcontrol.
    pub fn cambiar_idioma(&mut self, idioma: Idioma) {
        self.ajustes.poner_idioma(idioma);
        self.guardar();
    }

    pub fn pedir_reaplicar(&mut self) {
        self.conectados = None;
    }

    pub fn view(&self) -> Option<TrayView> {
        self.bateria.view()
    }

    /// Carga los ajustes guardados en `almacen` y los guarda allí tras cada cambio (FR-25).
    pub fn con_almacen(self, almacen: Almacen) -> Self {
        let ajustes = almacen.cargar();
        Self {
            ajustes,
            almacen: Some(almacen),
            ..self
        }
    }

    fn guardar(&self) {
        if let Some(almacen) = &self.almacen
            && let Err(e) = almacen.guardar(&self.ajustes)
        {
            eprintln!("No se pudieron guardar los ajustes: {e}");
        }
    }

    pub fn ajustes(&self) -> &Ajustes {
        &self.ajustes
    }

    /// Elige un ajuste y lo envía a los auriculares. Queda aplicado si headsetcontrol lo
    /// confirma, y pendiente si no (RULE-08).
    pub fn aplicar(&mut self, ajuste: Setting) -> &Ajustes {
        self.ajustes.elegir(ajuste);
        if let Ok(resultados) = self.engine.apply(&[ajuste]) {
            self.ajustes.registrar(&resultados);
        }
        self.guardar();
        &self.ajustes
    }

    /// Guarda con `nombre` la curva que tiene ahora el ecualizador (FR-16). Si es un preset, se
    /// guardan sus ganancias.
    pub fn guardar_curva(&mut self, nombre: &str) -> Result<(), NombreInvalido> {
        let curva = propia_de(self.ajustes.valor(Clave::Ecualizador));
        let resultado = self.ajustes.curvas_mut().guardar(nombre, curva);
        if resultado.is_ok() {
            self.guardar();
        }
        resultado
    }

    pub fn renombrar_curva(&mut self, de: &str, a: &str) -> Result<(), NombreInvalido> {
        let resultado = self.ajustes.curvas_mut().renombrar(de, a);
        if resultado.is_ok() {
            self.guardar();
        }
        resultado
    }

    /// Cambia la vista del ecualizador. No envía nada, salvo al volver a 10 bandas con un ajuste
    /// paramétrico propio aplicado: entonces aplica el último valor de 10 bandas (RULE-20).
    pub fn cambiar_vista(&mut self, parametrica: bool) {
        self.ajustes.poner_vista(parametrica);
        if !parametrica && es_parametrico(self.ajustes.valor(Clave::Ecualizador)) {
            let vuelta = self.ajustes.de_vuelta_a_bandas();
            self.aplicar(vuelta);
        } else {
            self.guardar();
        }
    }

    /// Crea un perfil con los ajustes actuales, lo deja activo y lo guarda (FR-26).
    pub fn crear_perfil(&mut self, nombre: &str) -> Result<String, ErrorDePerfil> {
        let creado = self.ajustes.crear_perfil(nombre)?;
        self.guardar();
        Ok(creado)
    }

    /// Activa un perfil y aplica todos sus ajustes en una sola llamada (FR-29, NFR-01). Con los
    /// auriculares apagados quedan pendientes (RULE-08).
    pub fn activar_perfil(&mut self, nombre: &str) -> Result<(), ErrorDePerfil> {
        let enviar = self.ajustes.activar_perfil(nombre)?;
        if !enviar.is_empty()
            && let Ok(resultados) = self.engine.apply(&enviar)
        {
            self.ajustes.registrar(&resultados);
        }
        self.guardar();
        Ok(())
    }

    /// Cambia el nombre de un perfil y lo guarda (FR-27).
    pub fn renombrar_perfil(&mut self, de: &str, a: &str) -> Result<String, ErrorDePerfil> {
        let nuevo = self.ajustes.renombrar_perfil(de, a)?;
        self.guardar();
        Ok(nuevo)
    }

    /// Borra un perfil que no es el activo y lo guarda (FR-28, RULE-12).
    pub fn borrar_perfil(&mut self, nombre: &str) -> Result<(), ErrorDePerfil> {
        self.ajustes.borrar_perfil(nombre)?;
        self.guardar();
        Ok(())
    }

    pub fn borrar_curva(&mut self, nombre: &str) {
        self.ajustes.curvas_mut().borrar(nombre);
        self.guardar();
    }

    /// Exporta todos los perfiles a `ruta` (FR-32).
    pub fn exportar(&self, ruta: &Path) -> std::io::Result<()> {
        almacen::exportar(&self.ajustes, ruta)
    }

    /// Importa los perfiles de `ruta` sin tocar los que hay, y los guarda (FR-33, RULE-13). Un
    /// archivo dañado o con valores fuera de rango no cambia nada.
    pub fn importar(&mut self, ruta: &Path) -> Result<Vec<String>, ErrorDeImportacion> {
        let perfiles = almacen::importar(ruta)?;
        let nombres = self.ajustes.importar_perfiles(perfiles);
        self.guardar();
        Ok(nombres)
    }

    /// Atiende una orden de la ventana y devuelve, si toca, un informe para ella. Los nombres ya
    /// llegan comprobados; si entretanto dejaron de valer, la orden no hace nada.
    fn atender(&mut self, orden: Orden) -> Option<Informe> {
        match orden {
            Orden::Exportar(ruta) => {
                let idioma = self.ajustes.idioma();
                return Some(informe_de_exportacion(&ruta, &self.exportar(&ruta), idioma));
            }
            Orden::Importar(ruta) => {
                let resultado = self.importar(&ruta);
                return Some(informe_de_importacion(&resultado, self.ajustes.idioma()));
            }
            Orden::Reaplicar => self.pedir_reaplicar(),
            Orden::CambiarIdioma(idioma) => self.cambiar_idioma(idioma),
            Orden::Aplicar(ajuste) => {
                self.aplicar(ajuste);
            }
            Orden::GuardarCurva(nombre) => {
                let _ = self.guardar_curva(&nombre);
            }
            Orden::RenombrarCurva { de, a } => {
                let _ = self.renombrar_curva(&de, &a);
            }
            Orden::BorrarCurva(nombre) => self.borrar_curva(&nombre),
            Orden::CambiarVista(parametrica) => self.cambiar_vista(parametrica),
            Orden::ActivarPerfil(nombre) => {
                let _ = self.activar_perfil(&nombre);
            }
            Orden::RenombrarPerfil { de, a } => {
                let _ = self.renombrar_perfil(&de, &a);
            }
            Orden::BorrarPerfil(nombre) => {
                let _ = self.borrar_perfil(&nombre);
            }
            Orden::CrearPerfil(nombre) => {
                let _ = self.crear_perfil(&nombre);
            }
        }
        None
    }

    /// Consulta mientras `seguir` devuelva `true`, y llama a `al_suceder` con cada vista nueva del
    /// icono, cada aviso y cada cambio de los ajustes. Entre consulta y consulta atiende las
    /// órdenes de `buzon`; tras una orden vuelve a consultar enseguida.
    pub fn run(
        mut self,
        reloj: &impl Clock,
        buzon: &impl Buzon,
        mut al_suceder: impl FnMut(Evento),
        seguir: impl Fn() -> bool,
    ) {
        // Con ajustes guardados, la ventana los recibe nada más arrancar.
        if self.almacen.is_some() {
            al_suceder(Evento::Ajustes(Box::new(self.ajustes.clone())));
        }
        while seguir() {
            let paso = self.step(reloj.now());
            if let Some(vista) = paso.vista {
                al_suceder(Evento::Vista(vista));
            }
            if let Some(aviso) = paso.aviso {
                al_suceder(Evento::Aviso(aviso));
            }
            if paso.ajustes_cambiados {
                al_suceder(Evento::Ajustes(Box::new(self.ajustes.clone())));
            }
            if let Some(estado) = paso.estado {
                al_suceder(Evento::EstadoAuriculares(estado));
            }
            if !paso.no_aplicados.is_empty() {
                al_suceder(Evento::NoAplicados(paso.no_aplicados));
            }
            if let Some(orden) = buzon.esperar(paso.espera) {
                if let Some(informe) = self.atender(orden) {
                    al_suceder(Evento::Informe(informe));
                }
                al_suceder(Evento::Ajustes(Box::new(self.ajustes.clone())));
            }
        }
    }
}

/// El aviso del escritorio con los ajustes que no se aplicaron al volver a aplicar el perfil
/// (FR-39).
pub fn aviso_de_no_aplicados(claves: &[Clave], idioma: Idioma) -> Informe {
    let nombres: Vec<&str> = claves.iter().map(|c| c.nombre(idioma)).collect();
    let lista = match nombres.split_last() {
        Some((ultimo, [])) => (*ultimo).to_string(),
        Some((ultimo, antes)) => Texto::Y.con(idioma, &[&antes.join(", "), ultimo]),
        None => String::new(),
    };
    let mut letras = lista.chars();
    let lista: String = letras
        .next()
        .map(|primera| primera.to_uppercase().chain(letras).collect())
        .unwrap_or_default();
    let plural = claves.len() > 1 || claves.first().is_some_and(|c| c.es_plural());
    let frase = if plural {
        Texto::NoAplicadosVarios
    } else {
        Texto::NoAplicadoUno
    };
    Informe {
        titulo: Texto::NoAplicadosTitulo.en(idioma).into(),
        detalle: frase.con(idioma, &[&lista]),
    }
}

/// El aviso del escritorio cuando la batería baja del 20 % o del 10 % (FR-12).
pub fn aviso_de_bateria(aviso: &Aviso, idioma: Idioma) -> Informe {
    Informe {
        titulo: Texto::BateriaBajaTitulo.con(idioma, &[&aviso.umbral.to_string()]),
        detalle: Texto::BateriaBajaDetalle.con(idioma, &[&aviso.nivel.to_string()]),
    }
}

/// Lo que ve el usuario tras exportar (FR-32).
pub fn informe_de_exportacion(
    ruta: &Path,
    resultado: &std::io::Result<()>,
    idioma: Idioma,
) -> Informe {
    let ruta = ruta.display().to_string();
    match resultado {
        Ok(()) => Informe {
            titulo: Texto::ExportadosTitulo.en(idioma).into(),
            detalle: Texto::ExportadosDetalle.con(idioma, &[&ruta]),
        },
        Err(error) => Informe {
            titulo: Texto::ExportarFalloTitulo.en(idioma).into(),
            detalle: Texto::ExportarFalloDetalle.con(idioma, &[&ruta, &error.to_string()]),
        },
    }
}

/// Lo que ve el usuario tras importar (FR-33).
pub fn informe_de_importacion(
    resultado: &Result<Vec<String>, ErrorDeImportacion>,
    idioma: Idioma,
) -> Informe {
    let (titulo, detalle) = match resultado {
        Err(error) => (Texto::ImportarFalloTitulo, error.texto(idioma)),
        Ok(nombres) => match nombres.as_slice() {
            [] => (
                Texto::NingunPerfilTitulo,
                Texto::NingunPerfilDetalle.en(idioma).into(),
            ),
            [nombre] => (
                Texto::ImportadosTitulo,
                Texto::ImportadoUno.con(idioma, &[nombre]),
            ),
            varios => (
                Texto::ImportadosTitulo,
                Texto::ImportadosVarios
                    .con(idioma, &[&varios.len().to_string(), &varios.join(", ")]),
            ),
        },
    };
    Informe {
        titulo: titulo.en(idioma).into(),
        detalle,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;

    use super::*;
    use crate::ajustes::Estado;
    use crate::almacen::tests::Carpeta;
    use crate::engine::tests::{FakeRunner, muestra};
    use crate::engine::{Device, HeadsetControlEngine, RunError};
    use crate::settings::Clave;

    #[test]
    fn los_avisos_y_los_informes_se_leen_en_ingles() {
        assert_eq!(
            aviso_de_no_aplicados(&[Clave::Luces], Idioma::Ingles).detalle,
            "The lights were not applied. They remain pending and will be applied again when \
             the headset reconnects."
        );
        assert!(
            aviso_de_no_aplicados(&[Clave::Sidetone], Idioma::Ingles)
                .detalle
                .starts_with("The sidetone was not applied. It remains pending")
        );
        assert!(
            aviso_de_no_aplicados(&[Clave::Ecualizador, Clave::Luces], Idioma::Ingles)
                .detalle
                .starts_with("The equalizer and the lights were not applied.")
        );
        let bateria = aviso_de_bateria(
            &Aviso {
                umbral: 20,
                nivel: 19,
            },
            Idioma::Ingles,
        );
        assert_eq!(bateria.titulo, "Headset battery below 20 %");
        assert_eq!(bateria.detalle, "The G522 are at 19 %. Put them on charge.");
        assert_eq!(
            informe_de_importacion(&Ok(vec!["Llamadas".into()]), Idioma::Ingles).detalle,
            "The profile Llamadas was imported."
        );
    }

    #[test]
    fn el_aviso_de_bateria_en_espanol_dice_lo_de_siempre() {
        let bateria = aviso_de_bateria(
            &Aviso {
                umbral: 10,
                nivel: 9,
            },
            Idioma::Espanol,
        );
        assert_eq!(
            bateria.titulo,
            "Batería de los auriculares por debajo del 10 %"
        );
        assert_eq!(bateria.detalle, "Los G522 están al 9 %. Ponlos a cargar.");
    }

    fn monitor(falso: FakeRunner) -> Monitor<HeadsetControlEngine<FakeRunner>> {
        Monitor::new(HeadsetControlEngine::new(falso, Device::G522))
    }

    #[test]
    fn con_los_g522_conectados_muestra_el_nivel_y_espera_1_5_s() {
        let mut m = monitor(FakeRunner::json(&muestra("g522-success-battery_available")));
        let paso = m.step(Instant::now());
        assert!(paso.vista.is_some_and(|v| v.level.is_some()));
        assert_eq!(paso.espera, ESPERA_CONECTADOS);
    }

    #[test]
    fn con_los_g522_apagados_vuelve_a_consultar_a_los_0_2_s() {
        let mut m = monitor(FakeRunner::json(&muestra(
            "g522-partial-battery_unavailable",
        )));
        assert_eq!(m.step(Instant::now()).espera, ESPERA_DESCONECTADOS);
    }

    #[test]
    fn si_headsetcontrol_falla_cuenta_como_no_disponibles() {
        let mut m = monitor(FakeRunner::con(Err(RunError::TimedOut)));
        assert_eq!(m.step(Instant::now()).espera, ESPERA_DESCONECTADOS);
    }

    #[test]
    fn aplicar_un_preset_lo_envia_y_queda_aplicado() {
        let mut m = monitor(FakeRunner::json(&muestra("g522-preset-aplicar")));
        let estado = m
            .aplicar(Setting::EqualizerPreset(3))
            .estado(Clave::Ecualizador);
        assert_eq!(estado, Estado::Aplicado);
        let llamada = &m.engine.runner().llamadas.borrow()[0];
        assert!(llamada.windows(2).any(|w| w == ["-p", "3"]), "{llamada:?}");
    }

    #[test]
    fn si_headsetcontrol_no_responde_el_ajuste_queda_pendiente() {
        let mut m = monitor(FakeRunner::con(Err(RunError::TimedOut)));
        let ajustes = m.aplicar(Setting::EqualizerPreset(3));
        assert_eq!(ajustes.estado(Clave::Ecualizador), Estado::Pendiente);
        assert_eq!(
            ajustes.valor(Clave::Ecualizador),
            Some(Setting::EqualizerPreset(3))
        );
    }

    /// Reloj y buzón falsos: no esperan, anotan cuánto les pidieron esperar y entregan las
    /// órdenes preparadas.
    struct RelojFalso {
        inicio: Instant,
        esperas: RefCell<Vec<Duration>>,
        ordenes: RefCell<VecDeque<Orden>>,
    }

    impl RelojFalso {
        fn con(ordenes: impl IntoIterator<Item = Orden>) -> Self {
            Self {
                inicio: Instant::now(),
                esperas: RefCell::default(),
                ordenes: RefCell::new(ordenes.into_iter().collect()),
            }
        }
    }

    impl Clock for RelojFalso {
        fn now(&self) -> Instant {
            self.inicio + self.esperas.borrow().iter().sum::<Duration>()
        }
    }

    impl Buzon for RelojFalso {
        fn esperar(&self, duracion: Duration) -> Option<Orden> {
            self.esperas.borrow_mut().push(duracion);
            self.ordenes.borrow_mut().pop_front()
        }
    }

    /// Lo que manda `run` en una sola vuelta, con headsetcontrol respondiendo lo preparado.
    fn una_vuelta(falso: FakeRunner, ordenes: Vec<Orden>) -> (Vec<Evento>, Vec<Duration>) {
        let reloj = RelojFalso::con(ordenes);
        let eventos = RefCell::new(Vec::new());
        let vueltas = Cell::new(0);
        monitor(falso).run(
            &reloj,
            &reloj,
            |e| eventos.borrow_mut().push(e),
            || {
                vueltas.set(vueltas.get() + 1);
                vueltas.get() <= 1
            },
        );
        (eventos.into_inner(), reloj.esperas.into_inner())
    }

    fn con_bateria_al(nivel: u8) -> String {
        format!(
            r#"{{"name":"HeadsetControl","version":"4.4.0","api_version":"1.10","device_count":1,"devices":[{{"status":"success","battery":{{"status":"BATTERY_AVAILABLE","level":{nivel}}}}}]}}"#
        )
    }

    #[test]
    fn run_avisa_de_cada_vista_nueva_y_espera_lo_que_toca() {
        let (eventos, esperas) = una_vuelta(FakeRunner::json(&con_bateria_al(47)), vec![]);
        assert!(
            matches!(
                eventos[..],
                [Evento::Vista(_), Evento::EstadoAuriculares(_)]
            ),
            "{eventos:?}"
        );
        assert_eq!(esperas, [ESPERA_CONECTADOS]);
    }

    #[test]
    fn cambiar_el_idioma_lo_guarda_sin_llamar_a_headsetcontrol() {
        let carpeta = Carpeta::nueva();
        let mut m = monitor(FakeRunner::default()).con_almacen(carpeta.almacen());
        assert_eq!(m.atender(Orden::CambiarIdioma(Idioma::Ingles)), None);
        assert_eq!(m.ajustes().idioma(), Idioma::Ingles);
        assert!(m.engine.runner().llamadas.borrow().is_empty());
        assert_eq!(carpeta.almacen().cargar().idioma(), Idioma::Ingles);
    }

    #[test]
    fn el_paso_trae_el_estado_de_los_auriculares_solo_cuando_cambia() {
        let falso = FakeRunner::json(&con_bateria_al(47))
            .y_luego(&con_bateria_al(47))
            .y_luego(&muestra("g522-partial-battery_unavailable"))
            .y_luego(&muestra("sin-receptor"));
        let mut m = monitor(falso);
        let estados: Vec<_> = (0..4).map(|_| m.step(Instant::now()).estado).collect();
        assert_eq!(
            estados,
            [
                Some(EstadoDeLosAuriculares::Conectados {
                    nivel: 47,
                    cargando: false
                }),
                None,
                Some(EstadoDeLosAuriculares::Apagados),
                Some(EstadoDeLosAuriculares::SinReceptor),
            ]
        );
    }

    #[test]
    fn run_manda_a_la_ventana_el_estado_de_los_auriculares() {
        let (eventos, _) = una_vuelta(FakeRunner::json(&con_bateria_al(47)), vec![]);
        assert!(
            eventos.contains(&Evento::EstadoAuriculares(
                EstadoDeLosAuriculares::Conectados {
                    nivel: 47,
                    cargando: false
                }
            )),
            "{eventos:?}"
        );
    }

    #[test]
    fn con_la_bateria_baja_el_paso_trae_el_aviso() {
        let mut m = monitor(FakeRunner::json(&con_bateria_al(15)));
        assert_eq!(
            m.step(Instant::now()).aviso,
            Some(Aviso {
                umbral: 20,
                nivel: 15
            })
        );
    }

    #[test]
    fn run_avisa_tambien_de_la_bateria_baja() {
        let (eventos, _) = una_vuelta(FakeRunner::json(&con_bateria_al(15)), vec![]);
        assert!(
            eventos.contains(&Evento::Aviso(Aviso {
                umbral: 20,
                nivel: 15
            })),
            "{eventos:?}"
        );
    }

    #[test]
    fn run_atiende_una_orden_de_la_ventana_y_avisa_de_los_ajustes() {
        let falso = FakeRunner::json(&con_bateria_al(47)).y_luego(&muestra("g522-preset-aplicar"));
        let (eventos, _) = una_vuelta(falso, vec![Orden::Aplicar(Setting::EqualizerPreset(3))]);
        let Some(Evento::Ajustes(ajustes)) = eventos.last() else {
            panic!("faltan los ajustes: {eventos:?}");
        };
        assert_eq!(ajustes.estado(Clave::Ecualizador), Estado::Aplicado);
    }

    /// La respuesta de los G522 a una llamada que aplica estas capacidades, con el resultado de
    /// cada una: la respuesta real a un preset, con sus `actions` cambiadas.
    fn respuesta_de_aplicar(resultados: &[(&str, bool)]) -> String {
        let mut json: serde_json::Value =
            serde_json::from_str(&muestra("g522-preset-aplicar")).unwrap();
        json["actions"] = resultados
            .iter()
            .map(|(capacidad, aplicada)| {
                serde_json::json!({
                    "capability": capacidad,
                    "device": "Logitech G522 LIGHTSPEED",
                    "status": if *aplicada { "success" } else { "failure" },
                })
            })
            .collect();
        json.to_string()
    }

    /// Deja guardado el perfil Juegos, activo, con el preset 3 y el sidetone en 3.
    fn guardado_con_juegos(carpeta: &Carpeta) {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::EqualizerPreset(3));
        ajustes.elegir(Setting::Sidetone(3));
        ajustes.crear_perfil("Juegos").unwrap();
        carpeta.almacen().guardar(&ajustes).unwrap();
    }

    const JUEGOS_APLICADO: [(&str, bool); 2] =
        [("CAP_EQUALIZER_PRESET", true), ("CAP_SIDETONE", true)];

    #[test]
    fn al_arrancar_con_los_g522_conectados_aplica_el_perfil_activo() {
        let carpeta = Carpeta::nueva();
        guardado_con_juegos(&carpeta);
        let falso =
            FakeRunner::json(&con_bateria_al(47)).y_luego(&respuesta_de_aplicar(&JUEGOS_APLICADO));
        let mut m = monitor(falso).con_almacen(carpeta.almacen());
        assert!(m.step(Instant::now()).ajustes_cambiados);
        let llamadas = m.engine.runner().llamadas.borrow().clone();
        assert_eq!(
            llamadas.len(),
            2,
            "una consulta y una sola llamada para aplicar"
        );
        assert!(
            llamadas[1].windows(2).any(|w| w == ["-p", "3"]),
            "{llamadas:?}"
        );
        assert!(llamadas[1].iter().any(|a| a == "-s"), "{llamadas:?}");
        assert_eq!(m.ajustes().estado(Clave::Ecualizador), Estado::Aplicado);
        assert_eq!(m.ajustes().estado(Clave::Sidetone), Estado::Aplicado);
        let guardado = carpeta.almacen().cargar();
        assert_eq!(guardado.estado(Clave::Sidetone), Estado::Aplicado);
    }

    #[test]
    fn solo_la_primera_consulta_conectada_aplica_el_perfil() {
        let carpeta = Carpeta::nueva();
        guardado_con_juegos(&carpeta);
        let falso = FakeRunner::json(&con_bateria_al(47))
            .y_luego(&respuesta_de_aplicar(&JUEGOS_APLICADO))
            .y_luego(&con_bateria_al(47));
        let mut m = monitor(falso).con_almacen(carpeta.almacen());
        m.step(Instant::now());
        assert!(!m.step(Instant::now()).ajustes_cambiados);
        assert_eq!(m.engine.runner().llamadas.borrow().len(), 3);
    }

    #[test]
    fn al_encender_los_g522_se_aplica_el_perfil_activo() {
        let carpeta = Carpeta::nueva();
        guardado_con_juegos(&carpeta);
        let falso = FakeRunner::json(&muestra("g522-partial-battery_unavailable"))
            .y_luego(&con_bateria_al(47))
            .y_luego(&respuesta_de_aplicar(&JUEGOS_APLICADO));
        let mut m = monitor(falso).con_almacen(carpeta.almacen());
        assert!(!m.step(Instant::now()).ajustes_cambiados);
        assert!(m.step(Instant::now()).ajustes_cambiados);
        let llamadas = m.engine.runner().llamadas.borrow().clone();
        assert_eq!(llamadas.len(), 3, "{llamadas:?}");
        assert!(
            llamadas[2].windows(2).any(|w| w == ["-p", "3"]),
            "{llamadas:?}"
        );
        assert_eq!(m.ajustes().estado(Clave::Ecualizador), Estado::Aplicado);
    }

    #[test]
    fn un_cambio_hecho_con_los_g522_apagados_se_aplica_al_encenderlos() {
        let carpeta = Carpeta::nueva();
        guardado_con_juegos(&carpeta);
        let falso = FakeRunner::json(&muestra("g522-partial-battery_unavailable"))
            .y_luego(&respuesta_de_aplicar(&[("CAP_LIGHTS", false)]))
            .y_luego(&con_bateria_al(47))
            .y_luego(&respuesta_de_aplicar(&[
                ("CAP_EQUALIZER_PRESET", true),
                ("CAP_SIDETONE", true),
                ("CAP_LIGHTS", true),
            ]));
        let mut m = monitor(falso).con_almacen(carpeta.almacen());
        m.step(Instant::now());
        m.aplicar(Setting::Lights(false));
        assert_eq!(m.ajustes().estado(Clave::Luces), Estado::Pendiente);
        m.step(Instant::now());
        let llamadas = m.engine.runner().llamadas.borrow().clone();
        assert!(
            llamadas[3].windows(2).any(|w| w == ["-l", "0"]),
            "{llamadas:?}"
        );
        assert_eq!(m.ajustes().estado(Clave::Luces), Estado::Aplicado);
    }

    #[test]
    fn al_encender_los_g522_sin_perfil_no_se_envia_nada() {
        // El sidetone leído al arrancar da un valor, pero ningún perfil (RULE-16).
        let falso = FakeRunner::json(&muestra("g522-success-battery_available"))
            .y_luego(&muestra("g522-partial-battery_unavailable"))
            .y_luego(&muestra("g522-success-battery_available"));
        let mut m = monitor(falso);
        for _ in 0..3 {
            m.step(Instant::now());
        }
        assert_eq!(m.engine.runner().llamadas.borrow().len(), 3);
        assert_eq!(m.ajustes().perfil_activo(), None);
    }

    #[test]
    fn lo_que_falla_al_reaplicar_se_reintenta_una_vez() {
        let carpeta = Carpeta::nueva();
        guardado_con_juegos(&carpeta);
        let falso = FakeRunner::json(&con_bateria_al(47))
            .y_luego(&respuesta_de_aplicar(&[
                ("CAP_EQUALIZER_PRESET", true),
                ("CAP_SIDETONE", false),
            ]))
            .y_luego(&respuesta_de_aplicar(&[("CAP_SIDETONE", true)]));
        let mut m = monitor(falso).con_almacen(carpeta.almacen());
        let paso = m.step(Instant::now());
        assert_eq!(paso.no_aplicados, []);
        let llamadas = m.engine.runner().llamadas.borrow().clone();
        assert_eq!(
            llamadas.len(),
            3,
            "consulta, aplicar y reintento: {llamadas:?}"
        );
        assert!(llamadas[2].iter().any(|a| a == "-s"), "{llamadas:?}");
        assert!(!llamadas[2].iter().any(|a| a == "-p"), "solo lo que falló");
        assert_eq!(m.ajustes().estado(Clave::Sidetone), Estado::Aplicado);
        assert_eq!(m.ajustes().estado(Clave::Ecualizador), Estado::Aplicado);
    }

    #[test]
    fn lo_que_sigue_fallando_tras_el_reintento_queda_pendiente_y_se_avisa() {
        let carpeta = Carpeta::nueva();
        guardado_con_juegos(&carpeta);
        let falso = FakeRunner::json(&con_bateria_al(47))
            .y_luego(&respuesta_de_aplicar(&[
                ("CAP_EQUALIZER_PRESET", true),
                ("CAP_SIDETONE", false),
            ]))
            .y_luego(&respuesta_de_aplicar(&[("CAP_SIDETONE", false)]));
        let mut m = monitor(falso).con_almacen(carpeta.almacen());
        let paso = m.step(Instant::now());
        assert_eq!(paso.no_aplicados, [Clave::Sidetone]);
        assert_eq!(m.ajustes().estado(Clave::Sidetone), Estado::Pendiente);
        assert_eq!(m.ajustes().estado(Clave::Ecualizador), Estado::Aplicado);
        assert_eq!(
            m.engine.runner().llamadas.borrow().len(),
            3,
            "un solo reintento"
        );
    }

    #[test]
    fn si_headsetcontrol_no_responde_al_reaplicar_se_reintenta_todo() {
        let carpeta = Carpeta::nueva();
        guardado_con_juegos(&carpeta);
        let falso = FakeRunner::json(&con_bateria_al(47));
        falso
            .respuestas
            .borrow_mut()
            .extend([Err(RunError::TimedOut), Err(RunError::TimedOut)]);
        let mut m = monitor(falso).con_almacen(carpeta.almacen());
        let paso = m.step(Instant::now());
        assert_eq!(paso.no_aplicados, [Clave::Ecualizador, Clave::Sidetone]);
        assert_eq!(m.ajustes().estado(Clave::Ecualizador), Estado::Pendiente);
    }

    #[test]
    fn run_avisa_de_los_ajustes_que_no_se_aplicaron() {
        let carpeta = Carpeta::nueva();
        guardado_con_juegos(&carpeta);
        let falso = FakeRunner::json(&con_bateria_al(47))
            .y_luego(&respuesta_de_aplicar(&[
                ("CAP_EQUALIZER_PRESET", true),
                ("CAP_SIDETONE", false),
            ]))
            .y_luego(&respuesta_de_aplicar(&[("CAP_SIDETONE", false)]));
        let reloj = RelojFalso::con([]);
        let eventos = RefCell::new(Vec::new());
        let vueltas = Cell::new(0);
        monitor(falso).con_almacen(carpeta.almacen()).run(
            &reloj,
            &reloj,
            |e| eventos.borrow_mut().push(e),
            || {
                vueltas.set(vueltas.get() + 1);
                vueltas.get() <= 1
            },
        );
        let eventos = eventos.into_inner();
        assert!(
            eventos.contains(&Evento::NoAplicados(vec![Clave::Sidetone])),
            "{eventos:?}"
        );
    }

    #[test]
    fn el_aviso_dice_que_ajustes_no_se_aplicaron() {
        let luces = aviso_de_no_aplicados(&[Clave::Luces], Idioma::Espanol);
        assert_eq!(luces.titulo, "Ajustes sin aplicar");
        assert_eq!(
            luces.detalle,
            "Las luces no se aplicaron. Quedan pendientes y se volverán a aplicar al \
             reconectar los auriculares."
        );
        assert_eq!(
            aviso_de_no_aplicados(&[Clave::Sidetone], Idioma::Espanol).detalle,
            "El sidetone no se aplicó. Queda pendiente y se volverá a aplicar al reconectar \
             los auriculares."
        );
        assert!(
            aviso_de_no_aplicados(
                &[Clave::Ecualizador, Clave::Sidetone, Clave::Luces],
                Idioma::Espanol
            )
            .detalle
            .starts_with("El ecualizador, el sidetone y las luces no se aplicaron.")
        );
    }

    #[test]
    fn la_orden_de_reaplicar_aplica_el_perfil_en_la_consulta_siguiente() {
        let carpeta = Carpeta::nueva();
        guardado_con_juegos(&carpeta);
        let falso = FakeRunner::json(&con_bateria_al(47))
            .y_luego(&respuesta_de_aplicar(&JUEGOS_APLICADO))
            .y_luego(&con_bateria_al(47))
            .y_luego(&respuesta_de_aplicar(&JUEGOS_APLICADO));
        let mut m = monitor(falso).con_almacen(carpeta.almacen());
        m.step(Instant::now());
        assert_eq!(m.atender(Orden::Reaplicar), None);
        assert!(m.step(Instant::now()).ajustes_cambiados);
        let llamadas = m.engine.runner().llamadas.borrow().clone();
        assert_eq!(llamadas.len(), 4, "{llamadas:?}");
        assert!(
            llamadas[3].windows(2).any(|w| w == ["-p", "3"]),
            "{llamadas:?}"
        );
    }

    #[test]
    fn reaplicar_con_los_g522_apagados_espera_a_que_vuelvan() {
        let carpeta = Carpeta::nueva();
        guardado_con_juegos(&carpeta);
        let falso = FakeRunner::json(&con_bateria_al(47))
            .y_luego(&respuesta_de_aplicar(&JUEGOS_APLICADO))
            .y_luego(&muestra("g522-partial-battery_unavailable"))
            .y_luego(&con_bateria_al(47))
            .y_luego(&respuesta_de_aplicar(&JUEGOS_APLICADO));
        let mut m = monitor(falso).con_almacen(carpeta.almacen());
        m.step(Instant::now());
        m.pedir_reaplicar();
        assert!(!m.step(Instant::now()).ajustes_cambiados);
        assert_eq!(m.engine.runner().llamadas.borrow().len(), 3);
        assert!(m.step(Instant::now()).ajustes_cambiados);
        assert_eq!(m.engine.runner().llamadas.borrow().len(), 5);
    }

    #[test]
    fn al_arrancar_con_los_g522_apagados_no_se_envia_nada() {
        let carpeta = Carpeta::nueva();
        guardado_con_juegos(&carpeta);
        let falso = FakeRunner::json(&muestra("g522-partial-battery_unavailable"));
        let mut m = monitor(falso).con_almacen(carpeta.almacen());
        m.step(Instant::now());
        assert_eq!(m.engine.runner().llamadas.borrow().len(), 1);
        assert_eq!(m.ajustes().estado(Clave::Ecualizador), Estado::Pendiente);
    }

    #[test]
    fn cada_consulta_apunta_el_sidetone_leido() {
        let mut m = monitor(FakeRunner::json(&muestra("g522-success-battery_available")));
        assert!(m.step(Instant::now()).ajustes_cambiados);
        assert_eq!(
            m.ajustes().valor(Clave::Sidetone),
            Some(Setting::Sidetone(7))
        );
        assert_eq!(m.ajustes().estado(Clave::Sidetone), Estado::Aplicado);
    }

    #[test]
    fn run_avisa_a_la_ventana_cuando_cambia_lo_leido() {
        let falso = FakeRunner::json(&muestra("g522-success-battery_available"));
        let (eventos, _) = una_vuelta(falso, vec![]);
        assert!(
            eventos.iter().any(|e| matches!(e, Evento::Ajustes(_))),
            "{eventos:?}"
        );
    }

    #[test]
    fn guardar_curva_guarda_la_curva_del_ecualizador() {
        let mut m = monitor(FakeRunner::json(&muestra("g522-curva-aplicar")));
        let curva = [3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        m.aplicar(Setting::EqualizerCurve(curva));
        m.guardar_curva("Películas").unwrap();
        assert_eq!(
            m.ajustes().curvas().curva("Películas"),
            Some(crate::ecualizador::CurvaPropia::Bandas(curva))
        );
    }

    #[test]
    fn guardar_curva_con_un_nombre_repetido_falla() {
        let mut m = monitor(FakeRunner::default());
        m.guardar_curva("Cine").unwrap();
        assert_eq!(m.guardar_curva("Cine"), Err(NombreInvalido::Repetido));
    }

    #[test]
    fn run_atiende_las_ordenes_de_las_curvas_propias() {
        let falso = FakeRunner::json(&con_bateria_al(47));
        let (eventos, _) = una_vuelta(falso, vec![Orden::GuardarCurva("Cine".into())]);
        let Some(Evento::Ajustes(ajustes)) = eventos.last() else {
            panic!("faltan los ajustes: {eventos:?}");
        };
        assert_eq!(ajustes.curvas().nombres(), ["Cine"]);
    }

    #[test]
    fn renombrar_y_borrar_curvas() {
        let mut m = monitor(FakeRunner::default());
        m.guardar_curva("Cine").unwrap();
        m.renombrar_curva("Cine", "Películas").unwrap();
        assert_eq!(m.ajustes().curvas().nombres(), ["Películas"]);
        m.borrar_curva("Películas");
        assert!(m.ajustes().curvas().nombres().is_empty());
    }

    #[test]
    fn con_almacen_arranca_con_lo_guardado() {
        let carpeta = Carpeta::nueva();
        let mut guardados = Ajustes::default();
        guardados.poner_perfil_activo(Some(crate::ajustes::PERFIL_INICIAL.into()));
        guardados.poner(Setting::InactiveTime(30), Estado::Aplicado);
        carpeta.almacen().guardar(&guardados).unwrap();
        let m = monitor(FakeRunner::default()).con_almacen(carpeta.almacen());
        assert_eq!(m.ajustes(), &guardados);
    }

    #[test]
    fn cada_cambio_se_guarda_en_el_almacen() {
        let carpeta = Carpeta::nueva();
        let mut m = monitor(FakeRunner::json(&muestra("g522-preset-aplicar")))
            .con_almacen(carpeta.almacen());
        m.aplicar(Setting::EqualizerPreset(4));
        m.guardar_curva("Cine").unwrap();
        let cargados = carpeta.almacen().cargar();
        assert_eq!(
            cargados.valor(Clave::Ecualizador),
            Some(Setting::EqualizerPreset(4))
        );
        assert_eq!(cargados.estado(Clave::Ecualizador), Estado::Aplicado);
        assert_eq!(cargados.curvas().nombres(), ["Cine"]);
    }

    #[test]
    fn con_almacen_run_manda_primero_lo_guardado_a_la_ventana() {
        let carpeta = Carpeta::nueva();
        let reloj = RelojFalso::con([]);
        let eventos = RefCell::new(Vec::new());
        let vueltas = Cell::new(0);
        monitor(FakeRunner::json(&con_bateria_al(47)))
            .con_almacen(carpeta.almacen())
            .run(
                &reloj,
                &reloj,
                |e| eventos.borrow_mut().push(e),
                || {
                    vueltas.set(vueltas.get() + 1);
                    vueltas.get() <= 1
                },
            );
        assert!(
            matches!(eventos.borrow().first(), Some(Evento::Ajustes(_))),
            "{:?}",
            eventos.borrow()
        );
    }

    #[test]
    fn crear_un_perfil_lo_guarda_activo() {
        let carpeta = Carpeta::nueva();
        let mut m = monitor(FakeRunner::default()).con_almacen(carpeta.almacen());
        assert_eq!(m.crear_perfil("Juegos"), Ok("Juegos".into()));
        assert_eq!(m.crear_perfil("Juegos"), Err(ErrorDePerfil::Repetido));
        assert_eq!(carpeta.almacen().cargar().perfil_activo(), Some("Juegos"));
    }

    #[test]
    fn run_atiende_la_orden_de_crear_un_perfil() {
        let falso = FakeRunner::json(&con_bateria_al(47));
        let (eventos, _) = una_vuelta(falso, vec![Orden::CrearPerfil("Juegos".into())]);
        let Some(Evento::Ajustes(ajustes)) = eventos.last() else {
            panic!("faltan los ajustes: {eventos:?}");
        };
        assert_eq!(ajustes.perfil_activo(), Some("Juegos"));
    }

    #[test]
    fn activar_un_perfil_envia_todos_sus_ajustes_en_una_llamada() {
        let falso = FakeRunner::json(&muestra("g522-sidetone-aplicar"))
            .y_luego(&muestra("g522-preset-aplicar"))
            .y_luego(&muestra("g522-sidetone-aplicar"))
            .y_luego(&muestra("g522-preset-aplicar"));
        let mut m = monitor(falso);
        m.aplicar(Setting::Sidetone(2));
        m.crear_perfil("Películas").unwrap();
        m.aplicar(Setting::EqualizerPreset(4));
        m.crear_perfil("Juegos").unwrap();
        m.aplicar(Setting::Sidetone(5));
        m.activar_perfil("Películas").unwrap();
        let llamadas = m.engine.runner().llamadas.borrow();
        let ultima = llamadas.last().unwrap();
        assert!(ultima.windows(2).any(|w| w == ["-s", "28"]), "{ultima:?}");
        assert!(ultima.windows(2).any(|w| w == ["-p", "4"]), "{ultima:?}");
        assert_eq!(m.ajustes().perfil_activo(), Some("Películas"));
    }

    fn archivo_con(carpeta: &Carpeta, nombre: &str, json: serde_json::Value) -> std::path::PathBuf {
        let ruta = carpeta.0.join(nombre);
        std::fs::write(&ruta, json.to_string()).unwrap();
        ruta
    }

    #[test]
    fn importar_anade_los_perfiles_y_los_guarda() {
        let carpeta = Carpeta::nueva();
        let ruta = archivo_con(
            &carpeta,
            "exportado.json",
            serde_json::json!({
                "version": 1,
                "perfil_activo": "Llamadas",
                "perfiles": { "Llamadas": { "sidetone": 5, "luces": true } }
            }),
        );
        let mut m = monitor(FakeRunner::default()).con_almacen(carpeta.almacen());
        m.crear_perfil("Juegos").unwrap();
        assert_eq!(m.importar(&ruta), Ok(vec!["Llamadas".to_string()]));
        assert_eq!(m.ajustes().perfil_activo(), Some("Juegos"));
        assert_eq!(
            carpeta.almacen().cargar().nombres_de_perfiles(),
            ["Juegos", "Llamadas"]
        );
    }

    #[test]
    fn importar_un_archivo_no_valido_no_cambia_nada() {
        let carpeta = Carpeta::nueva();
        let ruta = archivo_con(
            &carpeta,
            "raro.json",
            serde_json::json!({
                "version": 1,
                "perfil_activo": "Llamadas",
                "perfiles": { "Llamadas": { "sidetone": 200 } }
            }),
        );
        let mut m = monitor(FakeRunner::default()).con_almacen(carpeta.almacen());
        m.crear_perfil("Juegos").unwrap();
        let antes = m.ajustes().clone();
        assert_eq!(m.importar(&ruta), Err(ErrorDeImportacion::NoEsValido));
        assert_eq!(m.ajustes(), &antes);
    }

    fn informe(titulo: &str, detalle: &str) -> Informe {
        Informe {
            titulo: titulo.into(),
            detalle: detalle.into(),
        }
    }

    #[test]
    fn el_informe_de_importar_dice_lo_que_paso() {
        assert_eq!(
            informe_de_importacion(&Ok(vec!["Llamadas".into()]), Idioma::Espanol),
            informe("Perfiles importados", "Se importó el perfil Llamadas.")
        );
        assert_eq!(
            informe_de_importacion(
                &Ok(vec!["Cine".into(), "Juegos (2)".into()]),
                Idioma::Espanol
            ),
            informe(
                "Perfiles importados",
                "Se importaron 2 perfiles: Cine, Juegos (2)."
            )
        );
        assert_eq!(
            informe_de_importacion(&Ok(vec![]), Idioma::Espanol),
            informe(
                "No se importó ningún perfil",
                "El archivo no trae ningún perfil."
            )
        );
        let no_valido =
            informe_de_importacion(&Err(ErrorDeImportacion::NoEsValido), Idioma::Espanol);
        assert_eq!(no_valido.titulo, "No se pudieron importar los perfiles");
        assert!(no_valido.detalle.contains("no es válido"), "{no_valido:?}");
    }

    #[test]
    fn el_informe_de_exportar_dice_donde_quedo() {
        let ruta = Path::new("/home/yo/perfiles-g522.json");
        assert_eq!(
            informe_de_exportacion(ruta, &Ok(()), Idioma::Espanol),
            informe(
                "Perfiles exportados",
                "Se guardaron en /home/yo/perfiles-g522.json."
            )
        );
        let fallo = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        let informe = informe_de_exportacion(ruta, &Err(fallo), Idioma::Espanol);
        assert_eq!(informe.titulo, "No se pudieron exportar los perfiles");
    }

    #[test]
    fn run_manda_a_la_ventana_el_informe_de_importar() {
        let falso = FakeRunner::json(&con_bateria_al(47));
        let orden = Orden::Importar("/no/existe.json".into());
        let (eventos, _) = una_vuelta(falso, vec![orden]);
        assert!(
            eventos
                .iter()
                .any(|e| matches!(e, Evento::Informe(i) if i.detalle.contains("No se puede leer"))),
            "{eventos:?}"
        );
    }

    #[test]
    fn renombrar_y_borrar_perfiles_se_guarda() {
        let carpeta = Carpeta::nueva();
        let mut m = monitor(FakeRunner::default()).con_almacen(carpeta.almacen());
        m.crear_perfil("Películas").unwrap();
        m.crear_perfil("Juegos").unwrap();
        m.renombrar_perfil("Películas", "Cine").unwrap();
        assert_eq!(
            carpeta.almacen().cargar().nombres_de_perfiles(),
            ["Cine", "Juegos"]
        );
        m.borrar_perfil("Cine").unwrap();
        assert_eq!(carpeta.almacen().cargar().nombres_de_perfiles(), ["Juegos"]);
        assert_eq!(m.borrar_perfil("Juegos"), Err(ErrorDePerfil::EsElActivo));
    }

    #[test]
    fn pasar_a_la_vista_parametrica_no_envia_nada() {
        let mut m = monitor(FakeRunner::default());
        m.cambiar_vista(true);
        assert!(m.ajustes().vista_parametrica());
        assert!(m.engine.runner().llamadas.borrow().is_empty());
    }

    #[test]
    fn volver_a_bandas_con_un_parametrico_propio_aplica_la_ultima_curva() {
        let curva = [1.0; 10];
        let falso = FakeRunner::json(&muestra("g522-curva-aplicar"))
            .y_luego(&muestra("g522-parametrico-aplicar"))
            .y_luego(&muestra("g522-curva-aplicar"));
        let mut m = monitor(falso);
        m.aplicar(Setting::EqualizerCurve(curva));
        m.aplicar(Setting::EqualizerParametric(
            crate::parametrico::desde_bandas([2.0; 10]),
        ));
        m.cambiar_vista(false);
        assert!(!m.ajustes().vista_parametrica());
        assert_eq!(
            m.ajustes().valor(Clave::Ecualizador),
            Some(Setting::EqualizerCurve(curva))
        );
        assert_eq!(m.engine.runner().llamadas.borrow().len(), 3);
    }

    #[test]
    fn volver_a_bandas_con_un_preset_solo_cambia_la_vista() {
        let mut m = monitor(FakeRunner::json(&muestra("g522-preset-aplicar")));
        m.aplicar(Setting::EqualizerPreset(3));
        m.cambiar_vista(true);
        m.cambiar_vista(false);
        assert!(!m.ajustes().vista_parametrica());
        assert_eq!(m.engine.runner().llamadas.borrow().len(), 1);
    }

    #[test]
    fn sin_ventana_el_buzon_espera_igual_en_lugar_de_girar_en_vacio() {
        let (enviar, recibir) = std::sync::mpsc::channel::<Orden>();
        drop(enviar);
        let antes = Instant::now();
        assert_eq!(recibir.esperar(Duration::from_millis(30)), None);
        assert!(antes.elapsed() >= Duration::from_millis(30));
    }
}
