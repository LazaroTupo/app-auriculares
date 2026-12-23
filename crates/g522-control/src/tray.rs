//! US-04: el icono de G522 Control en la bandeja de Cinnamon (StatusNotifierItem, con ksni).
//! Cinnamon lo muestra a través de `xapp-sn-watcher`.

/// Lo que la bandeja pide al resto de la aplicación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orden {
    AbrirVentana,
    Salir,
}

pub struct Bandeja {
    ordenes: async_channel::Sender<Orden>,
}

impl Bandeja {
    pub fn new(ordenes: async_channel::Sender<Orden>) -> Self {
        Self { ordenes }
    }
}

impl ksni::Tray for Bandeja {
    /// Un clic en el icono abre el menú (NFR-13: cambiar de perfil en 2 clics).
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "g522-control".into()
    }

    fn title(&self) -> String {
        "G522 Control".into()
    }

    fn icon_name(&self) -> String {
        "audio-headset".into()
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        vec![
            opcion(
                "Abrir G522 Control",
                "preferences-system",
                Orden::AbrirVentana,
            ),
            ksni::MenuItem::Separator,
            opcion("Salir", "application-exit", Orden::Salir),
        ]
    }
}

fn opcion(etiqueta: &str, icono: &str, orden: Orden) -> ksni::MenuItem<Bandeja> {
    ksni::menu::StandardItem {
        label: etiqueta.into(),
        icon_name: icono.into(),
        activate: Box::new(move |bandeja: &mut Bandeja| {
            // El canal no tiene límite: enviar nunca bloquea el hilo de la bandeja.
            let _ = bandeja.ordenes.try_send(orden);
        }),
        ..Default::default()
    }
    .into()
}

#[cfg(test)]
mod tests {
    use ksni::{MenuItem, Tray};

    use super::*;

    fn etiquetas(bandeja: &Bandeja) -> Vec<String> {
        bandeja
            .menu()
            .into_iter()
            .filter_map(|item| match item {
                MenuItem::Standard(i) => Some(i.label),
                _ => None,
            })
            .collect()
    }

    fn activar(bandeja: &mut Bandeja, etiqueta: &str) {
        let item = bandeja
            .menu()
            .into_iter()
            .find_map(|item| match item {
                MenuItem::Standard(i) if i.label == etiqueta => Some(i),
                _ => None,
            })
            .expect("el menú tiene esa opción");
        (item.activate)(bandeja);
    }

    #[test]
    fn el_menu_ofrece_abrir_la_ventana_y_salir() {
        let (tx, _rx) = async_channel::unbounded();
        assert_eq!(
            etiquetas(&Bandeja::new(tx)),
            ["Abrir G522 Control", "Salir"]
        );
    }

    #[test]
    fn cada_opcion_envia_su_orden() {
        let (tx, rx) = async_channel::unbounded();
        let mut bandeja = Bandeja::new(tx);
        activar(&mut bandeja, "Abrir G522 Control");
        activar(&mut bandeja, "Salir");
        assert_eq!(rx.try_recv(), Ok(Orden::AbrirVentana));
        assert_eq!(rx.try_recv(), Ok(Orden::Salir));
    }
}
