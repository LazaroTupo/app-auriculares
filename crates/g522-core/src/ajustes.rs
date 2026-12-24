//! Lo que la aplicación sabe de cada ajuste: el valor elegido y si los auriculares lo tienen
//! (FR-24). Los G522 no permiten leer sus ajustes, así que este estado es la fuente de la verdad.

use std::collections::BTreeMap;

use crate::ecualizador::Curvas;
use crate::engine::Outcome;
use crate::settings::{Clave, Setting};
use crate::textos::{Idioma, Texto};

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
    pub fn texto(self, idioma: Idioma) -> &'static str {
        match self {
            Self::SinAplicar => Texto::SinAplicar,
            Self::Pendiente => Texto::Pendiente,
            Self::Aplicado => Texto::Aplicado,
        }
        .en(idioma)
    }
}

/// El perfil que existe desde el primer ajuste que se cambia, si no había ninguno (RULE-11).
pub const PERFIL_INICIAL: &str = "Predeterminado";

/// Por qué no se puede hacer algo con un perfil.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErrorDePerfil {
    #[error("Escribe un nombre.")]
    Vacio,
    #[error("Ya hay un perfil con ese nombre.")]
    Repetido,
    #[error("Es el perfil activo: antes de borrarlo, activa otro.")]
    EsElActivo,
    #[error("Ese perfil no existe.")]
    NoExiste,
}

impl ErrorDePerfil {
    /// Lo que se le dice al usuario, en su idioma.
    pub fn texto(self, idioma: Idioma) -> &'static str {
        match self {
            Self::Vacio => Texto::EscribeUnNombre,
            Self::Repetido => Texto::PerfilRepetido,
            Self::EsElActivo => Texto::PerfilActivoNoSeBorra,
            Self::NoExiste => Texto::PerfilNoExiste,
        }
        .en(idioma)
    }
}

/// Los valores de un perfil que no es el activo (RULE-14).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PerfilGuardado {
    pub valores: BTreeMap<Clave, Setting>,
    /// El último valor de 10 bandas del perfil (RULE-20).
    pub ultima_de_bandas: Option<Setting>,
}

/// Los ajustes del perfil activo (el valor elegido de cada uno y su estado), los demás perfiles y
/// las curvas propias del ecualizador, que son de todos los perfiles.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ajustes {
    valores: BTreeMap<Clave, (Setting, Estado)>,
    /// El nombre del perfil activo: sus valores son los de arriba (FR-30). `None` hasta el primer
    /// cambio (RULE-11).
    activo: Option<String>,
    /// Los demás perfiles, con nombres únicos (RULE-13).
    otros: BTreeMap<String, PerfilGuardado>,
    curvas: Curvas,
    /// El último valor de 10 bandas (preset o curva), para volver a él desde el paramétrico
    /// (RULE-20).
    ultima_de_bandas: Option<Setting>,
    /// La vista del ecualizador que eligió el usuario: paramétrica o de 10 bandas (RULE-19).
    vista_parametrica: bool,
    /// El idioma de la interfaz (FR-45); sin elegir, español (RULE-22).
    idioma: Idioma,
}

impl Ajustes {
    pub fn curvas(&self) -> &Curvas {
        &self.curvas
    }

    pub fn curvas_mut(&mut self) -> &mut Curvas {
        &mut self.curvas
    }

    /// El nombre del perfil activo, si ya hay uno.
    pub fn perfil_activo(&self) -> Option<&str> {
        self.activo.as_deref()
    }

    /// Los nombres de todos los perfiles, en orden alfabético.
    pub fn nombres_de_perfiles(&self) -> Vec<String> {
        let mut nombres: Vec<String> = self
            .otros
            .keys()
            .cloned()
            .chain(self.activo.clone())
            .collect();
        nombres.sort();
        nombres
    }

    /// Comprueba un nombre de perfil y lo devuelve sin espacios a los lados. `actual` es el nombre
    /// que tiene ahora el perfil, al renombrarlo.
    pub fn validar_nombre_de_perfil(
        &self,
        nombre: &str,
        actual: Option<&str>,
    ) -> Result<String, ErrorDePerfil> {
        let limpio = nombre.trim();
        if limpio.is_empty() {
            return Err(ErrorDePerfil::Vacio);
        }
        let existe = self.otros.contains_key(limpio) || self.activo.as_deref() == Some(limpio);
        if existe && actual != Some(limpio) {
            return Err(ErrorDePerfil::Repetido);
        }
        Ok(limpio.to_string())
    }

    /// Crea un perfil con los ajustes actuales y lo deja activo (FR-26). El que estaba activo se
    /// queda con los mismos ajustes.
    pub fn crear_perfil(&mut self, nombre: &str) -> Result<String, ErrorDePerfil> {
        let nombre = self.validar_nombre_de_perfil(nombre, None)?;
        if let Some(anterior) = self.activo.take() {
            let copia = self.instantanea();
            self.otros.insert(anterior, copia);
        }
        self.activo = Some(nombre.clone());
        Ok(nombre)
    }

    /// Los valores del perfil activo, para guardarlos como un perfil más.
    fn instantanea(&self) -> PerfilGuardado {
        PerfilGuardado {
            valores: self
                .valores
                .iter()
                .map(|(clave, (valor, _))| (*clave, *valor))
                .collect(),
            ultima_de_bandas: self.ultima_de_bandas,
        }
    }

    /// Activa otro perfil (FR-29): el que estaba activo se guarda tal cual, y los valores del nuevo
    /// quedan pendientes hasta que headsetcontrol los confirme. Devuelve los ajustes que hay que
    /// enviar; si el perfil ya era el activo, ninguno.
    pub fn activar_perfil(&mut self, nombre: &str) -> Result<Vec<Setting>, ErrorDePerfil> {
        if self.activo.as_deref() == Some(nombre) {
            return Ok(Vec::new());
        }
        let destino = self.otros.remove(nombre).ok_or(ErrorDePerfil::NoExiste)?;
        if let Some(anterior) = self.activo.take() {
            let copia = self.instantanea();
            self.otros.insert(anterior, copia);
        }
        self.valores.clear();
        self.ultima_de_bandas = destino.ultima_de_bandas;
        for ajuste in destino.valores.into_values() {
            self.poner(ajuste, Estado::Pendiente);
        }
        self.activo = Some(nombre.to_string());
        Ok(self.valores.values().map(|(valor, _)| *valor).collect())
    }

    /// Cambia el nombre de un perfil, sin tocar sus ajustes (FR-27).
    pub fn renombrar_perfil(&mut self, de: &str, a: &str) -> Result<String, ErrorDePerfil> {
        let es_el_activo = self.activo.as_deref() == Some(de);
        if !es_el_activo && !self.otros.contains_key(de) {
            return Err(ErrorDePerfil::NoExiste);
        }
        let nuevo = self.validar_nombre_de_perfil(a, Some(de))?;
        if es_el_activo {
            self.activo = Some(nuevo.clone());
        } else if let Some(perfil) = self.otros.remove(de) {
            self.otros.insert(nuevo.clone(), perfil);
        }
        Ok(nuevo)
    }

    /// Borra un perfil que no es el activo (FR-28, RULE-12).
    pub fn borrar_perfil(&mut self, nombre: &str) -> Result<(), ErrorDePerfil> {
        if self.activo.as_deref() == Some(nombre) {
            return Err(ErrorDePerfil::EsElActivo);
        }
        self.otros
            .remove(nombre)
            .map(|_| ())
            .ok_or(ErrorDePerfil::NoExiste)
    }

    /// Añade perfiles importados sin tocar los que hay: un nombre repetido se añade con sufijo,
    /// por ejemplo "Juegos (2)" (RULE-13). Devuelve los nombres con que quedaron.
    pub fn importar_perfiles(&mut self, perfiles: Vec<(String, PerfilGuardado)>) -> Vec<String> {
        perfiles
            .into_iter()
            .map(|(nombre, perfil)| {
                let base = match nombre.trim() {
                    "" => Texto::PerfilImportado.en(self.idioma),
                    limpio => limpio,
                };
                let mut candidato = base.to_string();
                let mut numero = 2;
                while self.validar_nombre_de_perfil(&candidato, None).is_err() {
                    candidato = format!("{base} ({numero})");
                    numero += 1;
                }
                self.otros.insert(candidato.clone(), perfil);
                candidato
            })
            .collect()
    }

    /// Los demás perfiles, para guardarlos.
    pub fn otros_perfiles(&self) -> impl Iterator<Item = (&str, &PerfilGuardado)> + '_ {
        self.otros
            .iter()
            .map(|(nombre, perfil)| (nombre.as_str(), perfil))
    }

    /// Pone el nombre del perfil activo, tal como estaba guardado.
    pub fn poner_perfil_activo(&mut self, nombre: Option<String>) {
        self.activo = nombre;
    }

    /// Pone un perfil que no es el activo, tal como estaba guardado.
    pub fn poner_otro_perfil(&mut self, nombre: &str, perfil: PerfilGuardado) {
        self.otros.insert(nombre.to_string(), perfil);
    }

    /// Los ajustes que guarda un perfil, el activo o cualquiera de los demás.
    pub fn ajustes_de_perfil(&self, nombre: &str) -> Option<Vec<Setting>> {
        if self.activo.as_deref() == Some(nombre) {
            return Some(self.instantanea().valores.into_values().collect());
        }
        self.otros
            .get(nombre)
            .map(|perfil| perfil.valores.values().copied().collect())
    }

    /// Recuerda un valor de 10 bandas (RULE-20), y con un ajuste paramétrico pasa a la vista
    /// paramétrica, la única en la que se puede ver (RULE-21).
    fn al_cambiar_ecualizador(&mut self, ajuste: Setting) {
        self.recordar_bandas(ajuste);
        if matches!(ajuste, Setting::EqualizerParametric(_)) {
            self.vista_parametrica = true;
        }
    }

    pub fn idioma(&self) -> Idioma {
        self.idioma
    }

    pub fn poner_idioma(&mut self, idioma: Idioma) {
        self.idioma = idioma;
    }

    pub fn vista_parametrica(&self) -> bool {
        self.vista_parametrica
    }

    pub fn poner_vista(&mut self, parametrica: bool) {
        self.vista_parametrica = parametrica;
    }

    /// El valor al que se vuelve desde el paramétrico: el último de 10 bandas, o la curva plana si
    /// no hubo ninguno (RULE-20).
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

    /// Elige un valor: queda pendiente hasta que headsetcontrol confirme que se aplicó.
    pub fn elegir(&mut self, ajuste: Setting) {
        if self.activo.is_none() {
            self.activo = Some(Texto::PerfilInicial.en(self.idioma).into());
        }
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

    /// Prepara la reaplicación del perfil activo (FR-35, FR-37): deja todos sus ajustes
    /// pendientes y los devuelve para enviarlos, incluidos los que ya lo estaban. Sin perfil no
    /// hay nada que aplicar (RULE-16).
    pub fn para_reaplicar(&mut self) -> Vec<Setting> {
        if self.activo.is_none() {
            return Vec::new();
        }
        self.valores
            .values_mut()
            .map(|(valor, estado)| {
                *estado = Estado::Pendiente;
                *valor
            })
            .collect()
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

    #[test]
    fn los_estados_y_los_errores_de_perfil_se_leen_en_ingles() {
        assert_eq!(Estado::Pendiente.texto(Idioma::Ingles), "Pending");
        assert_eq!(Estado::Aplicado.texto(Idioma::Ingles), "Applied");
        assert_eq!(
            ErrorDePerfil::EsElActivo.texto(Idioma::Ingles),
            "It is the active profile: activate another one before deleting it."
        );
        assert_eq!(
            ErrorDePerfil::Repetido.texto(Idioma::Espanol),
            ErrorDePerfil::Repetido.to_string()
        );
    }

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

    fn de_perfil(ajustes: &Ajustes, nombre: &str) -> Vec<Setting> {
        ajustes.ajustes_de_perfil(nombre).expect("el perfil existe")
    }

    #[test]
    fn sin_cambios_no_hay_perfil_activo() {
        let ajustes = Ajustes::default();
        assert_eq!(ajustes.perfil_activo(), None);
        assert!(ajustes.nombres_de_perfiles().is_empty());
    }

    #[test]
    fn el_primer_cambio_crea_el_perfil_predeterminado() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::Sidetone(3));
        assert_eq!(ajustes.perfil_activo(), Some(PERFIL_INICIAL));
        assert_eq!(ajustes.nombres_de_perfiles(), [PERFIL_INICIAL]);
    }

    #[test]
    fn crear_un_perfil_lo_deja_activo_con_los_ajustes_actuales() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::EqualizerPreset(3));
        ajustes.elegir(Setting::Sidetone(3));
        assert_eq!(ajustes.crear_perfil("  Juegos "), Ok("Juegos".into()));
        assert_eq!(ajustes.perfil_activo(), Some("Juegos"));
        assert_eq!(ajustes.nombres_de_perfiles(), ["Juegos", PERFIL_INICIAL]);
        let juegos = de_perfil(&ajustes, "Juegos");
        assert!(juegos.contains(&Setting::EqualizerPreset(3)));
        assert!(juegos.contains(&Setting::Sidetone(3)));
        assert_eq!(de_perfil(&ajustes, PERFIL_INICIAL), juegos);
    }

    #[test]
    fn un_cambio_se_guarda_solo_en_el_perfil_activo() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::Sidetone(3));
        ajustes.crear_perfil("Juegos").unwrap();
        ajustes.elegir(Setting::Sidetone(5));
        assert!(de_perfil(&ajustes, "Juegos").contains(&Setting::Sidetone(5)));
        assert!(de_perfil(&ajustes, PERFIL_INICIAL).contains(&Setting::Sidetone(3)));
    }

    #[test]
    fn un_nombre_de_perfil_vacio_o_repetido_no_vale() {
        let mut ajustes = Ajustes::default();
        ajustes.crear_perfil("Juegos").unwrap();
        assert_eq!(ajustes.crear_perfil("Juegos"), Err(ErrorDePerfil::Repetido));
        assert_eq!(ajustes.crear_perfil("   "), Err(ErrorDePerfil::Vacio));
        assert_eq!(
            ErrorDePerfil::Repetido.to_string(),
            "Ya hay un perfil con ese nombre."
        );
    }

    #[test]
    fn activar_un_perfil_trae_sus_ajustes_pendientes_y_guarda_el_anterior() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::Sidetone(2));
        ajustes.crear_perfil("Películas").unwrap();
        ajustes.crear_perfil("Juegos").unwrap();
        ajustes.elegir(Setting::Sidetone(5));
        let enviar = ajustes.activar_perfil("Películas").unwrap();
        assert_eq!(enviar, [Setting::Sidetone(2)]);
        assert_eq!(ajustes.perfil_activo(), Some("Películas"));
        assert_eq!(ajustes.estado(Clave::Sidetone), Estado::Pendiente);
        assert!(de_perfil(&ajustes, "Juegos").contains(&Setting::Sidetone(5)));
    }

    #[test]
    fn activar_el_perfil_activo_no_envia_nada() {
        let mut ajustes = Ajustes::default();
        ajustes.crear_perfil("Juegos").unwrap();
        assert_eq!(ajustes.activar_perfil("Juegos"), Ok(vec![]));
    }

    #[test]
    fn activar_un_perfil_que_no_existe_falla() {
        let mut ajustes = Ajustes::default();
        assert_eq!(ajustes.activar_perfil("Cine"), Err(ErrorDePerfil::NoExiste));
    }

    #[test]
    fn renombrar_un_perfil_conserva_sus_ajustes() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::Sidetone(2));
        ajustes.crear_perfil("Películas").unwrap();
        ajustes.crear_perfil("Juegos").unwrap();
        assert_eq!(
            ajustes.renombrar_perfil("Películas", " Cine "),
            Ok("Cine".into())
        );
        assert_eq!(de_perfil(&ajustes, "Cine"), [Setting::Sidetone(2)]);
        assert!(ajustes.ajustes_de_perfil("Películas").is_none());
        assert_eq!(
            ajustes.renombrar_perfil("Juegos", "Partidas"),
            Ok("Partidas".into())
        );
        assert_eq!(ajustes.perfil_activo(), Some("Partidas"));
    }

    #[test]
    fn renombrar_a_un_nombre_que_ya_existe_falla() {
        let mut ajustes = Ajustes::default();
        ajustes.crear_perfil("Cine").unwrap();
        ajustes.crear_perfil("Juegos").unwrap();
        assert_eq!(
            ajustes.renombrar_perfil("Cine", "Juegos"),
            Err(ErrorDePerfil::Repetido)
        );
        assert_eq!(
            ajustes.renombrar_perfil("Radio", "Música"),
            Err(ErrorDePerfil::NoExiste)
        );
    }

    #[test]
    fn se_borra_un_perfil_que_no_esta_activo() {
        let mut ajustes = Ajustes::default();
        ajustes.crear_perfil("Cine").unwrap();
        ajustes.crear_perfil("Juegos").unwrap();
        assert_eq!(ajustes.borrar_perfil("Cine"), Ok(()));
        assert_eq!(ajustes.nombres_de_perfiles(), ["Juegos"]);
    }

    #[test]
    fn no_se_puede_borrar_el_perfil_activo() {
        let mut ajustes = Ajustes::default();
        ajustes.crear_perfil("Juegos").unwrap();
        assert_eq!(
            ajustes.borrar_perfil("Juegos"),
            Err(ErrorDePerfil::EsElActivo)
        );
        assert_eq!(ajustes.nombres_de_perfiles(), ["Juegos"]);
        assert_eq!(
            ErrorDePerfil::EsElActivo.to_string(),
            "Es el perfil activo: antes de borrarlo, activa otro."
        );
    }

    #[test]
    fn reaplicar_devuelve_todos_los_ajustes_del_perfil_y_los_deja_pendientes() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::EqualizerPreset(3));
        ajustes.elegir(Setting::Lights(false));
        ajustes.registrar(&[Outcome {
            setting: Setting::EqualizerPreset(3),
            applied: true,
            error: None,
        }]);
        assert_eq!(ajustes.estado(Clave::Ecualizador), Estado::Aplicado);
        let enviar = ajustes.para_reaplicar();
        assert_eq!(
            enviar,
            [Setting::EqualizerPreset(3), Setting::Lights(false)]
        );
        assert_eq!(ajustes.estado(Clave::Ecualizador), Estado::Pendiente);
        assert_eq!(ajustes.estado(Clave::Luces), Estado::Pendiente);
    }

    #[test]
    fn sin_perfil_no_hay_nada_que_reaplicar() {
        let mut ajustes = Ajustes::default();
        // El sidetone leído de los auriculares no crea ningún perfil.
        ajustes.leido(Setting::Sidetone(4));
        assert_eq!(ajustes.perfil_activo(), None);
        assert!(ajustes.para_reaplicar().is_empty());
        assert_eq!(ajustes.estado(Clave::Sidetone), Estado::Aplicado);
    }

    #[test]
    fn importar_un_nombre_repetido_le_anade_un_sufijo_y_no_toca_el_original() {
        let mut ajustes = Ajustes::default();
        ajustes.elegir(Setting::Sidetone(3));
        ajustes.crear_perfil("Juegos").unwrap();
        let importado = |nivel| PerfilGuardado {
            valores: BTreeMap::from([(Clave::Sidetone, Setting::Sidetone(nivel))]),
            ultima_de_bandas: None,
        };
        let nombres = ajustes.importar_perfiles(vec![
            ("Juegos".into(), importado(7)),
            ("Juegos".into(), importado(8)),
            ("Llamadas".into(), importado(5)),
        ]);
        assert_eq!(nombres, ["Juegos (2)", "Juegos (3)", "Llamadas"]);
        assert_eq!(ajustes.perfil_activo(), Some("Juegos"));
        assert_eq!(de_perfil(&ajustes, "Juegos"), [Setting::Sidetone(3)]);
        assert_eq!(de_perfil(&ajustes, "Juegos (2)"), [Setting::Sidetone(7)]);
    }

    #[test]
    fn el_idioma_empieza_en_espanol_y_se_puede_cambiar() {
        let mut ajustes = Ajustes::default();
        assert_eq!(ajustes.idioma(), Idioma::Espanol);
        ajustes.poner_idioma(Idioma::Ingles);
        assert_eq!(ajustes.idioma(), Idioma::Ingles);
    }

    #[test]
    fn el_perfil_inicial_se_llama_en_el_idioma_elegido() {
        let mut ajustes = Ajustes::default();
        ajustes.poner_idioma(Idioma::Ingles);
        ajustes.elegir(Setting::Sidetone(3));
        assert_eq!(ajustes.perfil_activo(), Some("Default"));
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
        assert_eq!(Estado::Aplicado.texto(Idioma::Espanol), "Aplicado");
        assert_eq!(Estado::Pendiente.texto(Idioma::Espanol), "Pendiente");
        assert_eq!(Estado::SinAplicar.texto(Idioma::Espanol), "Sin aplicar");
    }
}
