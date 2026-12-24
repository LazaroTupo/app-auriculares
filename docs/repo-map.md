# Repository map · app-auriculares

What the AI needs so it does not explore blindly. One page at most; update it when the structure changes.

Estado al 2026-12-23: FT-01 y FT-02 están construidas. Lo marcado como **previsto** sale de `docs/architecture.md` y todavía no existe; al crearlo, se quita la marca.

## Folders

| Folder | What it contains |
|---|---|
| `docs/` | Documentos del marco: `brd.md`, `processes.md`, `feasibility.md`, `architecture.md`, `test-strategy.md` y este mapa |
| `docs/requirements/features/` | FT-01 a FT-06, con sus FR, reglas e historias. Los bloques `gherkin` son la fuente de los escenarios automáticos |
| `docs/requirements/` | `non-functional.md`, con NFR-01 a NFR-21 |
| `docs/adr/` | Decisiones técnicas: `0001-stack.md`, `0002-headsetcontrol-como-motor-externo-via-json.md` y `0003-dibujar-el-porcentaje-en-el-icono-con-cairo.md` |
| `docs/requests/` | Historial de lo pedido (`0002` a `0004`). Solo para saber quién pidió algo y por qué |
| `docs/processes/` | Un `.bpmn` (fuente editable) y un `.svg` (imagen) por proceso de negocio |
| `docs/ui/` | `style-guide.md`, el aspecto de la ventana, y `mockups/`, una captura GTK por pantalla a 720 px. Los bocetos de trabajo van en `.bocetos/`, que git ignora |
| `tests/fixtures/headsetcontrol/` | Salidas JSON reales: los G522 encendidos, cargando, apagados y `partial` al arrancar; sin receptor; el simulador al aplicar; y las 7 consultas del simulador (`simulador-0.json` a `simulador-6.json`, NFR-11) |
| `tests/fixtures/headsetcontrol/medicion-2026-12-23/` | Registros TSV de la prueba: las 3 vueltas de apagado y encendido, y el estado de carga en crudo (`carga-crudo.tsv`) |
| `.githooks/`, `.github/workflows/quoralfw.yml`, `.claude/` | Hooks, CI y configuración del marco. Los regenera quoralfw: no editarlos |
| `crates/g522-core/src/` | Biblioteca sin GTK. Ya existen `engine.rs` (lanzar headsetcontrol, consultar y aplicar), `report.rs` (su JSON), `settings.rs` (los ajustes, sus opciones y los 5 presets), `textos.rs` (todos los textos de la interfaz en español e inglés, y el idioma elegido: ADR-0004), `ajustes.rs` (el valor elegido de cada ajuste y si está aplicado, pendiente o sin aplicar, y los perfiles), `ecualizador.rs` (las 10 bandas, el paso a paramétrico y vuelta, las curvas propias y las opciones del desplegable), `parametrico.rs` (los 10 filtros, sus límites y la forma de la curva), `almacen.rs` (guardar y cargar los ajustes en `perfiles.json` y `estado.json`, con escritura atómica), `compat.rs` (comprobación al arrancar), `connection.rs` (conectados, apagados o sin receptor, y el sidetone leído en cada consulta), `battery.rs` (qué muestra el icono y los avisos de batería baja) y `monitor.rs` (el coordinador: el bucle de consultas, con su reloj, que entre consulta y consulta atiende las órdenes de la ventana y manda eventos, y vuelve a aplicar el perfil activo al conectarse los auriculares) |
| `crates/g522-core/tests/escenarios/` | Arnés de cucumber: `main.rs` (lista `CONSTRUIDAS` y el `Mundo`), `extraer.rs` (de los documentos a `.feature`), `falso.rs` (headsetcontrol falso) y un archivo de pasos por funcionalidad (`conexion.rs`, `bateria.rs`, `ajustes.rs`, `parametrico.rs`, `perfiles.rs`, `reaplicacion.rs` e `idioma.rs`). Con `G522_RESULTADOS=<archivo>` escribe el resultado de cada escenario |
| `crates/g522-core/tests/integridad.rs` y `robustez.rs` | NFR-10 (matar con `SIGKILL` a mitad de un guardado) y NFR-11 (12 salidas inesperadas de headsetcontrol) |
| `crates/g522-core/tests/contrato.rs` | Contrato con el headsetcontrol instalado (`cargo test -- --ignored contrato`) |
| `crates/g522-control/src/` | Binario: `main.rs` (arranque, hilo coordinador, canales con la ventana y órdenes de la bandeja), `tray.rs` (bandeja con ksni: menú de perfiles y volver a aplicar el activo), `icon.rs` (dibujo del icono con cairo; sus medidas son constantes al principio), `avisos.rs` (notificaciones con notify-rust: batería baja y ajustes sin aplicar), `suspension.rs` (vigilante de suspensión: escucha `PrepareForSleep` de logind con zbus), `idioma.rs` (el idioma de la ventana en el hilo de GTK), `window.rs` (ventana de ajustes con todos los de FT-03 y FT-06, y el menú de perfiles) y `editor_parametrico.rs` (la gráfica del paramétrico con sus puntos y los campos del filtro) |
| `xtask/` (previsto) | `cargo xtask escenarios`: ejecuta los escenarios y escribe sus filas en `docs/test-results.md` |
| `packaging/` | Entradas `.desktop` del menú y del arranque con la sesión, que instala el `.deb` (`[package.metadata.deb]` en `crates/g522-control/Cargo.toml`) |
| `po/` (previsto) | Traducciones de gettext |
| `.github/workflows/rust.yml` | CI de Rust: fmt, clippy y tests. Se añadirán cobertura, `.deb`, lintian y audit |

## Entry points
- **Proyecto:** `project.yaml` es la ficha y `ROADMAP.md` dice en qué fase está; también lo da `quoralfw status .`.
- **Aplicación:** `crates/g522-control/src/main.rs`.
- **Lógica:** `crates/g522-core/src/lib.rs`.
- **Escenarios:** `crates/g522-core/tests/escenarios/main.rs`, que se ejecuta con `cargo test`. Las filas de resultados vendrán con `xtask/src/main.rs` (previsto).

## To change X, start with Y

| If you want to change… | Start with |
|---|---|
| Lo que tiene que hacer una funcionalidad | Su `docs/requirements/features/FT-NN-*.md`. Si está aprobada, cambiarla exige volver a aprobarla, y si cambia lo acordado, una request |
| Un tiempo, consumo o umbral medible | `docs/requirements/non-functional.md` |
| Cómo se llama a headsetcontrol (`-d`, `--timeout`, `actions`) | ADR-0002, los datos del dispositivo en `AGENTS.md`, y `crates/g522-core/src/engine.rs` |
| Un ajuste o su opción de headsetcontrol | `crates/g522-core/src/settings.rs` |
| Un escenario automático | Su texto, en el documento de funcionalidad; sus pasos, en `crates/g522-core/tests/escenarios/` |
| Cada cuánto se consulta | "Monitor de conexión" en `docs/architecture.md`, y `crates/g522-core/src/monitor.rs` |
| Cuándo se reaplica | "Aplicador" en `docs/architecture.md` (previsto, FT-05) |
| Los avisos y el estado de carga de la batería | RULE-04 y RULE-18 en FT-02, y `crates/g522-core/src/battery.rs` |
| El formato de los perfiles | "Data" en `docs/architecture.md`, y `crates/g522-core/src/profiles.rs` (previsto) |
| El aspecto del icono (tamaños, colores, separación) | Las constantes al principio de `crates/g522-control/src/icon.rs`, y ADR-0003 |
| La bandeja o su menú | `crates/g522-control/src/tray.rs` |
| El texto de los avisos | Batería: `crates/g522-control/src/avisos.rs`. Ajustes sin aplicar: `aviso_de_no_aplicados` en `crates/g522-core/src/monitor.rs` |
| Una muestra de headsetcontrol para las pruebas | `tests/fixtures/headsetcontrol/` |
| Un proceso de negocio | `docs/processes.md`, y su `.bpmn` en `docs/processes/` |
| Una tecnología del stack | `docs/adr/0001-stack.md`. El nombre canónico va antes en el `stack.yaml` de `ops-marco-lab` |

## Do not read
- **`target/`:** la salida de cargo, ignorada por git. Incluye `target/tmp/features/`, los `.feature` que genera el arnés; la fuente está en los documentos de funcionalidad.
- **`Cargo.lock`:** salvo que el problema sea de versiones de dependencias.
- **`tests/fixtures/headsetcontrol/medicion-2026-12-23/*.tsv`:** registros largos. El resumen está en la request 0002 y en el BRD.
- **`.framework/` y `../panel.html`:** archivos locales que genera el marco.
