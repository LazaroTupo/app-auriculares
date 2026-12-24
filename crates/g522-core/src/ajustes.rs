//! Lo que la aplicación sabe de cada ajuste: el valor elegido y si los auriculares lo tienen
//! (FR-24). Los G522 no permiten leer sus ajustes, así que este estado es la fuente de la verdad.

use std::collections::BTreeMap;

use crate::ecualizador::Curvas;
use crate::engine::Outcome;
use crate::settings::{Clave, Setting};

/// Si los auriculares tienen el valor elegido (FR-24).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    /// Nunca se aplicó: los auriculares no dejan saber qué tienen (RULE-09).
    #[default]
    SinAplicar,
    /// Elegido, pero los auriculares todavía no lo confirmaron (RULE-08).
    Pendiente,
    /// headsetcontrol confirmó que se aplicó.
    Aplicado,
}

impl Estado {
    /// El texto que se ve junto al ajuste (`docs/ui/style-guide.md`).
    pub fn texto(self) -> &'static str {
        match self {
            Self::SinAplicar => "Sin aplicar",
            Self::Pendiente => "Pendiente",
            Self::Aplicado => "Aplicado",
        }
    }
}

/// El valor elegido de cada ajuste y su estado, y las curvas propias del ecualizador.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ajustes {
    valores: BTreeMap<Clave, (Setting, Estado)>,
    curvas: Curvas,
    /// El último valor de 10 bandas (preset o curva), para volver a él desde el paramétrico
    /// (RULE-20).
    ultima_de_bandas: Option<Setting>,
    /// La vista del ecualizador que eligió el usuario: paramétrica o de 10 bandas (RULE-19).
    vista_parametrica: bool,
}

impl Ajustes {
    pub fn curvas(&self) -> &Curvas {
        &self.curvas
    }

    pub fn curvas_mut(&mut self) -> &mut Curvas {
        &mut self.curvas
    }

    /// Elige un valor: queda pendiente hasta que headsetcontrol confirme que se aplicó.
    /// El valor al que se vuelve desde el paramétrico: el último de 10 bandas, o la curva plana si
    /// no hubo ninguno (RULE-20).
    /// Recuerda un valor de 10 bandas (RULE-20), y con un ajuste paramétrico pasa a la vista
    /// paramétrica, la única en la que se puede ver (RULE-21).
    fn al_cambiar_ecualizador(&mut self, ajuste: Setting) {
        self.recordar_bandas(ajuste);
        if matches!(ajuste, Setting::EqualizerParametric(_)) {
            self.vista_parametrica = true;
        }
    }

    pub fn vista_parametrica(&self) -> bool {
        self.vista_parametrica
    }

    pub fn poner_vista(&mut self, parametrica: bool) {
        self.vista_parametrica = parametrica;
    }

    pub fn de_vuelta_a_bandas(&self) -> Setting {
        self.ultima_de_bandas
            .unwrap_or(Setting::EqualizerCurve([0.0; 10]))
    }

    pub fn ultima_de_bandas(&self) -> Option<Setting> {
        self.ultima_de_bandas
    }

    /// Recuerda un valor de 10 bandas guardado, aunque no sea el activo.
    pub fn recordar_bandas(&mut self, ajuste: Setting) {
        if matches!(
            ajuste,
            Setting::EqualizerPreset(_) | Setting::EqualizerCurve(_)
        ) {
            self.ultima_de_bandas = Some(ajuste);
        }
    }

    pub fn elegir(&mut self, ajuste: Setting) {
        self.al_cambiar_ecualizador(ajuste);
        self.valores
            .insert(ajuste.clave(), (ajuste, Estado::Pendiente));
    }

    /// Anota lo que headsetcontrol confirmó. Un resultado que ya no corresponde al valor elegido
    /// (porque entretanto se eligió otro) no cambia nada.
    pub fn registrar(&mut self, resultados: &[Outcome]) {
        for resultado in resultados.iter().filter(|r| r.applied) {
            if let Some((valor, estado)) = self.valores.get_mut(&resultado.setting.clave())
                && *valor == resultado.setting
            {
                *estado = Estado::Aplicado;
            }
        }
    }

    /// Anota un valor leído de los auriculares (el sidetone, FR-19): es lo que tienen, así que
    /// queda aplicado. No pisa un cambio pendiente del usuario (RULE-08); si coincide con él, lo
    /// confirma. Devuelve si cambió algo.
    pub fn leido(&mut self, ajuste: Setting) -> bool {
        let clave = ajuste.clave();
        match self.valores.get(&clave) {
            Some((valor, Estado::Pendiente)) if *valor != ajuste => false,
            Some((valor, Estado::Aplicado)) if *valor == ajuste => false,
            _ => {
                self.valores.insert(clave, (ajuste, Estado::Aplicado));
                true
            }
        }
    }

    pub fn valor(&self, clave: Clave) -> Option<Setting> {
        self.valores.get(&clave).map(|(valor, _)| *valor)
    }

    /// Pone un valor con su estado, tal como estaba guardado.
    pub fn poner(&mut self, ajuste: Setting, estado: Estado) {
        self.al_cambiar_ecualizador(ajuste);
        self.valores.insert(ajuste.clave(), (ajuste, estado));
    }

    /// Cada ajuste con valor, con su estado.
    pub fn valores(&self) -> impl Iterator<Item = (Setting, Estado)> + '_ {
        self.valores.values().copied()
    }

    pub fn estado(&self, clave: Clave) -> Estado {
        self.valores
            .get(&clave)
            .map_or(Estado::SinAplicar, |(_, estado)| *estado)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parametrico::desde_bandas;

    fn resultado(setting: Setting, applied: bool) -> Outcome {
        Outcome {
            setting,
            applied,
            error: (!applied).then(|| "Invalid parameter".into()),
        }
    }

    #[test]
    fn sin_elegir_nada_todo_esta_sin_aplicar() {
        let ajustes = Ajustes::default();
        assert_eq!(ajustes.estado(Clave::Ecualizador), Estado::SinAplicar);
        assert_eq!(ajustes.valor(Clave::Ecualizador), None);
    }

    #[test]
    fn lo_elegido_queda_pendiente() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::EqualizerPreset(3));
        assert_eq!(
            ajustes.valor(Clave::Ecualizador),
            Some(Setting::EqualizerPreset(3))
        );
        assert_eq!(ajustes.estado(Clave::Ecualizador), Estado::Pendiente);
    }

    #[test]
    fn lo_confirmado_queda_aplicado() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::EqualizerPreset(3));
        ajustes.registrar(&[resultado(Setting::EqualizerPreset(3), true)]);
        assert_eq!(ajustes.estado(Clave::Ecualizador), Estado::Aplicado);
    }

    #[test]
    fn si_no_se_confirma_sigue_pendiente() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::Lights(false));
        ajustes.registrar(&[resultado(Setting::Lights(false), false)]);
        assert_eq!(ajustes.estado(Clave::Luces), Estado::Pendiente);
    }

    #[test]
    fn el_ecualizador_tiene_un_solo_valor() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::EqualizerPreset(3));
        ajustes.elegir(Setting::EqualizerCurve([1.0; 10]));
        assert_eq!(
            ajustes.valor(Clave::Ecualizador),
            Some(Setting::EqualizerCurve([1.0; 10]))
        );
    }

    #[test]
    fn un_resultado_de_un_valor_anterior_no_marca_el_nuevo() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::EqualizerPreset(1));
        ajustes.elegir(Setting::EqualizerPreset(3));
        ajustes.registrar(&[resultado(Setting::EqualizerPreset(1), true)]);
        assert_eq!(ajustes.estado(Clave::Ecualizador), Estado::Pendiente);
    }

    #[test]
    fn lo_leido_de_los_auriculares_queda_aplicado() {
        let mut ajustes = Ajustes::default();
        assert!(ajustes.leido(Setting::Sidetone(3)));
        assert_eq!(ajustes.valor(Clave::Sidetone), Some(Setting::Sidetone(3)));
        assert_eq!(ajustes.estado(Clave::Sidetone), Estado::Aplicado);
        assert!(
            !ajustes.leido(Setting::Sidetone(3)),
            "leer lo mismo no cambia nada"
        );
    }

    #[test]
    fn lo_leido_no_pisa_un_cambio_pendiente() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::Sidetone(5));
        assert!(!ajustes.leido(Setting::Sidetone(3)));
        assert_eq!(ajustes.valor(Clave::Sidetone), Some(Setting::Sidetone(5)));
        assert_eq!(ajustes.estado(Clave::Sidetone), Estado::Pendiente);
    }

    #[test]
    fn lo_leido_confirma_un_cambio_pendiente_que_coincide() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::Sidetone(5));
        assert!(ajustes.leido(Setting::Sidetone(5)));
        assert_eq!(ajustes.estado(Clave::Sidetone), Estado::Aplicado);
    }

    #[test]
    fn lo_leido_corrige_un_valor_cambiado_fuera_de_la_aplicacion() {
        let mut ajustes = Ajustes::default();
        ajustes.leido(Setting::Sidetone(3));
        assert!(ajustes.leido(Setting::Sidetone(6)));
        assert_eq!(ajustes.valor(Clave::Sidetone), Some(Setting::Sidetone(6)));
    }

    #[test]
    fn al_volver_a_bandas_se_recupera_la_ultima_curva() {
        let mut ajustes = Ajustes::default();
        let curva = [1.0; 10];
        ajustes.elegir(Setting::EqualizerCurve(curva));
        ajustes.elegir(Setting::EqualizerParametric(desde_bandas(curva)));
        assert_eq!(ajustes.de_vuelta_a_bandas(), Setting::EqualizerCurve(curva));
    }

    #[test]
    fn un_preset_tambien_cuenta_como_ultimo_valor_de_bandas() {
        let mut ajustes = Ajustes::default();
        ajustes.poner(Setting::EqualizerPreset(2), Estado::Aplicado);
        ajustes.elegir(Setting::EqualizerParametric(desde_bandas([0.0; 10])));
        assert_eq!(ajustes.de_vuelta_a_bandas(), Setting::EqualizerPreset(2));
    }

    #[test]
    fn sin_valor_de_bandas_previo_se_vuelve_a_la_curva_plana() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::EqualizerParametric(desde_bandas([0.0; 10])));
        assert_eq!(
            ajustes.de_vuelta_a_bandas(),
            Setting::EqualizerCurve([0.0; 10])
        );
    }

    #[test]
    fn se_puede_recordar_un_valor_de_bandas_guardado() {
        let mut ajustes = Ajustes::default();
        ajustes.recordar_bandas(Setting::EqualizerCurve([2.0; 10]));
        assert_eq!(
            ajustes.ultima_de_bandas(),
            Some(Setting::EqualizerCurve([2.0; 10]))
        );
    }

    #[test]
    fn la_vista_empieza_en_10_bandas() {
        assert!(!Ajustes::default().vista_parametrica());
    }

    #[test]
    fn elegir_un_parametrico_pasa_a_la_vista_parametrica() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::EqualizerParametric(desde_bandas([0.0; 10])));
        assert!(ajustes.vista_parametrica());
    }

    #[test]
    fn elegir_un_preset_no_cambia_la_vista() {
        let mut ajustes = Ajustes::default();
        ajustes.poner_vista(true);
        ajustes.elegir(Setting::EqualizerPreset(3));
        assert!(ajustes.vista_parametrica());
    }

    #[test]
    fn cada_estado_tiene_su_texto_sin_emojis() {
        assert_eq!(Estado::Aplicado.texto(), "Aplicado");
        assert_eq!(Estado::Pendiente.texto(), "Pendiente");
        assert_eq!(Estado::SinAplicar.texto(), "Sin aplicar");
    }
}
