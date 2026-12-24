//! El motor: lanzar headsetcontrol como proceso aparte y leer su `-o json` (ADR-0002).

use std::io::{self, Read};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::connection::{Connection, Lectura};
use crate::report::Report;
use crate::settings::Setting;

/// La salida de una ejecución de headsetcontrol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutput {
    pub stdout: String,
    pub success: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RunError {
    #[error("headsetcontrol no está instalado")]
    NotFound,
    #[error("headsetcontrol no respondió a tiempo")]
    TimedOut,
    #[error("no se pudo ejecutar headsetcontrol: {0}")]
    Io(String),
}

/// Ejecuta headsetcontrol con unos argumentos. La implementación real lanza el proceso; las
/// pruebas usan una falsa.
pub trait Runner {
    fn run(&self, args: &[String]) -> Result<RunOutput, RunError>;
}

/// Lanza el programa de verdad y lo mata si no termina antes de `limit`.
#[derive(Debug, Clone)]
pub struct ProcessRunner {
    program: PathBuf,
    limit: Duration,
}

impl ProcessRunner {
    pub fn new(program: impl Into<PathBuf>, limit: Duration) -> Self {
        Self {
            program: program.into(),
            limit,
        }
    }

    /// `headsetcontrol` del PATH, con el límite de 5 s de la arquitectura.
    pub fn headsetcontrol() -> Self {
        Self::new("headsetcontrol", Duration::from_secs(5))
    }
}

impl Runner for ProcessRunner {
    fn run(&self, args: &[String]) -> Result<RunOutput, RunError> {
        let mut hijo = Command::new(&self.program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| match e.kind() {
                io::ErrorKind::NotFound => RunError::NotFound,
                _ => RunError::Io(e.to_string()),
            })?;
        // La salida se lee en otro hilo para que una salida grande no bloquee al hijo.
        let mut tuberia = hijo.stdout.take().expect("stdout es una tubería");
        let lector = thread::spawn(move || {
            let mut texto = String::new();
            let _ = tuberia.read_to_string(&mut texto);
            texto
        });
        let limite = Instant::now() + self.limit;
        let estado = loop {
            match hijo.try_wait() {
                Ok(Some(estado)) => break estado,
                Ok(None) if Instant::now() >= limite => {
                    let _ = hijo.kill();
                    let _ = hijo.wait();
                    let _ = lector.join();
                    return Err(RunError::TimedOut);
                }
                Ok(None) => thread::sleep(Duration::from_millis(10)),
                Err(e) => return Err(RunError::Io(e.to_string())),
            }
        };
        Ok(RunOutput {
            stdout: lector.join().unwrap_or_default(),
            success: estado.success(),
        })
    }
}

/// A qué dispositivo se dirigen las órdenes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Device {
    /// Los G522 reales, por su receptor (`-d 046d:0b18`).
    G522,
    /// El dispositivo simulado de headsetcontrol (`--test-device N`), para probar sin auriculares.
    Simulator(u8),
}

impl Device {
    /// Lee `G522_TEST_DEVICE`: un número elige el simulador; si no hay valor válido, los G522.
    pub fn from_env() -> Self {
        Self::parse(std::env::var("G522_TEST_DEVICE").ok().as_deref())
    }

    pub fn parse(valor: Option<&str>) -> Self {
        valor
            .and_then(|v| v.trim().parse::<u8>().ok())
            .map_or(Self::G522, Self::Simulator)
    }

    fn selector(self) -> Vec<String> {
        match self {
            Self::G522 => vec!["-d".into(), "046d:0b18".into()],
            Self::Simulator(n) => vec![
                "--test-device".into(),
                n.to_string(),
                "-d".into(),
                "f00b:a00c".into(),
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum EngineError {
    #[error(transparent)]
    Run(#[from] RunError),
    #[error("salida de headsetcontrol inesperada: {0}")]
    BadOutput(String),
}

/// Lo que el coordinador necesita del motor. La implementación real es
/// [`HeadsetControlEngine`]; las pruebas la usan con un [`Runner`] falso.
pub trait Engine {
    /// Consulta si los G522 están conectados, apagados o sin receptor (FR-05).
    fn connection(&self) -> Result<Connection, EngineError>;

    /// Consulta la conexión y lo que se puede leer de los auriculares (el sidetone, FR-19).
    fn leer(&self) -> Result<Lectura, EngineError> {
        self.connection().map(|conexion| Lectura {
            conexion,
            sidetone: None,
        })
    }

    /// Envía los ajustes en una sola llamada y dice cuáles se aplicaron (RULE-01).
    fn apply(&self, settings: &[Setting]) -> Result<Vec<Outcome>, EngineError>;
}

impl<R: Runner> Engine for HeadsetControlEngine<R> {
    fn connection(&self) -> Result<Connection, EngineError> {
        self.query()
            .map(|informe| Connection::from_report(&informe))
    }

    fn leer(&self) -> Result<Lectura, EngineError> {
        self.query().map(|informe| Lectura::from_report(&informe))
    }

    fn apply(&self, settings: &[Setting]) -> Result<Vec<Outcome>, EngineError> {
        HeadsetControlEngine::apply(self, settings)
    }
}

/// Habla con headsetcontrol a través de un [`Runner`].
#[derive(Debug, Clone)]
pub struct HeadsetControlEngine<R> {
    runner: R,
    device: Device,
}

impl<R: Runner> HeadsetControlEngine<R> {
    pub fn new(runner: R, device: Device) -> Self {
        Self { runner, device }
    }

    /// El runner, para que las pruebas vean qué se le pidió.
    #[cfg(test)]
    pub(crate) fn runner(&self) -> &R {
        &self.runner
    }

    /// Consulta la batería (y con ella, si los auriculares responden), con `--timeout 500`.
    pub fn query(&self) -> Result<Report, EngineError> {
        let mut args = self.device.selector();
        args.extend(["-b", "-o", "json", "--timeout", "500"].map(String::from));
        let salida = self.runner.run(&args)?;
        // Sin receptor, headsetcontrol termina con error pero su salida JSON sigue siendo válida.
        Report::parse(&salida.stdout).map_err(|e| EngineError::BadOutput(e.to_string()))
    }

    /// Envía todos los ajustes en una sola llamada (FR-03, FR-04) y devuelve, para cada uno, si
    /// headsetcontrol confirmó que se aplicó (RULE-01).
    pub fn apply(&self, settings: &[Setting]) -> Result<Vec<Outcome>, EngineError> {
        let mut args = self.device.selector();
        for ajuste in settings {
            args.extend(ajuste.args());
        }
        // Escribir lleva algo más que leer: 1 s de espera HID en lugar de 500 ms.
        args.extend(["-o", "json", "--timeout", "1000"].map(String::from));
        let salida = self.runner.run(&args)?;
        let informe =
            Report::parse(&salida.stdout).map_err(|e| EngineError::BadOutput(e.to_string()))?;
        Ok(settings
            .iter()
            .map(|ajuste| {
                let accion = informe
                    .actions
                    .iter()
                    .find(|a| a.capability == ajuste.capability());
                let applied = accion.is_some_and(|a| a.status == "success");
                let error = match accion {
                    _ if applied => None,
                    Some(a) => Some(a.error_message.clone().unwrap_or_else(|| a.status.clone())),
                    None => Some("headsetcontrol no informó de este ajuste".into()),
                };
                Outcome {
                    setting: *ajuste,
                    applied,
                    error,
                }
            })
            .collect())
    }
}

/// Lo que pasó con un ajuste enviado.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub setting: Setting,
    /// Solo es `true` si headsetcontrol devolvió `status: success` para su capacidad.
    pub applied: bool,
    pub error: Option<String>,
}

#[cfg(test)]
pub(crate) mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::time::Instant;

    use super::*;

    /// Runner falso: devuelve respuestas preparadas y apunta cada llamada.
    #[derive(Default)]
    pub(crate) struct FakeRunner {
        pub(crate) respuestas: RefCell<VecDeque<Result<RunOutput, RunError>>>,
        pub(crate) llamadas: RefCell<Vec<Vec<String>>>,
    }

    impl FakeRunner {
        pub(crate) fn con(respuesta: Result<RunOutput, RunError>) -> Self {
            let falso = Self::default();
            falso.respuestas.borrow_mut().push_back(respuesta);
            falso
        }

        pub(crate) fn json(json: &str) -> Self {
            Self::con(Ok(RunOutput {
                stdout: json.to_string(),
                success: true,
            }))
        }

        /// Prepara otra respuesta para la llamada siguiente.
        pub(crate) fn y_luego(self, json: &str) -> Self {
            self.respuestas.borrow_mut().push_back(Ok(RunOutput {
                stdout: json.to_string(),
                success: true,
            }));
            self
        }
    }

    impl Runner for FakeRunner {
        fn run(&self, args: &[String]) -> Result<RunOutput, RunError> {
            self.llamadas.borrow_mut().push(args.to_vec());
            self.respuestas
                .borrow_mut()
                .pop_front()
                .expect("el runner falso no tenía respuesta preparada")
        }
    }

    pub(crate) fn muestra(nombre: &str) -> String {
        let ruta = format!(
            "{}/../../tests/fixtures/headsetcontrol/{nombre}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read_to_string(ruta).expect("la muestra existe")
    }

    #[test]
    fn la_consulta_va_a_los_g522_con_timeout_de_500_ms() {
        let motor = HeadsetControlEngine::new(
            FakeRunner::json(&muestra("g522-success-battery_available")),
            Device::G522,
        );
        motor.query().unwrap();
        assert_eq!(
            motor.runner.llamadas.borrow()[0],
            ["-d", "046d:0b18", "-b", "-o", "json", "--timeout", "500"]
        );
    }

    #[test]
    fn en_modo_simulador_la_consulta_va_al_dispositivo_simulado() {
        let motor = HeadsetControlEngine::new(
            FakeRunner::json(&muestra("g522-success-battery_available")),
            Device::Simulator(2),
        );
        motor.query().unwrap();
        assert_eq!(
            motor.runner.llamadas.borrow()[0][..4],
            ["--test-device", "2", "-d", "f00b:a00c"]
        );
    }

    #[test]
    fn sin_receptor_la_salida_se_lee_aunque_headsetcontrol_termine_con_error() {
        let motor = HeadsetControlEngine::new(
            FakeRunner::con(Ok(RunOutput {
                stdout: muestra("sin-receptor"),
                success: false,
            })),
            Device::G522,
        );
        assert_eq!(motor.query().unwrap().device_count, 0);
    }

    #[test]
    fn una_salida_que_no_es_json_es_un_error_de_salida() {
        let motor = HeadsetControlEngine::new(FakeRunner::json("Error: algo"), Device::G522);
        assert!(matches!(motor.query(), Err(EngineError::BadOutput(_))));
    }

    fn respuesta(acciones: &[(&str, &str)]) -> String {
        let acciones: Vec<String> = acciones
            .iter()
            .map(|(cap, estado)| {
                format!(
                    r#"{{"capability":"{cap}","device":"Logitech G522 LIGHTSPEED","status":"{estado}","error_message":"fallo simulado"}}"#
                )
            })
            .collect();
        format!(
            r#"{{"name":"HeadsetControl","version":"4.4.0","api_version":"1.10","actions":[{}],"device_count":1,"devices":[{{"status":"success"}}]}}"#,
            acciones.join(",")
        )
    }

    #[test]
    fn aplica_varios_ajustes_en_una_sola_llamada_a_los_g522() {
        let motor = HeadsetControlEngine::new(
            FakeRunner::json(&respuesta(&[
                ("CAP_SIDETONE", "success"),
                ("CAP_LIGHTS", "success"),
            ])),
            Device::G522,
        );
        let r = motor
            .apply(&[Setting::Sidetone(7), Setting::Lights(false)])
            .unwrap();
        let llamadas = motor.runner.llamadas.borrow();
        assert_eq!(llamadas.len(), 1);
        assert_eq!(
            llamadas[0],
            [
                "-d",
                "046d:0b18",
                "-s",
                "100",
                "-l",
                "0",
                "-o",
                "json",
                "--timeout",
                "1000"
            ]
        );
        assert!(r.iter().all(|o| o.applied));
    }

    #[test]
    fn un_ajuste_que_falla_no_se_da_por_aplicado_y_el_resto_si() {
        let motor = HeadsetControlEngine::new(
            FakeRunner::json(&respuesta(&[
                ("CAP_SIDETONE", "success"),
                ("CAP_LIGHTS", "failure"),
            ])),
            Device::G522,
        );
        let r = motor
            .apply(&[Setting::Sidetone(3), Setting::Lights(true)])
            .unwrap();
        assert!(r[0].applied);
        assert!(!r[1].applied);
        assert_eq!(r[1].error.as_deref(), Some("fallo simulado"));
    }

    #[test]
    fn un_ajuste_sin_respuesta_en_actions_no_se_da_por_aplicado() {
        let motor = HeadsetControlEngine::new(
            FakeRunner::json(&respuesta(&[("CAP_SIDETONE", "success")])),
            Device::G522,
        );
        let r = motor
            .apply(&[Setting::Sidetone(3), Setting::VoicePrompts(false)])
            .unwrap();
        assert!(r[0].applied);
        assert!(!r[1].applied);
    }

    #[test]
    fn entiende_la_salida_real_al_aplicar() {
        let motor = HeadsetControlEngine::new(
            FakeRunner::json(&muestra("simulador-aplicar")),
            Device::Simulator(0),
        );
        let r = motor
            .apply(&[Setting::Sidetone(4), Setting::Lights(true)])
            .unwrap();
        assert!(r.iter().all(|o| o.applied));
    }

    #[test]
    fn g522_test_device_elige_el_simulador_y_si_no_los_g522() {
        assert_eq!(Device::parse(Some("2")), Device::Simulator(2));
        assert_eq!(Device::parse(Some("x")), Device::G522);
        assert_eq!(Device::parse(None), Device::G522);
    }

    #[test]
    fn un_programa_que_no_existe_es_no_instalado() {
        let r = ProcessRunner::new("/no/existe/headsetcontrol", Duration::from_secs(1));
        assert_eq!(r.run(&[]), Err(RunError::NotFound));
    }

    #[test]
    fn un_programa_que_no_termina_se_corta_al_llegar_al_limite() {
        let r = ProcessRunner::new("sleep", Duration::from_millis(200));
        let inicio = Instant::now();
        assert_eq!(r.run(&["5".to_string()]), Err(RunError::TimedOut));
        assert!(inicio.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn devuelve_la_salida_y_si_termino_bien() {
        let r = ProcessRunner::new("echo", Duration::from_secs(2));
        let salida = r.run(&["hola".to_string()]).unwrap();
        assert_eq!(salida.stdout, "hola\n");
        assert!(salida.success);
    }
}
