//! Pasos de FT-06 · Ecualizador paramétrico.

use cucumber::{given, then, when};
use g522_core::ajustes::Estado;
use g522_core::ecualizador::{CurvaPropia, con_banda, filtros_de};
use g522_core::parametrico::{Parametrico, con_filtro, desde_bandas, respuesta_db};
use g522_core::settings::{Clave, Setting};

use crate::Mundo;
use crate::ajustes::{elegir, respuesta_con_exito};

/// Las frecuencias de las 10 bandas, escritas aquí a mano para no comprobar el código consigo
/// mismo.
const FRECUENCIAS: [u16; 10] = [20, 50, 125, 250, 500, 1000, 2500, 5000, 10000, 20000];

/// "+4", "-2,5" o "1,4" → número.
fn numero(texto: &str) -> f64 {
    texto
        .replace(',', ".")
        .trim_start_matches('+')
        .parse()
        .expect("un número")
}

fn casi_igual(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-4
}

/// Los filtros que se ven en la vista paramétrica, sea lo aplicado un preset, una curva o un
/// ajuste paramétrico (RULE-19).
fn filtros_vistos(m: &mut Mundo) -> Parametrico {
    filtros_de(m.coordinador().ajustes().valor(Clave::Ecualizador))
}

fn pasar_a_parametrico(m: &mut Mundo) {
    m.coordinador().cambiar_vista(true);
}

/// Los filtros (Hz, dB, Q) que recibió headsetcontrol en la última llamada.
fn filtros_recibidos(m: &Mundo) -> Vec<(f64, f64, f64)> {
    let llamadas = m.falso.llamadas();
    let ultima = llamadas.last().expect("headsetcontrol no recibió nada");
    let posicion = ultima
        .iter()
        .position(|a| a == "--parametric-equalizer")
        .unwrap_or_else(|| panic!("headsetcontrol no recibió el paramétrico: {ultima:?}"));
    ultima[posicion + 1]
        .split(';')
        .map(|filtro| {
            let partes: Vec<&str> = filtro.split(',').collect();
            assert_eq!(partes.get(3), Some(&"peaking"), "{filtro}");
            let leer = |i: usize| partes[i].parse::<f64>().expect("un número");
            (leer(0), leer(1), leer(2))
        })
        .collect()
}

// US-21 · Ajustar los filtros del paramétrico

#[given("los G522 están conectados y el ecualizador está en modo paramétrico")]
fn conectados_en_parametrico(m: &mut Mundo) {
    pasar_a_parametrico(m);
}

#[given("el ecualizador está en modo paramétrico")]
fn en_parametrico(m: &mut Mundo) {
    pasar_a_parametrico(m);
}

#[when(regex = r"^pongo el filtro (\d+) en (\d+) Hz, ([+-]?[\d,]+) dB y Q ([\d,]+)$")]
fn pongo_el_filtro(m: &mut Mundo, n: usize, hz: f64, db: String, q: String) {
    let filtros = filtros_vistos(m);
    let nuevo = con_filtro(filtros, n - 1, hz, numero(&db) as f32, numero(&q) as f32);
    elegir(m, Setting::EqualizerParametric(nuevo));
}

#[then(
    regex = r"^headsetcontrol recibe el ecualizador paramétrico con el filtro (\d+) en (\d+) Hz, ([+-]?[\d,]+) dB y Q ([\d,]+)$"
)]
fn recibe_el_filtro(m: &mut Mundo, n: usize, hz: f64, db: String, q: String) {
    let (frecuencia, ganancia, ancho) = filtros_recibidos(m)[n - 1];
    assert_eq!(frecuencia, hz);
    assert!(casi_igual(ganancia, numero(&db)), "{ganancia}");
    assert!(casi_igual(ancho, numero(&q)), "{ancho}");
}

#[then("el ecualizador se muestra aplicado")]
fn ecualizador_aplicado(m: &mut Mundo) {
    assert_eq!(
        m.coordinador().ajustes().estado(Clave::Ecualizador),
        Estado::Aplicado
    );
}

#[given(
    regex = r"^está aplicada una curva de 10 bandas con ([+-]?[\d,]+) dB en la banda de 1 kHz$"
)]
fn curva_con_1k(m: &mut Mundo, db: String) {
    let curva = con_banda([0.0; 10], 5, numero(&db) as f32);
    elegir(m, Setting::EqualizerCurve(curva));
}

#[when("paso el ecualizador a modo paramétrico")]
fn paso_a_parametrico(m: &mut Mundo) {
    m.llamadas_antes = m.falso.llamadas().len();
    pasar_a_parametrico(m);
}

#[then("los 10 filtros se muestran en las frecuencias de las bandas, con sus ganancias y Q 0,7")]
fn filtros_en_las_bandas(m: &mut Mundo) {
    let curva = match m.coordinador().ajustes().valor(Clave::Ecualizador) {
        Some(Setting::EqualizerCurve(curva)) => curva,
        otro => panic!("sigue aplicada la curva de 10 bandas: {otro:?}"),
    };
    for (i, filtro) in filtros_vistos(m).iter().enumerate() {
        assert_eq!(filtro.frecuencia, FRECUENCIAS[i]);
        assert_eq!(filtro.ganancia, curva[i]);
        assert!(casi_igual(f64::from(filtro.q), 0.7));
    }
}

#[then(regex = r"^el filtro (\d+) se muestra en (\d+) Hz, ([+-]?[\d,]+) dB y Q ([\d,]+)$")]
fn el_filtro_se_muestra(m: &mut Mundo, n: usize, hz: u16, db: String, q: String) {
    let filtro = filtros_vistos(m)[n - 1];
    assert_eq!(filtro.frecuencia, hz);
    assert!(casi_igual(f64::from(filtro.ganancia), numero(&db)));
    assert!(casi_igual(f64::from(filtro.q), numero(&q)));
}

#[then("headsetcontrol no recibe nada")]
fn no_recibe_nada(m: &mut Mundo) {
    assert_eq!(m.falso.llamadas().len(), m.llamadas_antes);
}

#[then("el ecualizador sigue en modo paramétrico")]
fn sigue_en_parametrico(m: &mut Mundo) {
    assert!(m.coordinador().ajustes().vista_parametrica());
}

#[when(regex = r"^intento poner un filtro en (\d+) Hz y Q ([\d,]+)$")]
fn intento_pasar_del_limite(m: &mut Mundo, hz: f64, q: String) {
    let filtros = filtros_vistos(m);
    let ganancia = filtros[0].ganancia;
    m.parametrico_editado = Some(con_filtro(filtros, 0, hz, ganancia, numero(&q) as f32));
}

#[then(regex = r"^el filtro se queda en (\d+) Hz y Q ([\d,]+)$")]
fn el_filtro_se_queda(m: &mut Mundo, hz: u16, q: String) {
    let filtro = m
        .parametrico_editado
        .expect("antes hay que mover un filtro")[0];
    assert_eq!(filtro.frecuencia, hz);
    assert!(casi_igual(f64::from(filtro.q), numero(&q)));
}

#[given(
    regex = r"^apliqué la curva propia de 10 bandas (.+) y después ajusté un filtro en modo paramétrico$"
)]
fn propia_y_despues_un_filtro(m: &mut Mundo, nombre: String) {
    elegir(m, Setting::EqualizerCurve(con_banda([0.0; 10], 1, 2.5)));
    m.coordinador()
        .guardar_curva(&nombre)
        .expect("el nombre es válido");
    m.curva = Some(nombre);
    pasar_a_parametrico(m);
    let nuevo = con_filtro(filtros_vistos(m), 6, 3000.0, 3.5, 1.4);
    elegir(m, Setting::EqualizerParametric(nuevo));
}

#[when("vuelvo el ecualizador a 10 bandas")]
fn vuelvo_a_bandas(m: &mut Mundo) {
    if m.falso.sin_respuestas() {
        m.falso.responder_json(
            &respuesta_con_exito(&["CAP_EQUALIZER", "CAP_EQUALIZER_PRESET"]),
            true,
        );
    }
    m.coordinador().cambiar_vista(false);
}

#[then(regex = r"^headsetcontrol recibe de nuevo la curva (.+)$")]
fn recibe_de_nuevo_la_curva(m: &mut Mundo, nombre: String) {
    let Some(CurvaPropia::Bandas(curva)) = m.coordinador().ajustes().curvas().curva(&nombre) else {
        panic!("{nombre} no es una curva propia de 10 bandas");
    };
    let llamadas = m.falso.llamadas();
    let ultima = llamadas.last().expect("headsetcontrol no recibió nada");
    let posicion = ultima
        .iter()
        .position(|a| a == "-e")
        .unwrap_or_else(|| panic!("headsetcontrol no recibió una curva: {ultima:?}"));
    let recibida: Vec<f32> = ultima[posicion + 1]
        .split(',')
        .map(|v| v.parse().expect("un número"))
        .collect();
    assert_eq!(recibida, curva);
}

// US-22 · Ver y arrastrar la curva paramétrica

#[given(
    regex = r"^el ecualizador paramétrico tiene solo el filtro (\d+) activo, en (\d+) Hz, ([+-]?[\d,]+) dB y Q ([\d,]+)$"
)]
fn solo_un_filtro_activo(m: &mut Mundo, n: usize, hz: f64, db: String, q: String) {
    m.parametrico_editado = Some(con_filtro(
        desde_bandas([0.0; 10]),
        n - 1,
        hz,
        numero(&db) as f32,
        numero(&q) as f32,
    ));
}

#[when("miro la curva")]
fn miro_la_curva(_m: &mut Mundo) {}

#[then(regex = r"^la curva sube ([+-]?[\d,]+) dB en (\d+) Hz$")]
fn la_curva_sube(m: &mut Mundo, db: String, hz: f64) {
    let filtros = m
        .parametrico_editado
        .expect("antes hay que ajustar los filtros");
    let respuesta = respuesta_db(hz, &filtros);
    assert!((respuesta - numero(&db)).abs() < 0.05, "{respuesta}");
}

#[then(regex = r"^se queda a menos de ([\d,]+) dB de cero en (\d+) Hz y en (\d+) kHz$")]
fn cerca_de_cero(m: &mut Mundo, maximo: String, hz: f64, khz: f64) {
    let filtros = m
        .parametrico_editado
        .expect("antes hay que ajustar los filtros");
    for f in [hz, khz * 1000.0] {
        let respuesta = respuesta_db(f, &filtros);
        assert!(respuesta.abs() < numero(&maximo), "{f} Hz: {respuesta}");
    }
}

#[when(
    regex = r"^arrastro el punto del filtro (\d+) hasta (\d+) Hz y ([+-]?[\d,]+) dB y lo suelto$"
)]
fn arrastro_el_punto(m: &mut Mundo, n: usize, hz: f64, db: String) {
    // Al soltar, la ventana envía el filtro donde quedó el punto; su Q no cambia.
    let filtros = filtros_vistos(m);
    let q = filtros[n - 1].q;
    let nuevo = con_filtro(filtros, n - 1, hz, numero(&db) as f32, q);
    elegir(m, Setting::EqualizerParametric(nuevo));
}

#[then(
    regex = r"^headsetcontrol recibe el ecualizador paramétrico con el filtro (\d+) en (\d+) Hz y ([+-]?[\d,]+) dB$"
)]
fn recibe_el_filtro_arrastrado(m: &mut Mundo, n: usize, hz: f64, db: String) {
    let (frecuencia, ganancia, _) = filtros_recibidos(m)[n - 1];
    assert_eq!(frecuencia, hz);
    assert!(casi_igual(ganancia, numero(&db)), "{ganancia}");
}

#[given("he ajustado el ecualizador paramétrico a mano")]
fn parametrico_a_mano(m: &mut Mundo) {
    pasar_a_parametrico(m);
    let nuevo = con_filtro(filtros_vistos(m), 6, 3000.0, 3.5, 1.4);
    elegir(m, Setting::EqualizerParametric(nuevo));
}

#[then(regex = r"^(.+) aparece en la lista de curvas propias como paramétrica$")]
fn aparece_como_parametrica(m: &mut Mundo, nombre: String) {
    assert!(matches!(
        m.coordinador().ajustes().curvas().curva(&nombre),
        Some(CurvaPropia::Parametrica(_))
    ));
}
