# Repository map · app-auriculares

What the AI needs so it does not explore blindly. One page at most; update it when the structure changes.

Estado al 2026-12-23: solo hay documentos, la configuración del marco y las muestras de headsetcontrol. Lo marcado como **previsto** sale de `docs/architecture.md` y todavía no existe; al crearlo, se quita la marca.

## Folders

| Folder | What it contains |
|---|---|
| `docs/` | Documentos del marco: `brd.md`, `processes.md`, `feasibility.md`, `architecture.md`, `test-strategy.md` y este mapa |
| `docs/requirements/features/` | FT-01 a FT-05, con sus FR, reglas e historias. Los bloques `gherkin` son la fuente de los escenarios automáticos |
| `docs/requirements/` | `non-functional.md`, con NFR-01 a NFR-21 |
| `docs/adr/` | Decisiones técnicas: `0001-stack.md` y `0002-headsetcontrol-como-motor-externo-via-json.md` |
| `docs/requests/` | Historial de lo pedido (`0002`). Solo para saber quién pidió algo y por qué |
| `docs/processes/` | Un `.bpmn` (fuente editable) y un `.svg` (imagen) por proceso de negocio |
| `tests/fixtures/headsetcontrol/` | Salidas JSON reales de los G522: encendidos, cargando, apagados y `partial` al arrancar |
| `tests/fixtures/headsetcontrol/medicion-2026-12-23/` | Registros TSV de las 3 vueltas de apagado y encendido de la prueba |
| `.githooks/`, `.github/workflows/quoralfw.yml`, `.claude/` | Hooks, CI y configuración del marco. Los regenera quoralfw: no editarlos |
| `crates/g522-core/` (previsto) | Biblioteca sin GTK: motor de headsetcontrol, coordinador, batería, perfiles y estado, y reloj |
| `crates/g522-control/` (previsto) | Binario: ventana (gtk4-rs), bandeja (ksni), avisos (notify-rust) y vigilante de suspensión (zbus) |
| `xtask/` (previsto) | `cargo xtask escenarios`: extrae los escenarios, los ejecuta y escribe `docs/test-results.md` |
| `packaging/` (previsto) | Entradas `.desktop` (menú y autostart) e iconos para cargo-deb |
| `po/` (previsto) | Traducciones de gettext |
| `.github/workflows/rust.yml` (previsto) | CI de Rust: fmt, clippy, tests, cobertura, `.deb`, lintian y audit |

## Entry points
- **Proyecto:** `project.yaml` es la ficha y `ROADMAP.md` dice en qué fase está; también lo da `quoralfw status .`.
- **Aplicación (prevista):** `crates/g522-control/src/main.rs`.
- **Lógica (prevista):** `crates/g522-core/src/lib.rs`.
- **Escenarios (previstos):** `xtask/src/main.rs`, y el arnés de cucumber en `crates/g522-core/tests/`.

## To change X, start with Y

| If you want to change… | Start with |
|---|---|
| Lo que tiene que hacer una funcionalidad | Su `docs/requirements/features/FT-NN-*.md`. Si está aprobada, cambiarla exige volver a aprobarla, y si cambia lo acordado, una request |
| Un tiempo, consumo o umbral medible | `docs/requirements/non-functional.md` |
| Cómo se llama a headsetcontrol (`-d`, `--timeout`, `actions`) | ADR-0002, los datos del dispositivo en `AGENTS.md`, y `crates/g522-core/src/engine.rs` (previsto) |
| Cuándo se consulta y cuándo se reaplica | "Monitor de conexión" y "Aplicador" en `docs/architecture.md`, y `crates/g522-core/src/coordinator.rs` (previsto) |
| Los avisos y el estado de carga de la batería | RULE-04 y RULE-18 en FT-02, y `crates/g522-core/src/battery.rs` (previsto) |
| El formato de los perfiles | "Data" en `docs/architecture.md`, y `crates/g522-core/src/profiles.rs` (previsto) |
| La bandeja o la ventana | `crates/g522-control/src/tray.rs` y `window.rs` (previstos) |
| Una muestra de headsetcontrol para las pruebas | `tests/fixtures/headsetcontrol/` |
| Un proceso de negocio | `docs/processes.md`, y su `.bpmn` en `docs/processes/` |
| Una tecnología del stack | `docs/adr/0001-stack.md`. El nombre canónico va antes en el `stack.yaml` de `ops-marco-lab` |

## Do not read
- **`target/`:** la salida de cargo, ignorada por git.
- **`tests/features/` (previsto):** los `.feature` que genera el xtask. La fuente está en los documentos de funcionalidad.
- **`Cargo.lock`:** salvo que el problema sea de versiones de dependencias.
- **`tests/fixtures/headsetcontrol/medicion-2026-12-23/*.tsv`:** registros largos. El resumen está en la request 0002 y en el BRD.
- **`.framework/` y `../panel.html`:** archivos locales que genera el marco.
