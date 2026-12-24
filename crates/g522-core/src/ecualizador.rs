//! El ecualizador (FT-03 y FT-06): de qué curva se parte, cómo se cambia una banda, el paso
//! entre 10 bandas y paramétrico, las curvas propias con nombre y lo que ofrece el desplegable.

use std::collections::BTreeMap;

use crate::parametrico::{Filtro, Parametrico, desde_bandas};
use crate::settings::{PRESETS, Setting};
use crate::textos::{Idioma, Texto};

/// Una curva: la ganancia en dB de cada una de las 10 bandas.
pub type Curva = [f32; 10];

/// Los rótulos de las 10 bandas, de 20 Hz a 20 kHz (las frecuencias del preset Default).
pub const BANDAS: [&str; 10] = [
    "20", "50", "125", "250", "500", "1k", "2,5k", "5k", "10k", "20k",
];
pub const MIN_DB: f32 = -6.0;
pub const MAX_DB: f32 = 6.0;
/// La interfaz usa pasos de 0,5 dB, aunque los G522 admiten 0,05 (FR-15).
pub const PASO_DB: f32 = 0.5;

/// Las ganancias de los 5 presets en las 10 bandas, como las muestra G HUB. Son aproximadas:
/// algunos presets usan en los auriculares otras frecuencias o anchos.
pub const GANANCIAS_DE_PRESETS: [Curva; 5] = [
    [0.0; 10],
    [3.0, 2.5, 1.75, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.5, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.75],
    [0.0, 0.0, 0.0, -1.0, -1.0, 3.75, 4.5, 1.75, 1.5, 1.5],
    [4.0, 3.0, 2.0, -0.5, -0.5, 1.0, 2.0, 1.5, 0.5, -0.5],
];

/// De qué curva parte quien mueve una banda: la curva elegida, las ganancias del preset
/// (redondeadas a pasos de 0,5 dB) o la plana si no hay nada elegido.
pub fn curva_de(valor: Option<Setting>) -> Curva {
    match valor {
        Some(Setting::EqualizerCurve(curva)) => curva,
        Some(Setting::EqualizerPreset(numero)) => GANANCIAS_DE_PRESETS
            .get(usize::from(numero))
            .map_or([0.0; 10], |ganancias| ganancias.map(en_pasos)),
        _ => [0.0; 10],
    }
}

/// La curva con una banda cambiada, en pasos de 0,5 dB y dentro de −6…+6 dB (FR-15).
pub fn con_banda(mut curva: Curva, banda: usize, db: f32) -> Curva {
    if let Some(valor) = curva.get_mut(banda) {
        *valor = en_pasos(db);
    }
    curva
}

/// El rótulo de una banda bajo su escala: "2,5k" en español y "2.5k" en inglés (RULE-24).
pub fn rotulo_de_banda(banda: usize, idioma: Idioma) -> String {
    let rotulo = BANDAS.get(banda).copied().unwrap_or("?");
    match idioma {
        Idioma::Espanol => rotulo.to_string(),
        Idioma::Ingles => rotulo.replace(',', "."),
    }
}

/// El nombre de una banda para el lector de pantalla: "20 Hz", "1 kHz", "2,5 kHz".
pub fn nombre_de_banda(banda: usize, idioma: Idioma) -> String {
    let rotulo = rotulo_de_banda(banda, idioma);
    match rotulo.strip_suffix('k') {
        Some(kilohercios) => format!("{kilohercios} kHz"),
        None => format!("{rotulo} Hz"),
    }
}

/// Una ganancia como se ve sobre su banda: "+3,5" en español y "+3.5" en inglés (RULE-24).
pub fn texto_de_ganancia(db: f32, idioma: Idioma) -> String {
    let signo = if db < 0.0 { "−" } else { "+" };
    format!("{signo}{}", idioma.numero(f64::from(db.abs()), 1))
}

/// Si el valor del ecualizador es un ajuste paramétrico.
pub fn es_parametrico(valor: Option<Setting>) -> bool {
    matches!(valor, Some(Setting::EqualizerParametric(_)))
}

/// El Q que usan los G522 en las bandas y en casi todos los filtros de los presets: 22/32.
const Q_G522: f32 = 22.0 / 32.0;

const fn filtro(frecuencia: u16, ganancia: f32, q: f32) -> Filtro {
    Filtro {
        frecuencia,
        ganancia,
        q,
    }
}

/// Los filtros exactos de los 5 presets, como los define G HUB: datos de los G522 que documenta
/// headsetcontrol 4.4.0 (request 0006). Algunos no usan las 10 frecuencias de las bandas.
pub const FILTROS_DE_PRESETS: [Parametrico; 5] = [
    [
        filtro(20, 0.0, Q_G522),
        filtro(50, 0.0, Q_G522),
        filtro(125, 0.0, Q_G522),
        filtro(250, 0.0, Q_G522),
        filtro(500, 0.0, Q_G522),
        filtro(1000, 0.0, Q_G522),
        filtro(2500, 0.0, Q_G522),
        filtro(5000, 0.0, Q_G522),
        filtro(10000, 0.0, Q_G522),
        filtro(20000, 0.0, Q_G522),
    ],
    [
        filtro(20, 3.0, Q_G522),
        filtro(50, 2.5, Q_G522),
        filtro(125, 1.75, Q_G522),
        filtro(250, 1.0, 1.0),
        filtro(500, 0.0, Q_G522),
        filtro(1000, 0.0, Q_G522),
        filtro(2500, 0.0, Q_G522),
        filtro(5000, 0.0, Q_G522),
        filtro(10000, 0.0, Q_G522),
        filtro(20000, 0.0, Q_G522),
    ],
    [
        filtro(20, 0.0, Q_G522),
        filtro(50, 0.0, Q_G522),
        filtro(250, 0.5, Q_G522),
        filtro(400, 0.5, Q_G522),
        filtro(800, 0.75, Q_G522),
        filtro(1500, 1.0, Q_G522),
        filtro(2500, 1.25, Q_G522),
        filtro(5000, 1.5, Q_G522),
        filtro(10000, 1.75, Q_G522),
        filtro(19000, 2.75, Q_G522),
    ],
    [
        filtro(20, 0.0, Q_G522),
        filtro(50, 0.0, Q_G522),
        filtro(125, 0.0, Q_G522),
        filtro(400, -1.0, Q_G522),
        filtro(800, -1.0, Q_G522),
        filtro(1250, 3.75, 2.0),
        filtro(2500, 4.5, 1.0),
        filtro(5000, 1.75, Q_G522),
        filtro(10000, 1.5, Q_G522),
        filtro(19000, 1.5, Q_G522),
    ],
    [
        filtro(20, 4.0, Q_G522),
        filtro(50, 3.0, Q_G522),
        filtro(125, 2.0, Q_G522),
        filtro(250, -0.5, Q_G522),
        filtro(500, -0.5, Q_G522),
        filtro(1000, 1.0, Q_G522),
        filtro(2500, 2.0, Q_G522),
        filtro(5000, 1.5, Q_G522),
        filtro(10000, 0.5, Q_G522),
        filtro(20000, -0.5, Q_G522),
    ],
];

/// Los filtros con los que se ve un valor en la vista paramétrica (RULE-19): los exactos de un
/// preset, las 10 bandas de una curva con Q 0,7, o los propios de un ajuste paramétrico.
pub fn filtros_de(valor: Option<Setting>) -> Parametrico {
    match valor {
        Some(Setting::EqualizerParametric(filtros)) => filtros,
        Some(Setting::EqualizerPreset(numero)) => FILTROS_DE_PRESETS
            .get(usize::from(numero))
            .copied()
            .unwrap_or_else(|| desde_bandas([0.0; 10])),
        otro => desde_bandas(curva_de(otro)),
    }
}

/// Lo que se guarda como curva propia a partir del valor actual del ecualizador.
pub fn propia_de(valor: Option<Setting>) -> CurvaPropia {
    match valor {
        Some(Setting::EqualizerParametric(filtros)) => CurvaPropia::Parametrica(filtros),
        otro => CurvaPropia::Bandas(curva_de(otro)),
    }
}

/// Redondea a pasos de 0,5 dB dentro de −6…+6 dB.
fn en_pasos(db: f32) -> f32 {
    ((db / PASO_DB).round() * PASO_DB).clamp(MIN_DB, MAX_DB)
}

/// Por qué no vale un nombre de curva.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NombreInvalido {
    #[error("Escribe un nombre.")]
    Vacio,
    #[error("Ya hay una curva con ese nombre.")]
    Repetido,
}

impl NombreInvalido {
    /// Lo que se le dice al usuario, en su idioma.
    pub fn texto(self, idioma: Idioma) -> &'static str {
        match self {
            Self::Vacio => Texto::EscribeUnNombre,
            Self::Repetido => Texto::CurvaRepetida,
        }
        .en(idioma)
    }
}

/// Una curva propia: de 10 bandas o paramétrica (FR-16).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CurvaPropia {
    Bandas(Curva),
    Parametrica(Parametrico),
}

impl CurvaPropia {
    /// El ajuste que la aplica.
    pub fn ajuste(&self) -> Setting {
        match *self {
            Self::Bandas(curva) => Setting::EqualizerCurve(curva),
            Self::Parametrica(filtros) => Setting::EqualizerParametric(filtros),
        }
    }
}

impl From<Curva> for CurvaPropia {
    fn from(curva: Curva) -> Self {
        Self::Bandas(curva)
    }
}

impl From<Parametrico> for CurvaPropia {
    fn from(filtros: Parametrico) -> Self {
        Self::Parametrica(filtros)
    }
}

/// Las curvas propias, con nombres únicos (FR-16, FR-17).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Curvas(BTreeMap<String, CurvaPropia>);

impl Curvas {
    /// Comprueba un nombre y lo devuelve sin espacios a los lados. `actual` es el nombre que
    /// tiene ahora la curva, al renombrarla.
    pub fn validar(&self, nombre: &str, actual: Option<&str>) -> Result<String, NombreInvalido> {
        let limpio = nombre.trim();
        if limpio.is_empty() {
            return Err(NombreInvalido::Vacio);
        }
        if self.0.contains_key(limpio) && actual != Some(limpio) {
            return Err(NombreInvalido::Repetido);
        }
        Ok(limpio.to_string())
    }

    pub fn guardar(
        &mut self,
        nombre: &str,
        curva: impl Into<CurvaPropia>,
    ) -> Result<(), NombreInvalido> {
        let nombre = self.validar(nombre, None)?;
        self.0.insert(nombre, curva.into());
        Ok(())
    }

    pub fn renombrar(&mut self, de: &str, a: &str) -> Result<(), NombreInvalido> {
        let nuevo = self.validar(a, Some(de))?;
        if let Some(curva) = self.0.remove(de) {
            self.0.insert(nuevo, curva);
        }
        Ok(())
    }

    pub fn borrar(&mut self, nombre: &str) {
        self.0.remove(nombre);
    }

    /// Los nombres, en orden alfabético.
    pub fn nombres(&self) -> Vec<&str> {
        self.0.keys().map(String::as_str).collect()
    }

    pub fn curva(&self, nombre: &str) -> Option<CurvaPropia> {
        self.0.get(nombre).copied()
    }

    /// El nombre de la curva propia igual a `curva`, si la hay.
    pub fn nombre_de(&self, curva: &CurvaPropia) -> Option<&str> {
        self.0
            .iter()
            .find(|(_, propia)| *propia == curva)
            .map(|(nombre, _)| nombre.as_str())
    }
}

/// Una opción del desplegable del ecualizador.
#[derive(Debug, Clone, PartialEq)]
pub enum Opcion {
    Preset(u8),
    Propia(String),
    PropiaParametrica(String),
    /// La curva que se ha movido a mano y no está guardada. Solo aparece mientras es la activa.
    AMano,
    /// Lo mismo, con el ecualizador paramétrico.
    AManoParametrico,
}

impl Opcion {
    /// Si es una curva propia, su nombre.
    pub fn nombre_propio(&self) -> Option<&str> {
        match self {
            Self::Propia(nombre) | Self::PropiaParametrica(nombre) => Some(nombre),
            _ => None,
        }
    }
}

impl Opcion {
    /// El texto en el desplegable. Los presets llevan su nombre de G HUB (RULE-23).
    pub fn texto(&self, idioma: Idioma) -> String {
        match self {
            Self::Preset(numero) => PRESETS.get(usize::from(*numero)).map_or_else(
                || Texto::PresetNumero.con(idioma, &[&numero.to_string()]),
                |nombre| nombre.to_string(),
            ),
            Self::Propia(nombre) => Texto::CurvaPropia.con(idioma, &[nombre]),
            Self::PropiaParametrica(nombre) => Texto::CurvaPropiaParametrica.con(idioma, &[nombre]),
            Self::AMano => Texto::CurvaAMano.en(idioma).into(),
            Self::AManoParametrico => Texto::ParametricoAMano.en(idioma).into(),
        }
    }
}

/// Las opciones del desplegable (presets, curvas propias y, si toca, la curva a mano) y cuál
/// corresponde al valor del ecualizador.
pub fn opciones(valor: Option<Setting>, curvas: &Curvas) -> (Vec<Opcion>, Option<usize>) {
    let mut lista: Vec<Opcion> = (0..PRESETS.len())
        .filter_map(|n| u8::try_from(n).ok())
        .map(Opcion::Preset)
        .collect();
    lista.extend(curvas.0.iter().map(|(nombre, curva)| match curva {
        CurvaPropia::Bandas(_) => Opcion::Propia(nombre.clone()),
        CurvaPropia::Parametrica(_) => Opcion::PropiaParametrica(nombre.clone()),
    }));
    let elegida = match valor {
        Some(Setting::EqualizerPreset(numero)) => {
            lista.iter().position(|o| *o == Opcion::Preset(numero))
        }
        Some(Setting::EqualizerCurve(curva)) => match curvas.nombre_de(&curva.into()) {
            Some(nombre) => lista
                .iter()
                .position(|o| matches!(o, Opcion::Propia(p) if p == nombre)),
            None => {
                lista.push(Opcion::AMano);
                Some(lista.len() - 1)
            }
        },
        Some(Setting::EqualizerParametric(filtros)) => match curvas.nombre_de(&filtros.into()) {
            Some(nombre) => lista
                .iter()
                .position(|o| matches!(o, Opcion::PropiaParametrica(p) if p == nombre)),
            None => {
                lista.push(Opcion::AManoParametrico);
                Some(lista.len() - 1)
            }
        },
        _ => None,
    };
    (lista, elegida)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_bandas_y_las_ganancias_siguen_el_idioma() {
        assert_eq!(rotulo_de_banda(6, Idioma::Espanol), "2,5k");
        assert_eq!(rotulo_de_banda(6, Idioma::Ingles), "2.5k");
        assert_eq!(nombre_de_banda(6, Idioma::Ingles), "2.5 kHz");
        assert_eq!(texto_de_ganancia(3.5, Idioma::Espanol), "+3,5");
        assert_eq!(texto_de_ganancia(3.5, Idioma::Ingles), "+3.5");
        assert_eq!(texto_de_ganancia(-1.0, Idioma::Ingles), "−1.0");
        assert_eq!(texto_de_ganancia(-0.0, Idioma::Espanol), "+0,0");
    }

    #[test]
    fn las_opciones_y_los_nombres_de_curva_se_leen_en_ingles() {
        assert_eq!(Opcion::Preset(3).texto(Idioma::Ingles), "Gaming - FPS");
        assert_eq!(
            Opcion::Propia("Cine".into()).texto(Idioma::Ingles),
            "Custom curve: Cine"
        );
        assert_eq!(
            Opcion::AMano.texto(Idioma::Ingles),
            "Hand-tuned curve (not saved)"
        );
        assert_eq!(
            NombreInvalido::Repetido.texto(Idioma::Ingles),
            "There is already a curve with that name."
        );
    }

    const PLANA: Curva = [0.0; 10];

    #[test]
    fn sin_nada_elegido_se_parte_de_la_curva_plana() {
        assert_eq!(curva_de(None), PLANA);
    }

    #[test]
    fn desde_un_preset_se_parte_de_sus_ganancias_en_pasos_de_medio_db() {
        assert_eq!(
            curva_de(Some(Setting::EqualizerPreset(3))),
            [0.0, 0.0, 0.0, -1.0, -1.0, 4.0, 4.5, 2.0, 1.5, 1.5]
        );
    }

    #[test]
    fn desde_una_curva_se_parte_de_ella() {
        let curva = [1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, -2.0];
        assert_eq!(curva_de(Some(Setting::EqualizerCurve(curva))), curva);
    }

    #[test]
    fn cada_banda_tiene_un_nombre_legible() {
        assert_eq!(nombre_de_banda(0, Idioma::Espanol), "20 Hz");
        assert_eq!(nombre_de_banda(5, Idioma::Espanol), "1 kHz");
        assert_eq!(nombre_de_banda(6, Idioma::Espanol), "2,5 kHz");
        assert_eq!(nombre_de_banda(9, Idioma::Espanol), "20 kHz");
    }

    #[test]
    fn cambiar_una_banda_deja_las_demas_igual() {
        let curva = con_banda(PLANA, 0, 3.0);
        assert_eq!(curva[0], 3.0);
        assert_eq!(curva[1..], PLANA[1..]);
    }

    #[test]
    fn las_bandas_van_en_pasos_de_medio_db_y_dentro_del_rango() {
        assert_eq!(con_banda(PLANA, 0, 7.0)[0], 6.0);
        assert_eq!(con_banda(PLANA, 0, -9.0)[0], -6.0);
        assert_eq!(con_banda(PLANA, 0, 2.3)[0], 2.5);
        assert_eq!(con_banda(PLANA, 0, 2.2)[0], 2.0);
    }

    #[test]
    fn se_guardan_curvas_con_nombre_sin_espacios_a_los_lados() {
        let mut curvas = Curvas::default();
        curvas.guardar("  Películas ", [1.0; 10]).unwrap();
        assert_eq!(curvas.nombres(), ["Películas"]);
        assert_eq!(
            curvas.curva("Películas"),
            Some(CurvaPropia::Bandas([1.0; 10]))
        );
    }

    #[test]
    fn un_nombre_vacio_o_repetido_no_vale() {
        let mut curvas = Curvas::default();
        curvas.guardar("Cine", PLANA).unwrap();
        assert_eq!(curvas.guardar("   ", PLANA), Err(NombreInvalido::Vacio));
        assert_eq!(curvas.guardar("Cine", PLANA), Err(NombreInvalido::Repetido));
    }

    #[test]
    fn renombrar_cambia_el_nombre_y_no_admite_uno_repetido() {
        let mut curvas = Curvas::default();
        curvas.guardar("Cine", [1.0; 10]).unwrap();
        curvas.guardar("Voz", PLANA).unwrap();
        assert_eq!(
            curvas.renombrar("Cine", "Voz"),
            Err(NombreInvalido::Repetido)
        );
        curvas.renombrar("Cine", "Películas").unwrap();
        assert_eq!(curvas.nombres(), ["Películas", "Voz"]);
        assert_eq!(
            curvas.curva("Películas"),
            Some(CurvaPropia::Bandas([1.0; 10]))
        );
        assert_eq!(curvas.renombrar("Voz", "Voz"), Ok(()));
    }

    #[test]
    fn borrar_quita_la_curva() {
        let mut curvas = Curvas::default();
        curvas.guardar("Cine", PLANA).unwrap();
        curvas.borrar("Cine");
        assert!(curvas.nombres().is_empty());
    }

    #[test]
    fn se_reconoce_la_curva_propia_por_sus_valores() {
        let mut curvas = Curvas::default();
        curvas.guardar("Cine", [1.0; 10]).unwrap();
        assert_eq!(curvas.nombre_de(&[1.0; 10].into()), Some("Cine"));
        assert_eq!(curvas.nombre_de(&PLANA.into()), None);
    }

    #[test]
    fn el_desplegable_ofrece_los_presets_y_marca_el_elegido() {
        let (lista, elegida) = opciones(Some(Setting::EqualizerPreset(2)), &Curvas::default());
        assert_eq!(lista.len(), 5);
        assert_eq!(lista[2], Opcion::Preset(2));
        assert_eq!(elegida, Some(2));
        assert_eq!(opciones(None, &Curvas::default()).1, None);
    }

    #[test]
    fn el_desplegable_ofrece_las_curvas_propias_y_marca_la_activa() {
        let mut curvas = Curvas::default();
        curvas.guardar("Cine", [1.0; 10]).unwrap();
        let (lista, elegida) = opciones(Some(Setting::EqualizerCurve([1.0; 10])), &curvas);
        assert_eq!(lista[5], Opcion::Propia("Cine".into()));
        assert_eq!(elegida, Some(5));
    }

    #[test]
    fn una_curva_movida_a_mano_aparece_como_sin_guardar() {
        let (lista, elegida) =
            opciones(Some(Setting::EqualizerCurve([2.0; 10])), &Curvas::default());
        assert_eq!(lista.last(), Some(&Opcion::AMano));
        assert_eq!(elegida, Some(lista.len() - 1));
    }

    fn un_parametrico() -> Parametrico {
        crate::parametrico::con_filtro(desde_bandas(PLANA), 2, 180.0, 4.0, 1.4)
    }

    #[test]
    fn una_curva_se_ve_en_parametrico_con_sus_bandas() {
        let curva = con_banda(PLANA, 5, 3.0);
        assert_eq!(
            filtros_de(Some(Setting::EqualizerCurve(curva))),
            desde_bandas(curva)
        );
        assert_eq!(filtros_de(None), desde_bandas(PLANA));
    }

    #[test]
    fn un_preset_se_ve_en_parametrico_con_sus_filtros_exactos() {
        let filtros = filtros_de(Some(Setting::EqualizerPreset(3)));
        assert_eq!(filtros[5], filtro(1250, 3.75, 2.0));
        assert_eq!(filtros[6], filtro(2500, 4.5, 1.0));
        assert_eq!(filtros[9].frecuencia, 19000);
    }

    #[test]
    fn un_parametrico_se_ve_con_sus_filtros() {
        let valor = Setting::EqualizerParametric(un_parametrico());
        assert_eq!(filtros_de(Some(valor)), un_parametrico());
        assert!(es_parametrico(Some(valor)));
        assert!(!es_parametrico(Some(Setting::EqualizerPreset(0))));
    }

    #[test]
    fn la_curva_propia_se_guarda_con_su_tipo() {
        assert_eq!(
            propia_de(Some(Setting::EqualizerParametric(un_parametrico()))),
            CurvaPropia::Parametrica(un_parametrico())
        );
        assert_eq!(
            propia_de(Some(Setting::EqualizerPreset(3))),
            CurvaPropia::Bandas(curva_de(Some(Setting::EqualizerPreset(3))))
        );
    }

    #[test]
    fn el_desplegable_marca_una_curva_propia_parametrica() {
        let mut curvas = Curvas::default();
        curvas.guardar("Voz clara", un_parametrico()).unwrap();
        let (lista, elegida) = opciones(
            Some(Setting::EqualizerParametric(un_parametrico())),
            &curvas,
        );
        assert_eq!(lista[5], Opcion::PropiaParametrica("Voz clara".into()));
        assert_eq!(elegida, Some(5));
        assert_eq!(
            lista[5].texto(Idioma::Espanol),
            "Curva propia: Voz clara (paramétrica)"
        );
    }

    #[test]
    fn un_parametrico_a_mano_aparece_como_sin_guardar() {
        let (lista, elegida) = opciones(
            Some(Setting::EqualizerParametric(un_parametrico())),
            &Curvas::default(),
        );
        assert_eq!(lista.last(), Some(&Opcion::AManoParametrico));
        assert_eq!(elegida, Some(lista.len() - 1));
        assert_eq!(
            Opcion::AManoParametrico.texto(Idioma::Espanol),
            "Ajuste paramétrico a mano (sin guardar)"
        );
    }

    #[test]
    fn cada_opcion_tiene_su_texto() {
        assert_eq!(Opcion::Preset(3).texto(Idioma::Espanol), "Gaming - FPS");
        assert_eq!(
            Opcion::Propia("Cine".into()).texto(Idioma::Espanol),
            "Curva propia: Cine"
        );
        assert_eq!(
            Opcion::AMano.texto(Idioma::Espanol),
            "Curva ajustada a mano (sin guardar)"
        );
    }
}
