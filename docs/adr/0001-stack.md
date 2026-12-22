<!-- status: approved 2026-12-22 · seal c0cfcdf69b7c -->
# ADR-0001 · Project stack

- Date: 2026-12-22

## Context
Del BRD: una aplicación de escritorio para Linux Mint 22.3 con Cinnamon 6.6 sobre X11, con icono en la bandeja, arranque al iniciar sesión y un proceso residente que vuelve a aplicar los ajustes al reconectar. Habla con los auriculares a través de headsetcontrol (ver `docs/adr/0002-headsetcontrol-como-motor-externo-via-json.md`), se instala como `.deb` y se desarrolla con unas 5 horas a la semana. Claude Code escribe el código y yo lo reviso.

El 2026-12-22 decidí que todo sea Rust, que es el lenguaje que conozco. Comprobado en este equipo ese día:
- GTK 4.14 sin libadwaita coge el tema de Mint (Mint-Y-Dark-Aqua), porque los temas Mint-Y traen `gtk-4.0`.
- Cinnamon muestra iconos StatusNotifierItem gracias a `xapp-sn-watcher`, que está en marcha.
- XApp no tiene bindings para Rust.
- Rust todavía no está instalado.

## Options considered

| Layer | Options | Chosen |
|---|---|---|
| Lenguaje | **Rust:** lo conozco, tipado fuerte y un binario único; a cambio, hay que compilar en cada cambio. **Python 3.12 con PyGObject y XApp:** todo instalado en Mint y sin compilar, pero no es mi lenguaje. | Rust estable, instalado con rustup |
| Interfaz (desktop) | **gtk4-rs sobre el GTK 4.14 de Mint, sin libadwaita:** es el binding activo y sigue el tema Mint-Y. **gtk3-rs:** Cinnamon es GTK3, pero el ecosistema de gtk-rs se mueve a GTK4. **iced o slint:** Rust de punta a punta, pero no siguen el tema de Mint y se ven ajenos al escritorio. **Tauri:** interfaz web en un webview, más pesado y fuera del tema. | gtk4-rs, sin libadwaita |
| Bandeja | **ksni (StatusNotifierItem por D-Bus, en Rust):** Cinnamon lo muestra a través de `xapp-sn-watcher`, pero no admite texto junto al icono. **XApp StatusIcon:** muestra texto, pero no tiene bindings para Rust. **libappindicator:** binding a C y peor integrado en Cinnamon. | ksni, con el porcentaje dibujado dentro del icono |
| Avisos | **notify-rust (D-Bus, en Rust).** **Avisos de GTK (`GNotification`):** necesitan una aplicación con identificador y archivo `.desktop`. | notify-rust |
| Proceso residente (worker) | **El mismo proceso de la aplicación**, residente en la bandeja y lanzado al iniciar sesión (autostart XDG): una sola pieza. **Servicio de usuario de systemd aparte, con IPC:** más robusto si la interfaz falla, pero son dos piezas que mantener. | Mismo proceso, con autostart XDG |
| Datos | **Archivos JSON en `~/.config/` (XDG) con serde:** legibles y fáciles de exportar e importar. **SQLite:** sobra para unos pocos perfiles. | JSON con serde en `~/.config/` |
| Distribución | **`.deb` con cargo-deb:** se instala con apt y declara la dependencia de headsetcontrol y de GTK 4. **Flatpak:** su sandbox complica llamar al headsetcontrol del sistema. **`cargo install`:** no instala ni la entrada de menú ni el autostart. | `.deb` con cargo-deb |

## Decision
- **Lenguaje:** Rust estable, instalado con rustup.
- **Interfaz:** gtk4-rs sobre el GTK 4.14 de Mint, sin libadwaita.
- **Bandeja y avisos:** ksni para la bandeja StatusNotifierItem, y notify-rust para los avisos.
- **Proceso:** uno solo, residente, con autostart XDG.
- **Datos:** perfiles en JSON con serde en `~/.config/`.
- **Paquete:** `.deb` hecho con cargo-deb.

En `project.yaml`: `stack: [rust, gtk]`, los dos con su nombre canónico en el `stack.yaml` de quoralfw.

## Consequences
- **A favor:** todo el código está en el lenguaje que conozco, así que lo reviso con soltura. Un binario único, tipado fuerte, y cargo-deb para el paquete.
- **A favor:** gtk4-rs es el binding mantenido, y sin libadwaita la ventana sigue el tema de Mint.
- **En contra:** para compilar hacen falta rustup y `libgtk-4-dev`. Para usarlo no: el `.deb` solo depende de GTK 4 y headsetcontrol.
- **En contra:** la bandeja no muestra texto, así que el porcentaje se dibuja dentro del icono. Si a tamaño de panel no se lee bien, se usa un icono por tramos con el porcentaje en el tooltip.
- **En contra:** no se puede usar libadwaita, porque con ella la ventana deja de seguir el tema de Mint.
- **En contra:** compilar en cada cambio hace el ciclo más lento que con Python, y gtk-rs es verboso con los callbacks.
- **En contra:** la ventana de GTK, la bandeja (D-Bus) y las llamadas a headsetcontrol van en hilos distintos y se comunican por canales con el bucle de GTK.
- **En contra:** más horas que la alternativa en Python, unas 8 más según `docs/feasibility.md`.
- **En contra:** con un solo proceso, si la interfaz se cuelga también se para la reaplicación. Si en la práctica pasa, se separa en un servicio de usuario de systemd.
