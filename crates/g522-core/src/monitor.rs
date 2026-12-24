//! El coordinador: consulta a headsetcontrol a su ritmo, avisa cuando el icono tiene que cambiar
//! y, entre consulta y consulta, aplica lo que le pide la ventana (`docs/architecture.md`,
//! "Monitor de conexión" y "Aplicador").

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::ajustes::Ajustes;
use crate::battery::{Aviso, Avisos, BatteryMonitor, TrayView};
use crate::connection::Connection;
use crate::engine::Engine;
use crate::settings::Setting;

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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paso {
    /// La nueva vista del icono, si cambió.
    pub vista: Option<TrayView>,
    /// El aviso de batería baja, si toca (FR-12).
    pub aviso: Option<Aviso>,
    /// Cuánto esperar hasta la siguiente consulta.
    pub espera: Duration,
}

/// Lo que el coordinador manda al resto de la aplicación.
#[derive(Debug, Clone, PartialEq)]
pub enum Evento {
    /// El icono tiene que mostrar esto.
    Vista(TrayView),
    /// Hay que avisar de batería baja.
    Aviso(Aviso),
    /// Los ajustes cambiaron: la ventana tiene que mostrar esto.
    Ajustes(Ajustes),
}

#[derive(Debug)]
pub struct Monitor<E> {
    engine: E,
    bateria: BatteryMonitor,
    avisos: Avisos,
    ajustes: Ajustes,
}

impl<E: Engine> Monitor<E> {
    pub fn new(engine: E) -> Self {
        Self {
            engine,
            bateria: BatteryMonitor::default(),
            avisos: Avisos::default(),
            ajustes: Ajustes::default(),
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
            aviso: self.avisos.revisar(conexion),
            espera,
        }
    }

    pub fn view(&self) -> Option<TrayView> {
        self.bateria.view()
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
        &self.ajustes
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
        while seguir() {
            let paso = self.step(reloj.now());
            if let Some(vista) = paso.vista {
                al_suceder(Evento::Vista(vista));
            }
            if let Some(aviso) = paso.aviso {
                al_suceder(Evento::Aviso(aviso));
            }
            if let Some(Orden::Aplicar(ajuste)) = buzon.esperar(paso.espera) {
                al_suceder(Evento::Ajustes(self.aplicar(ajuste).clone()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;

    use super::*;
    use crate::ajustes::Estado;
    use crate::engine::tests::{FakeRunner, muestra};
    use crate::engine::{Device, HeadsetControlEngine, RunError};
    use crate::settings::Clave;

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
        assert!(matches!(eventos[..], [Evento::Vista(_)]), "{eventos:?}");
        assert_eq!(esperas, [ESPERA_CONECTADOS]);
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

    #[test]
    fn sin_ventana_el_buzon_espera_igual_en_lugar_de_girar_en_vacio() {
        let (enviar, recibir) = std::sync::mpsc::channel::<Orden>();
        drop(enviar);
        let antes = Instant::now();
        assert_eq!(recibir.esperar(Duration::from_millis(30)), None);
        assert!(antes.elapsed() >= Duration::from_millis(30));
    }
}
