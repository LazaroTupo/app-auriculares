//! headsetcontrol falso para los escenarios: respuestas preparadas y registro de llamadas.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use g522_core::engine::{RunError, RunOutput, Runner};

#[derive(Debug, Default)]
struct Estado {
    respuestas: VecDeque<Result<RunOutput, RunError>>,
    llamadas: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct FakeRunner(Arc<Mutex<Estado>>);

impl FakeRunner {
    pub fn responder(&self, respuesta: Result<RunOutput, RunError>) {
        self.0.lock().unwrap().respuestas.push_back(respuesta);
    }

    pub fn responder_json(&self, json: &str, success: bool) {
        self.responder(Ok(RunOutput {
            stdout: json.to_string(),
            success,
        }));
    }

    /// No queda ninguna respuesta preparada.
    pub fn sin_respuestas(&self) -> bool {
        self.0.lock().unwrap().respuestas.is_empty()
    }

    pub fn llamadas(&self) -> Vec<Vec<String>> {
        self.0.lock().unwrap().llamadas.clone()
    }
}

impl Runner for FakeRunner {
    fn run(&self, args: &[String]) -> Result<RunOutput, RunError> {
        let mut estado = self.0.lock().unwrap();
        estado.llamadas.push(args.to_vec());
        estado
            .respuestas
            .pop_front()
            .expect("el headsetcontrol falso no tenía respuesta preparada")
    }
}

/// Una salida real de headsetcontrol guardada en `tests/fixtures/headsetcontrol/`.
pub fn muestra(nombre: &str) -> String {
    let ruta = format!(
        "{}/../../tests/fixtures/headsetcontrol/{nombre}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(ruta).expect("la muestra existe")
}
