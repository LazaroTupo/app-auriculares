//! El monitor de conexión del coordinador: consulta a headsetcontrol a su ritmo y avisa cuando
//! el icono tiene que cambiar (`docs/architecture.md`, "Monitor de conexión").

use std::time::{Duration, Instant};

use crate::battery::{BatteryMonitor, TrayView};
use crate::connection::Connection;
use crate::engine::Engine;

/// Con los auriculares conectados se consulta cada 1,5 s, para notar el apagado en ≤ 3 s (NFR-03).
pub const ESPERA_CONECTADOS: Duration = Duration::from_millis(1500);
/// Apagados o sin receptor, se consulta en bucle con 0,2 s de pausa (NFR-02).
pub const ESPERA_DESCONECTADOS: Duration = Duration::from_millis(200);

/// El tiempo, inyectable para que las pruebas no esperen.
pub trait Clock {
    fn now(&self) -> Instant;
    fn sleep(&self, duracion: Duration);
}

/// El reloj de verdad.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn sleep(&self, duracion: Duration) {
        std::thread::sleep(duracion);
    }
}

/// El resultado de una consulta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paso {
    /// La nueva vista del icono, si cambió.
    pub vista: Option<TrayView>,
    /// Cuánto esperar hasta la siguiente consulta.
    pub espera: Duration,
}

#[derive(Debug)]
pub struct Monitor<E> {
    engine: E,
    bateria: BatteryMonitor,
}

impl<E: Engine> Monitor<E> {
    pub fn new(engine: E) -> Self {
        Self {
            engine,
            bateria: BatteryMonitor::default(),
        }
    }

    /// Hace una consulta. Si headsetcontrol falla, cuenta como auriculares no disponibles.
    pub fn step(&mut self, ahora: Instant) -> Paso {
        let conexion = self.engine.connection().unwrap_or(Connection::Off);
        let espera = match conexion {
            Connection::Connected(_) => ESPERA_CONECTADOS,
            Connection::Off | Connection::NoReceiver => ESPERA_DESCONECTADOS,
        };
        Paso {
            vista: self.bateria.update(conexion, ahora),
            espera,
        }
    }

    pub fn view(&self) -> Option<TrayView> {
        self.bateria.view()
    }

    /// Consulta mientras `seguir` devuelva `true`, y llama a `al_cambiar` con cada vista nueva.
    pub fn run(
        mut self,
        reloj: &impl Clock,
        mut al_cambiar: impl FnMut(TrayView),
        seguir: impl Fn() -> bool,
    ) {
        while seguir() {
            let paso = self.step(reloj.now());
            if let Some(vista) = paso.vista {
                al_cambiar(vista);
            }
            reloj.sleep(paso.espera);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use super::*;
    use crate::engine::tests::{FakeRunner, muestra};
    use crate::engine::{Device, HeadsetControlEngine, RunError};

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

    /// Reloj falso: no espera, solo anota cuánto le pidieron esperar.
    struct RelojFalso {
        inicio: Instant,
        esperas: RefCell<Vec<Duration>>,
    }

    impl Clock for RelojFalso {
        fn now(&self) -> Instant {
            self.inicio + self.esperas.borrow().iter().sum::<Duration>()
        }

        fn sleep(&self, duracion: Duration) {
            self.esperas.borrow_mut().push(duracion);
        }
    }

    #[test]
    fn run_avisa_de_cada_vista_nueva_y_espera_lo_que_toca() {
        let falso = FakeRunner::json(&muestra("g522-success-battery_available"));
        let reloj = RelojFalso {
            inicio: Instant::now(),
            esperas: RefCell::default(),
        };
        let vistas = RefCell::new(Vec::new());
        let vueltas = Cell::new(0);
        monitor(falso).run(
            &reloj,
            |v| vistas.borrow_mut().push(v),
            || {
                vueltas.set(vueltas.get() + 1);
                vueltas.get() <= 1
            },
        );
        assert_eq!(vistas.borrow().len(), 1);
        assert_eq!(*reloj.esperas.borrow(), [ESPERA_CONECTADOS]);
    }
}
