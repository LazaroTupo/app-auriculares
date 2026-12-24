# app-auriculares · context for the AI

## What it is
G522 Control: interfaz gráfica para Linux Mint 22.3 (Cinnamon, X11) que controla los auriculares Logitech G522 LIGHTSPEED usando headsetcontrol como motor externo. Guarda los ajustes en perfiles y los vuelve a aplicar al reconectar, porque el dispositivo no permite leerlos. Detalle en `docs/brd.md`.

Hechos del dispositivo que lo condicionan todo (headsetcontrol 4.4.0, `-o json`, api_version 1.10):
- Solo se leen la batería (con su estado de carga) y el sidetone (`-s` sin valor; 10 pasos, 0–9). El resto no, así que la aplicación es la fuente de la verdad de lo aplicado.
- Se controla: sidetone 0–128 (el auricular guarda solo 10 pasos), presets del ecualizador 0–4, ecualizador de 10 bandas de −6 a +6 dB (el dispositivo admite pasos de 0,05; la interfaz usa 0,5), ecualizador paramétrico (10 filtros peaking: 20–20 000 Hz, −6 a +6 dB y Q 0,031–7,969 en pasos de 1/32; es el mismo ecualizador que el de 10 bandas, que usa Q 22/32, así que aplicar uno sustituye al otro; headsetcontrol no informa sus límites en el JSON), luces on/off, apagado automático 0–90 min, avisos de voz on/off y LED de silencio del micrófono encendido o apagado (headsetcontrol acepta 0–3, pero los G522 tratan 1–3 como encendido).
- No se controla: color RGB, Blue VO!CE ni volumen. No construir nada para ellos.
- Medido el 2026-12-23:
  - los ajustes se conservan al apagar;
  - llamar siempre con `-d 046d:0b18`, y con `--timeout 500` para detectar el apagado (0,5–1,0 s por consulta, frente a 5–10 s sin él);
  - "conectado" = la batería responde, aunque el estado sea `partial`;
  - el estado de carga alterna entre `BATTERY_CHARGING` y `BATTERY_AVAILABLE`.
  - Hay muestras reales en `tests/fixtures/headsetcontrol/`.

## Stack
Propuesto, pendiente de aprobar en `docs/adr/0001-stack.md` y `docs/adr/0002-headsetcontrol-como-motor-externo-via-json.md`:
- Rust estable (rustup) con gtk4-rs sobre el GTK 4.14 de Mint, sin libadwaita (con ella se pierde el tema de Mint).
- Bandeja con ksni (StatusNotifierItem; Cinnamon la muestra con `xapp-sn-watcher`; el porcentaje se dibuja dentro del icono) y avisos con notify-rust.
- Perfiles en JSON con serde en `~/.config/`. Un solo proceso residente con autostart XDG.
- Motor: headsetcontrol del PPA, llamado como proceso aparte y leyendo `-o json`. Nunca copiar ni incorporar su código (es GPL-3.0); este proyecto es MIT.
- Distribución: paquete `.deb` hecho con cargo-deb.

## Commands
Rust está en `~/.cargo/bin`, que no está en el PATH de los shells no interactivos: usar `PATH="$HOME/.cargo/bin:$PATH" cargo …`. Detalle en `README.md`.

| To | Command |
|---|---|
| Install | `sudo apt install build-essential pkg-config libgtk-4-dev`, rustup, y headsetcontrol del `ppa:sapd/headsetcontrol` |
| Run locally | `cargo run -p g522-control -- --bandeja` (solo el icono; sin `--bandeja` abre la ventana; sin auriculares: `G522_TEST_DEVICE=0`). Comprobar la bandeja por D-Bus: el `ToolTip` y el `IconName` del item `org.kde.StatusNotifierItem-<PID>-1` |
| Test | `cargo test` (unitarias y escenarios), `cargo test -- --ignored contrato` (con headsetcontrol instalado), `cargo fmt --all --check` y `cargo clippy --all-targets -- -D warnings` |

- **Escenarios:** se ejecutan tal como están escritos en `docs/requirements/features/`. Al construir una historia, se añade su `US-NN` a `CONSTRUIDAS` en `crates/g522-core/tests/escenarios/main.rs`, y sus pasos tienen que existir.
- **Worktrees:** van en `.claude/worktrees/app-auriculares`. El hook de quoralfw exige que la carpeta se llame como el proyecto.

## Where things are

| You need to know | Read |
|---|---|
| What the business needs and what will not be done | `docs/brd.md` |
| What the software must do | `docs/requirements/` (features with their FRs and user stories, and the NFRs) |
| How the pieces fit together | `docs/architecture.md` |
| Why something was chosen | `docs/adr/` |
| What was asked and when | `docs/requests/` |
| Which folder does what | `docs/repo-map.md` |
| Phase, version plan, backlog and validation | `ROADMAP.md` |
| What a term, acronym or ID means | `quoralfw glossary <term>` |

## Rules
1. The AI proposes and the user decides. Never approve on your own: approve only when the user tells you to, and only with `quoralfw approve` (Claude Code asks the user to confirm). Never write `status: approved` by hand.
2. Do not write the code of a feature until it meets the DoR (the ROADMAP says "Ready").
3. When a technical decision is made in the chat, create its ADR with `quoralfw add . adr "<title>"` and fill it in. When someone else asks for something or what was agreed changes, create its request with `add . request "<title>"`. A fix released as a version of its own carries a request that the user approves first (a maintenance version: propose it when the status reports libraries with known vulnerabilities). A small fix that rides along with another version, or an internal improvement that changes nothing agreed, needs no request: write it in the CHANGELOG.
4. To know what has to be built, read the BRD and the features: they describe how things are now. Requests are history: open them only to find out who asked for something and why.
5. When a commit finishes a user story, end its message with `Closes: US-NN`. That is how the framework knows a feature is built. Commits never credit the AI: no `Co-Authored-By` line for it.
6. Read `docs/repo-map.md` before opening folders; if you have to explore, use a subagent.
7. Do not read `node_modules/`, `dist/`, `build/` or `*.sql` dumps.
8. Hooks run the framework for you: the session starts with the project status; approving a document asks the user first, writing an approval by hand or a secret into a file is refused; editing a document shows you its validation errors; every commit is checked for secrets and errors, and `Closes: US-NN` is only accepted when its feature is Ready. Fix what they report. If the hooks are not installed, run `quoralfw check .` yourself.
   If you edit an approved document, its approval stops counting: tell the user it needs approving again.
9. Before closing a session, update "What works and what is next" in `ROADMAP.md`.
10. Design skills (Hallmark, Taste and the like) work in their own folders, which git ignores. When the user confirms a direction, put its palette, typography and shapes in `docs/ui/style-guide.md` and export the final mockups to `docs/ui/mockups/`, one image per screen and width.
11. At the start of a session, propose the next step the status gives you, with its prompt; do not wait to be asked.
