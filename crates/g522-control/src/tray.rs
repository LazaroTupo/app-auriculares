//! El icono de G522 Control en la bandeja de Cinnamon (StatusNotifierItem, con ksni). Cinnamon
//! lo muestra a través de `xapp-sn-watcher`. US-04: el icono y su menú; US-05: la batería.

use g522_core::battery::TrayView;
use g522_core::textos::{Idioma, Texto};

use crate::icon;

/// Lo que la bandeja pide al resto de la aplicación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Orden {
    AbrirVentana,
    /// Activar un perfil desde el menú (FR-29).
    ActivarPerfil(String),
    /// Volver a aplicar el perfil activo (FR-41).
    Reaplicar,
    Salir,
}

pub struct Bandeja {
    ordenes: async_channel::Sender<Orden>,
    /// Lo que muestra el icono; `None` hasta la primera lectura.
    pub vista: Option<TrayView>,
    /// Familia de la fuente del número: la del escritorio, como en el panel.
    pub fuente: String,
    /// Los perfiles, en el orden en que se muestran, y el activo (FR-31).
    pub perfiles: Vec<String>,
    pub activo: Option<String>,
    /// El idioma del menú y del texto de ayuda (FT-07).
    pub idioma: Idioma,
}

impl Bandeja {
    pub fn new(ordenes: async_channel::Sender<Orden>) -> Self {
        Self {
            ordenes,
            vista: None,
            fuente: "Sans".into(),
            perfiles: Vec::new(),
            activo: None,
            idioma: Idioma::default(),
        }
    }

    fn texto_de_bateria(&self) -> String {
        let idioma = self.idioma;
        match self.vista {
            None => Texto::SinLectura.en(idioma).into(),
            Some(TrayView { level: None, .. }) => Texto::AuricularesDesconectados.en(idioma).into(),
            Some(TrayView {
                level: Some(nivel),
                charging: true,
            }) => Texto::BateriaCargando.con(idioma, &[&nivel.to_string()]),
            Some(TrayView {
                level: Some(nivel),
                charging: false,
            }) => Texto::Bateria.con(idioma, &[&nivel.to_string()]),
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

    /// Arriba, los perfiles con el activo marcado: un clic en el icono y otro en el perfil
    /// (NFR-13), y volver a aplicar el activo (FR-41). Después, abrir la ventana y salir.
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        let mut menu = Vec::new();
        if !self.perfiles.is_empty() {
            let seleccionado = self
                .activo
                .as_ref()
                .and_then(|activo| self.perfiles.iter().position(|p| p == activo))
                .unwrap_or(0);
            menu.push(
                ksni::menu::RadioGroup {
                    selected: seleccionado,
                    select: Box::new(|bandeja: &mut Bandeja, indice| {
                        if let Some(nombre) = bandeja.perfiles.get(indice).cloned() {
                            let _ = bandeja.ordenes.try_send(Orden::ActivarPerfil(nombre));
                        }
                    }),
                    options: self
                        .perfiles
                        .iter()
                        .map(|nombre| ksni::menu::RadioItem {
                            // En las etiquetas de ksni, "_" marca un atajo; "__" se ve como "_".
                            label: nombre.replace('_', "__"),
                            ..Default::default()
                        })
                        .collect(),
                }
                .into(),
            );
            // Sin perfiles no hay nada que volver a aplicar (RULE-16).
            menu.push(opcion(
                Texto::VolverAAplicar.en(self.idioma),
                "view-refresh",
                Orden::Reaplicar,
            ));
            menu.push(ksni::MenuItem::Separator);
        }
        menu.push(opcion(
            Texto::AbrirVentana.en(self.idioma),
            "preferences-system",
            Orden::AbrirVentana,
        ));
        menu.push(ksni::MenuItem::Separator);
        menu.push(opcion(
            Texto::Salir.en(self.idioma),
            "application-exit",
            Orden::Salir,
        ));
        menu
    }
}

fn opcion(etiqueta: &str, icono: &str, orden: Orden) -> ksni::MenuItem<Bandeja> {
    ksni::menu::StandardItem {
        label: etiqueta.into(),
        icon_name: icono.into(),
        activate: Box::new(move |bandeja: &mut Bandeja| {
            // El canal no tiene límite: enviar nunca bloquea el hilo de la bandeja.
            let _ = bandeja.ordenes.try_send(orden.clone());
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

    fn con_perfiles() -> (Bandeja, async_channel::Receiver<Orden>) {
        let (tx, rx) = async_channel::unbounded();
        let mut bandeja = Bandeja::new(tx);
        bandeja.perfiles = vec!["Juegos".into(), "Mi_perfil".into(), "Películas".into()];
        bandeja.activo = Some("Películas".into());
        (bandeja, rx)
    }

    fn grupo_de_perfiles(bandeja: &Bandeja) -> Option<ksni::menu::RadioGroup<Bandeja>> {
        bandeja.menu().into_iter().find_map(|item| match item {
            MenuItem::RadioGroup(grupo) => Some(grupo),
            _ => None,
        })
    }

    #[test]
    fn el_menu_muestra_los_perfiles_con_el_activo_marcado() {
        let (bandeja, _rx) = con_perfiles();
        let grupo = grupo_de_perfiles(&bandeja).expect("el menú tiene los perfiles");
        let etiquetas: Vec<String> = grupo.options.iter().map(|o| o.label.clone()).collect();
        // Un guion bajo se escribe doble para que se vea tal cual.
        assert_eq!(etiquetas, ["Juegos", "Mi__perfil", "Películas"]);
        assert_eq!(grupo.selected, 2);
    }

    #[test]
    fn elegir_un_perfil_en_el_menu_pide_activarlo() {
        let (mut bandeja, rx) = con_perfiles();
        let grupo = grupo_de_perfiles(&bandeja).expect("el menú tiene los perfiles");
        (grupo.select)(&mut bandeja, 0);
        assert_eq!(rx.try_recv(), Ok(Orden::ActivarPerfil("Juegos".into())));
    }

    #[test]
    fn con_perfiles_el_menu_ofrece_volver_a_aplicar_el_perfil() {
        let (mut bandeja, rx) = con_perfiles();
        assert_eq!(
            etiquetas(&bandeja),
            ["Volver a aplicar el perfil", "Abrir G522 Control", "Salir"]
        );
        activar(&mut bandeja, "Volver a aplicar el perfil");
        assert_eq!(rx.try_recv(), Ok(Orden::Reaplicar));
    }

    #[test]
    fn en_ingles_el_menu_y_el_texto_de_ayuda_estan_en_ingles() {
        let (mut bandeja, _rx) = con_perfiles();
        bandeja.idioma = Idioma::Ingles;
        bandeja.vista = Some(TrayView {
            level: Some(47),
            charging: true,
        });
        assert_eq!(
            etiquetas(&bandeja),
            ["Reapply the profile", "Open G522 Control", "Quit"]
        );
        assert_eq!(bandeja.texto_de_bateria(), "Battery: 47 % (charging)");
    }

    #[test]
    fn sin_perfiles_el_menu_no_los_muestra() {
        let (tx, _rx) = async_channel::unbounded();
        assert!(grupo_de_perfiles(&Bandeja::new(tx)).is_none());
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
        assert_eq!(con_bateria(64).icon_pixmap().len(), icon::ALTOS.len());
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
        assert_eq!(bandeja.icon_pixmap().len(), icon::ALTOS.len());
        assert_eq!(bandeja.icon_name(), "");
        assert_eq!(bandeja.tool_tip().description, "Auriculares desconectados");
    }
}
