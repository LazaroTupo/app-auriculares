//! Vigilante de suspensión (FR-40, `docs/architecture.md`): escucha la señal `PrepareForSleep` de
//! logind en el bus del sistema y, al reanudar, pide al coordinador que vuelva a aplicar el perfil
//! activo. Corre en su propio hilo.

use std::sync::mpsc::Sender;

use g522_core::monitor::Orden;

/// Qué pedir al coordinador ante `PrepareForSleep`, que llega con `true` al suspender y con
/// `false` al reanudar.
pub fn orden_de(suspendiendo: bool) -> Option<Orden> {
    (!suspendiendo).then_some(Orden::Reaplicar)
}

/// Arranca el vigilante. Sin logind la aplicación sigue igual: solo falta la reaplicación al
/// reanudar, que se puede hacer a mano desde la bandeja (FR-41).
pub fn vigilar(ordenes: Sender<Orden>) {
    let lanzado = std::thread::Builder::new()
        .name("suspension".into())
        .spawn(move || {
            if let Err(e) = escuchar(&ordenes) {
                eprintln!("No se puede escuchar la suspensión en logind: {e}");
            }
        });
    if let Err(e) = lanzado {
        eprintln!("No se pudo arrancar el vigilante de suspensión: {e}");
    }
}

fn escuchar(ordenes: &Sender<Orden>) -> zbus::Result<()> {
    let conexion = zbus::blocking::Connection::system()?;
    let logind = zbus::blocking::Proxy::new(
        &conexion,
        "org.freedesktop.login1",
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
    )?;
    for mensaje in logind.receive_signal("PrepareForSleep")? {
        let suspendiendo: bool = mensaje.body().deserialize()?;
        if let Some(orden) = orden_de(suspendiendo)
            && ordenes.send(orden).is_err()
        {
            // El coordinador ya no está: la aplicación se está cerrando.
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn al_reanudar_se_pide_volver_a_aplicar_el_perfil() {
        assert_eq!(orden_de(false), Some(Orden::Reaplicar));
    }

    #[test]
    fn al_suspender_no_se_pide_nada() {
        assert_eq!(orden_de(true), None);
    }
}
