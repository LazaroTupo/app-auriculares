//! El idioma en que se pintan la ventana y sus diálogos, que viven en el hilo de GTK (FT-07). La
//! bandeja y los avisos, que corren en otros hilos, reciben el idioma de los ajustes.

use std::cell::Cell;

use g522_core::textos::{Idioma, Texto};

thread_local! {
    static ACTUAL: Cell<Idioma> = const { Cell::new(Idioma::Espanol) };
}

/// El idioma de ahora; sin elegir, español (RULE-22).
pub fn actual() -> Idioma {
    ACTUAL.with(Cell::get)
}

pub fn poner(idioma: Idioma) {
    ACTUAL.with(|a| a.set(idioma));
}

/// Un texto en el idioma de ahora.
pub fn t(texto: Texto) -> &'static str {
    texto.en(actual())
}

/// Un texto con sus datos, en el idioma de ahora.
pub fn tc(texto: Texto, datos: &[&str]) -> String {
    texto.con(actual(), datos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_textos_siguen_el_idioma_puesto() {
        poner(Idioma::Ingles);
        assert_eq!(t(Texto::Salir), "Quit");
        assert_eq!(tc(Texto::Bateria, &["47"]), "Battery: 47 %");
        poner(Idioma::Espanol);
        assert_eq!(t(Texto::Salir), "Salir");
    }
}
