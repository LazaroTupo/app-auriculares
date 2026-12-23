//! El icono de G522 Control en la bandeja de Cinnamon (StatusNotifierItem, con ksni). Cinnamon
//! lo muestra a través de `xapp-sn-watcher`. US-04: el icono y su menú; US-05: la batería.

use g522_core::battery::TrayView;

use crate::icon;

/// Lo que la bandeja pide al resto de la aplicación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orden {
    AbrirVentana,
    Salir,
}

pub struct Bandeja {
    ordenes: async_channel::Sender<Orden>,
    /// Lo que muestra el icono; `None` hasta la primera lectura.
    pub vista: Option<TrayView>,
    /// Familia de la fuente del número: la del escritorio, como en el panel.
    pub fuente: String,
}

impl Bandeja {
    pub fn new(ordenes: async_channel::Sender<Orden>) -> Self {
        Self {
            ordenes,
            vista: None,
            fuente: "Sans".into(),
        }
    }

    fn texto_de_bateria(&self) -> String {
        match self.vista {
            None => "Sin lectura de batería".into(),
            Some(TrayView { level: None, .. }) => "Auriculares desconectados".into(),
            Some(TrayView {
                level: Some(nivel),
                charging: true,
            }) => format!("Batería: {nivel} % (cargando)"),
            Some(TrayView {
                level: Some(nivel),
                charging: false,
            }) => format!("Batería: {nivel} %"),
        }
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

    /// Sin lecturas todavía se ve el icono de auriculares del tema. Con el porcentaje dibujado no
    /// se publica nombre: si hay ambos, la bandeja de Cinnamon muestra el del tema.
    fn icon_name(&self) -> String {
        if self.icon_pixmap().is_empty() {
            "audio-headset".into()
        } else {
            String::new()
        }
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.vista
            .as_ref()
            .map(|vista| icon::iconos(vista, &self.fuente))
            .unwrap_or_default()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: "G522 Control".into(),
            description: self.texto_de_bateria(),
            ..Default::default()
        }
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

    fn con_bateria(nivel: u8) -> Bandeja {
        let (tx, _rx) = async_channel::unbounded();
        let mut bandeja = Bandeja::new(tx);
        bandeja.vista = Some(TrayView {
            level: Some(nivel),
            charging: false,
        });
        bandeja
    }

    #[test]
    fn sin_lecturas_usa_el_icono_del_tema() {
        let (tx, _rx) = async_channel::unbounded();
        assert!(Bandeja::new(tx).icon_pixmap().is_empty());
    }

    #[test]
    fn con_bateria_el_icono_lleva_el_porcentaje_dibujado() {
        assert_eq!(con_bateria(64).icon_pixmap().len(), icon::LADOS.len());
    }

    /// La bandeja de Cinnamon prefiere el nombre de icono al dibujo si hay ambos (como recomienda
    /// StatusNotifierItem): con el porcentaje dibujado no se publica nombre.
    #[test]
    fn con_bateria_no_se_publica_nombre_de_icono() {
        assert_eq!(con_bateria(64).icon_name(), "");
    }

    #[test]
    fn sin_lecturas_se_publica_el_nombre_del_icono_del_tema() {
        let (tx, _rx) = async_channel::unbounded();
        assert_eq!(Bandeja::new(tx).icon_name(), "audio-headset");
    }

    #[test]
    fn el_tooltip_dice_el_porcentaje() {
        let tooltip = con_bateria(64).tool_tip();
        assert_eq!(tooltip.title, "G522 Control");
        assert_eq!(tooltip.description, "Batería: 64 %");
    }

    fn con_vista(vista: TrayView) -> Bandeja {
        let (tx, _rx) = async_channel::unbounded();
        let mut bandeja = Bandeja::new(tx);
        bandeja.vista = Some(vista);
        bandeja
    }

    #[test]
    fn cargando_el_tooltip_lo_dice() {
        let bandeja = con_vista(TrayView {
            level: Some(50),
            charging: true,
        });
        assert_eq!(bandeja.tool_tip().description, "Batería: 50 % (cargando)");
    }

    #[test]
    fn desconectados_se_dibuja_el_icono_y_el_tooltip_lo_dice() {
        let bandeja = con_vista(TrayView {
            level: None,
            charging: false,
        });
        assert_eq!(bandeja.icon_pixmap().len(), icon::LADOS.len());
        assert_eq!(bandeja.icon_name(), "");
        assert_eq!(bandeja.tool_tip().description, "Auriculares desconectados");
    }
}
