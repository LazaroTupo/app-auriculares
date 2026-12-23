# Repository map · app-auriculares

What the AI needs so it does not explore blindly. One page at most; update it when the structure changes.

Estado al 2026-12-23: FT-01 está construida en `crates/g522-core`. Lo marcado como **previsto** sale de `docs/architecture.md` y todavía no existe; al crearlo, se quita la marca.

## Folders

| Folder | What it contains |
|---|---|
| `docs/` | Documentos del marco: `brd.md`, `processes.md`, `feasibility.md`, `architecture.md`, `test-strategy.md` y este mapa |
| `docs/requirements/features/` | FT-01 a FT-05, con sus FR, reglas e historias. Los bloques `gherkin` son la fuente de los escenarios automáticos |
| `docs/requirements/` | `non-functional.md`, con NFR-01 a NFR-21 |
| `docs/adr/` | Decisiones técnicas: `0001-stack.md` y `0002-headsetcontrol-como-motor-externo-via-json.md` |
| `docs/requests/` | Historial de lo pedido (`0002`). Solo para saber quién pidió algo y por qué |
| `docs/processes/` | Un `.bpmn` (fuente editable) y un `.svg` (imagen) por proceso de negocio |
| `tests/fixtures/headsetcontrol/` | Salidas JSON reales: los G522 encendidos, cargando, apagados y `partial` al arrancar; sin receptor; y el simulador al aplicar |
| `tests/fixtures/headsetcontrol/medicion-2026-12-23/` | Registros TSV de las 3 vueltas de apagado y encendido de la prueba |
| `.githooks/`, `.github/workflows/quoralfw.yml`, `.claude/` | Hooks, CI y configuración del marco. Los regenera quoralfw: no editarlos |
| `crates/g522-core/src/` | Biblioteca sin GTK. Ya existen `engine.rs` (lanzar headsetcontrol, consultar y aplicar), `report.rs` (su JSON), `settings.rs` (los ajustes y sus opciones), `compat.rs` (comprobación al arrancar) y `connection.rs` (conectados, apagados o sin receptor). Previstos: coordinador, batería, perfiles y estado, y reloj |
| `crates/g522-core/tests/escenarios/` | Arnés de cucumber: `main.rs` (lista `CONSTRUIDAS` y el `Mundo`), `extraer.rs` (de los documentos a `.feature`), `falso.rs` (headsetcontrol falso) y un archivo de pasos por funcionalidad (`conexion.rs`) |
| `crates/g522-core/tests/contrato.rs` | Contrato con el headsetcontrol instalado (`cargo test -- --ignored contrato`) |
| `crates/g522-control/` (previsto) | Binario: ventana (gtk4-rs), bandeja (ksni), avisos (notify-rust) y vigilante de suspensión (zbus) |
| `xtask/` (previsto) | `cargo xtask escenarios`: ejecuta los escenarios y escribe sus filas en `docs/test-results.md` |
| `packaging/` (previsto) | Entradas `.desktop` (menú y autostart) e iconos para cargo-deb |
| `po/` (previsto) | Traducciones de gettext |
| `.github/workflows/rust.yml` | CI de Rust: fmt, clippy y tests. Se añadirán cobertura, `.deb`, lintian y audit |

## Entry points
- **Proyecto:** `project.yaml` es la ficha y `ROADMAP.md` dice en qué fase está; también lo da `quoralfw status .`.
- **Aplicación (prevista):** `crates/g522-control/src/main.rs`.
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
| Cuándo se consulta y cuándo se reaplica | "Monitor de conexión" y "Aplicador" en `docs/architecture.md`, y `crates/g522-core/src/coordinator.rs` (previsto) |
| Los avisos y el estado de carga de la batería | RULE-04 y RULE-18 en FT-02, y `crates/g522-core/src/battery.rs` (previsto) |
| El formato de los perfiles | "Data" en `docs/architecture.md`, y `crates/g522-core/src/profiles.rs` (previsto) |
| La bandeja o la ventana | `crates/g522-control/src/tray.rs` y `window.rs` (previstos) |
| Una muestra de headsetcontrol para las pruebas | `tests/fixtures/headsetcontrol/` |
| Un proceso de negocio | `docs/processes.md`, y su `.bpmn` en `docs/processes/` |
| Una tecnología del stack | `docs/adr/0001-stack.md`. El nombre canónico va antes en el `stack.yaml` de `ops-marco-lab` |

## Do not read
- **`target/`:** la salida de cargo, ignorada por git. Incluye `target/tmp/features/`, los `.feature` que genera el arnés; la fuente está en los documentos de funcionalidad.
- **`Cargo.lock`:** salvo que el problema sea de versiones de dependencias.
- **`tests/fixtures/headsetcontrol/medicion-2026-12-23/*.tsv`:** registros largos. El resumen está en la request 0002 y en el BRD.
- **`.framework/` y `../panel.html`:** archivos locales que genera el marco.
