//! El ecualizador de 10 bandas (FT-03): de qué curva se parte, cómo se cambia una banda, las
//! curvas propias con nombre y lo que ofrece el desplegable de la ventana.

use std::collections::BTreeMap;

use crate::settings::{PRESETS, Setting};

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

/// El nombre de una banda para el lector de pantalla: "20 Hz", "1 kHz", "2,5 kHz".
pub fn nombre_de_banda(banda: usize) -> String {
    let rotulo = BANDAS.get(banda).copied().unwrap_or("?");
    match rotulo.strip_suffix('k') {
        Some(kilohercios) => format!("{kilohercios} kHz"),
        None => format!("{rotulo} Hz"),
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

/// Las curvas propias, con nombres únicos (FR-16, FR-17).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Curvas(BTreeMap<String, Curva>);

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

    pub fn guardar(&mut self, nombre: &str, curva: Curva) -> Result<(), NombreInvalido> {
        let nombre = self.validar(nombre, None)?;
        self.0.insert(nombre, curva);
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

    pub fn curva(&self, nombre: &str) -> Option<Curva> {
        self.0.get(nombre).copied()
    }

    /// El nombre de la curva propia igual a `curva`, si la hay.
    pub fn nombre_de(&self, curva: &Curva) -> Option<&str> {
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
    /// La curva que se ha movido a mano y no está guardada. Solo aparece mientras es la activa.
    AMano,
}

impl Opcion {
    pub fn texto(&self) -> String {
        match self {
            Self::Preset(numero) => PRESETS
                .get(usize::from(*numero))
                .map_or_else(|| format!("Preset {numero}"), |nombre| nombre.to_string()),
            Self::Propia(nombre) => format!("Curva propia: {nombre}"),
            Self::AMano => "Curva ajustada a mano (sin guardar)".into(),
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
    lista.extend(
        curvas
            .nombres()
            .into_iter()
            .map(|nombre| Opcion::Propia(nombre.to_string())),
    );
    let elegida = match valor {
        Some(Setting::EqualizerPreset(numero)) => {
            lista.iter().position(|o| *o == Opcion::Preset(numero))
        }
        Some(Setting::EqualizerCurve(curva)) => match curvas.nombre_de(&curva) {
            Some(nombre) => lista
                .iter()
                .position(|o| matches!(o, Opcion::Propia(p) if p == nombre)),
            None => {
                lista.push(Opcion::AMano);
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
        assert_eq!(nombre_de_banda(0), "20 Hz");
        assert_eq!(nombre_de_banda(5), "1 kHz");
        assert_eq!(nombre_de_banda(6), "2,5 kHz");
        assert_eq!(nombre_de_banda(9), "20 kHz");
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
        assert_eq!(curvas.curva("Películas"), Some([1.0; 10]));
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
        assert_eq!(curvas.curva("Películas"), Some([1.0; 10]));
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
        assert_eq!(curvas.nombre_de(&[1.0; 10]), Some("Cine"));
        assert_eq!(curvas.nombre_de(&PLANA), None);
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

    #[test]
    fn cada_opcion_tiene_su_texto() {
        assert_eq!(Opcion::Preset(3).texto(), "Gaming - FPS");
        assert_eq!(Opcion::Propia("Cine".into()).texto(), "Curva propia: Cine");
        assert_eq!(Opcion::AMano.texto(), "Curva ajustada a mano (sin guardar)");
    }
}
