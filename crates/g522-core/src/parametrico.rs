//! El ecualizador paramétrico (FT-06): 10 filtros de tipo peaking, cada uno con su frecuencia,
//! su ganancia y su Q. En los G522 es el mismo ecualizador que el de 10 bandas (request 0004).

use std::f64::consts::PI;

use crate::ecualizador::{Curva, MAX_DB, MIN_DB};

/// Las frecuencias de las 10 bandas (las del preset Default), en Hz.
pub const FRECUENCIAS_DE_BANDAS: [u16; 10] =
    [20, 50, 125, 250, 500, 1000, 2500, 5000, 10000, 20000];
pub const FRECUENCIA_MIN: u16 = 20;
pub const FRECUENCIA_MAX: u16 = 20_000;
pub const Q_MIN: f32 = 0.1;
pub const Q_MAX: f32 = 7.9;
pub const PASO_Q: f32 = 0.1;
/// El Q con el que se parte: los G522 lo redondean a 22/32, el mismo que usan las 10 bandas
/// (RULE-19).
pub const Q_INICIAL: f32 = 0.7;

/// Un filtro peaking.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Filtro {
    /// En Hz enteros, de 20 a 20 000.
    pub frecuencia: u16,
    /// En dB, de −6 a +6 en pasos de 0,5.
    pub ganancia: f32,
    /// El ancho: de 0,1 a 7,9 en pasos de 0,1. Más alto, más estrecho.
    pub q: f32,
}

/// Los 10 filtros del ecualizador paramétrico.
pub type Parametrico = [Filtro; 10];

/// El paramétrico que suena igual que una curva de 10 bandas: sus frecuencias, sus ganancias y
/// Q 0,7 (RULE-19).
pub fn desde_bandas(curva: Curva) -> Parametrico {
    std::array::from_fn(|i| Filtro {
        frecuencia: FRECUENCIAS_DE_BANDAS[i],
        ganancia: curva[i],
        q: Q_INICIAL,
    })
}

/// Los filtros con el filtro `indice` cambiado, dentro de los límites: frecuencia entera de 20 a
/// 20 000 Hz, ganancia en pasos de 0,5 dB dentro de ±6 y Q en pasos de 0,1 de 0,1 a 7,9 (FR-42).
pub fn con_filtro(
    mut filtros: Parametrico,
    indice: usize,
    frecuencia: f64,
    ganancia: f32,
    q: f32,
) -> Parametrico {
    if let Some(filtro) = filtros.get_mut(indice) {
        *filtro = Filtro {
            frecuencia: frecuencia
                .round()
                .clamp(f64::from(FRECUENCIA_MIN), f64::from(FRECUENCIA_MAX))
                as u16,
            ganancia: ((ganancia * 2.0).round() / 2.0).clamp(MIN_DB, MAX_DB),
            // Dividir, no multiplicar por 0,1: así 1,4 es el mismo número que la constante.
            q: ((q * 10.0).round() / 10.0).clamp(Q_MIN, Q_MAX),
        };
    }
    filtros
}

/// La respuesta en dB de los filtros a la frecuencia `f`, con la fórmula estándar del filtro
/// peaking (RBJ) a 48 kHz. Es la forma aproximada de la curva que se dibuja (FR-44).
pub fn respuesta_db(f: f64, filtros: &[Filtro]) -> f64 {
    const FS: f64 = 48_000.0;
    let w = 2.0 * PI * f / FS;
    let modulo = |c0: f64, c1: f64, c2: f64| {
        let re = c0 + c1 * w.cos() + c2 * (2.0 * w).cos();
        let im = -(c1 * w.sin() + c2 * (2.0 * w).sin());
        re * re + im * im
    };
    filtros
        .iter()
        .map(|filtro| {
            let a = 10f64.powf(f64::from(filtro.ganancia) / 40.0);
            let w0 = 2.0 * PI * f64::from(filtro.frecuencia) / FS;
            let alfa = w0.sin() / (2.0 * f64::from(filtro.q));
            let numerador = modulo(1.0 + alfa * a, -2.0 * w0.cos(), 1.0 - alfa * a);
            let denominador = modulo(1.0 + alfa / a, -2.0 * w0.cos(), 1.0 - alfa / a);
            10.0 * (numerador / denominador).log10()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plano() -> Parametrico {
        desde_bandas([0.0; 10])
    }

    #[test]
    fn desde_las_bandas_cada_filtro_queda_en_su_frecuencia_con_su_ganancia_y_q_0_7() {
        let curva = [0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, -1.5];
        let filtros = desde_bandas(curva);
        for (i, filtro) in filtros.iter().enumerate() {
            assert_eq!(filtro.frecuencia, FRECUENCIAS_DE_BANDAS[i]);
            assert_eq!(filtro.ganancia, curva[i]);
            assert_eq!(filtro.q, Q_INICIAL);
        }
        assert_eq!(
            filtros[5],
            Filtro {
                frecuencia: 1000,
                ganancia: 3.0,
                q: 0.7
            }
        );
    }

    #[test]
    fn cambiar_un_filtro_deja_los_demas_igual() {
        let filtros = con_filtro(plano(), 2, 180.0, 4.0, 1.4);
        assert_eq!(
            filtros[2],
            Filtro {
                frecuencia: 180,
                ganancia: 4.0,
                q: 1.4
            }
        );
        assert_eq!(filtros[3], plano()[3]);
    }

    #[test]
    fn los_valores_se_quedan_dentro_de_los_limites() {
        let filtro = con_filtro(plano(), 0, 25_000.0, 7.0, 9.0)[0];
        assert_eq!(
            (filtro.frecuencia, filtro.ganancia, filtro.q),
            (20_000, 6.0, 7.9)
        );
        let filtro = con_filtro(plano(), 0, 5.0, -9.0, 0.0)[0];
        assert_eq!(
            (filtro.frecuencia, filtro.ganancia, filtro.q),
            (20, -6.0, 0.1)
        );
    }

    #[test]
    fn los_valores_se_redondean_a_sus_pasos() {
        let filtro = con_filtro(plano(), 0, 180.4, 2.3, 1.44)[0];
        assert_eq!(
            (filtro.frecuencia, filtro.ganancia, filtro.q),
            (180, 2.5, 1.4)
        );
    }

    #[test]
    fn la_curva_de_un_solo_filtro_sube_en_su_frecuencia_y_vuelve_a_cero_lejos() {
        let filtros = con_filtro(plano(), 2, 180.0, 4.0, 1.4);
        assert!((respuesta_db(180.0, &filtros) - 4.0).abs() < 0.05);
        assert!(respuesta_db(20.0, &filtros).abs() < 0.5);
        assert!(respuesta_db(20_000.0, &filtros).abs() < 0.5);
    }

    #[test]
    fn los_filtros_vecinos_se_suman() {
        let filtros = con_filtro(con_filtro(plano(), 4, 500.0, 4.0, 0.7), 5, 1000.0, 4.0, 0.7);
        assert!(respuesta_db(707.0, &filtros) > 6.0);
    }
}
