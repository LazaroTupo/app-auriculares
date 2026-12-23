# G522 Control (app-auriculares)

Interfaz gráfica para controlar los auriculares **Logitech G522 LIGHTSPEED** en Linux Mint (Cinnamon), donde no existe G HUB. Muestra la batería en la bandeja, ajusta el ecualizador, el sidetone, las luces y lo demás que los auriculares permiten, y guarda perfiles que se vuelven a aplicar al reconectar. Por debajo usa [headsetcontrol](https://github.com/Sapd/HeadsetControl) como programa aparte.

> **En construcción.** Ya funcionan la conexión con headsetcontrol (FT-01) y la batería en la bandeja (FT-02): un icono con unos auriculares y el porcentaje, que pasa a verde al cargar, se pone en gris al desconectarse, y avisa al bajar del 20 % y del 10 %. Los ajustes, los perfiles y la reaplicación llegan con FT-03, FT-04 y FT-05. El estado al día está en [ROADMAP.md](ROADMAP.md).

## How to run it

### Requisitos
- **Plataforma:** Linux Mint 22.3 con Cinnamon sobre X11, que es la plataforma soportada.
- **Auriculares:** unos Logitech G522 LIGHTSPEED con su receptor USB (modo inalámbrico).
- **headsetcontrol ≥ 4.4,** instalado desde su PPA. El PPA también instala las reglas udev, así que funciona sin sudo:

  ```bash
  sudo add-apt-repository ppa:sapd/headsetcontrol
  sudo apt update
  sudo apt install headsetcontrol
  headsetcontrol -o json   # debe listar "Logitech G522 LIGHTSPEED"
  ```

### Instalar el paquete (cuando haya una versión publicada)

```bash
sudo apt install ./g522-control_<versión>_amd64.deb
```

Al instalarlo, arranca solo con la sesión. Se puede desactivar en *Preferencias del sistema → Aplicaciones al inicio*.

### Ejecutar desde el código

```bash
# 1. Herramientas para compilar (una sola vez)
sudo apt install build-essential pkg-config libgtk-4-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # Rust estable con rustup

# 2. Clonar y ejecutar
git clone https://github.com/LazaroTupo/app-auriculares.git
cd app-auriculares
cargo run -p g522-control              # abre la ventana y deja el icono en la bandeja
cargo run -p g522-control -- --bandeja # solo el icono, como al iniciar sesión
```

**Sin auriculares,** la variable `G522_TEST_DEVICE` hace que la aplicación use el dispositivo simulado de headsetcontrol: `0` normal, `1` sin batería, `2` cargando, `6` batería llena.

```bash
G522_TEST_DEVICE=2 cargo run -p g522-control
```

**Para construir el paquete `.deb`:**

```bash
cargo install cargo-deb
cargo deb -p g522-control        # deja el paquete en target/debian/
```

### Probarlo

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test                         # unitarias y escenarios de las historias ya construidas
cargo test -- --ignored contrato   # contrato con el headsetcontrol instalado (usa su simulador)
```

Los escenarios se leen directamente de `docs/requirements/features/`: lo que se ejecuta es exactamente lo que está escrito en las historias.

**Previstos más adelante:** `cargo xtask escenarios`, que anotará los resultados en `docs/test-results.md`, y `cargo llvm-cov` para la cobertura.

Las pruebas a mano (la bandeja, la interfaz, los tiempos con los auriculares reales y la instalación en una máquina virtual limpia) están en [docs/test-strategy.md](docs/test-strategy.md).

### Dónde guarda las cosas
- **Perfiles y curvas propias:** `~/.config/g522-control/perfiles.json`.
- **Estado de cada ajuste** (aplicado, pendiente o sin aplicar): `~/.local/state/g522-control/estado.json`.
- **Log de diagnóstico:** `~/.local/state/g522-control/g522-control.log`.

No usa la red ni maneja datos personales.

## Qué hace y qué no
- **Hace:**
  - batería y estado de carga en la bandeja, con avisos al 20 % y al 10 %;
  - los 5 presets del ecualizador y la curva de 10 bandas (−6 a +6 dB), con curvas propias;
  - sidetone, apagado automático, luces, avisos de voz y brillo del LED del micrófono;
  - perfiles con nombre, que se exportan e importan;
  - volver a aplicar el perfil activo al reconectar, al reanudar y a mano.
- **No hace:**
  - color RGB, Blue VO!CE ni volumen (los G522 no los exponen en headsetcontrol);
  - ecualizador paramétrico, previsto para la 1.1;
  - otros modelos de auriculares;
  - Wayland, ni otros escritorios.

El detalle está en [docs/brd.md](docs/brd.md).

## Stack
- **rust:** el lenguaje de toda la aplicación (Rust estable, con rustup).
- **gtk:** la ventana, con gtk4-rs sobre el GTK 4.14 de Mint y sin libadwaita, para seguir el tema del escritorio.

**Otras piezas:**
- `ksni` para la bandeja (StatusNotifierItem, que Cinnamon muestra con `xapp-sn-watcher`);
- `notify-rust` para los avisos;
- `zbus` para enterarse de que el PC sale de suspensión;
- `serde` para los perfiles en JSON;
- `cucumber` para los escenarios;
- `cargo-deb` para el paquete;
- **headsetcontrol** como motor externo, siempre como proceso aparte.

Por qué cada una: [docs/adr/0001-stack.md](docs/adr/0001-stack.md) y [docs/adr/0002-headsetcontrol-como-motor-externo-via-json.md](docs/adr/0002-headsetcontrol-como-motor-externo-via-json.md).

## License
MIT. Ver [LICENSE](LICENSE). headsetcontrol (GPL-3.0) no se incluye ni se modifica: se instala desde su PPA y se llama como programa aparte.

## Status
See [ROADMAP.md](ROADMAP.md).
