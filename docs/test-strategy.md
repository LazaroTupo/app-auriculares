<!-- status: approved 2026-12-24 · seal bcf4c56fcf32 -->
# Test strategy · app-auriculares

How it will be tested, decided before building. The test cases do not go here: they are the user story scenarios, the "How it is measured" column of the NFRs and the success criteria of the BRD. The results go to `docs/test-results.md`.

Idea central: la lógica (headsetcontrol, perfiles, batería, reaplicación) vive en una biblioteca sin GTK, y habla con headsetcontrol a través de un "motor" intercambiable. En las pruebas, ese motor es uno falso que responde lo que cada escenario necesita, con un reloj simulado para los 60 s de la batería y los tiempos de reconexión. La bandeja y la ventana son una capa fina encima, que muestra el estado de la biblioteca. Así, casi todos los escenarios se prueban sin auriculares ni pantalla, y a mano queda solo lo que se ve o lo que necesita hardware real.

## Test types and tools

| Type | Tool | What it covers |
|---|---|---|
| Unitarias | `cargo test` | Reglas y cálculos sueltos: umbrales de batería (RULE-04), rangos y pasos del ecualizador, sidetone en 10 niveles, lectura del JSON y de `actions`, comprobación de `api_version`, reglas de perfiles (RULE-11 a RULE-14) |
| Escenarios (aceptación) | `cucumber` (cucumber-rs), con un extractor propio (`cargo xtask escenarios`) | Los escenarios Given/When/Then de las historias, ejecutados tal como están escritos en `docs/requirements/features/`, contra la biblioteca con el motor falso y el reloj simulado |
| Contrato con headsetcontrol | `cargo test -- --ignored contrato`, contra el headsetcontrol instalado | Que la salida real del simulador (`--test-device 0` a `6`) sigue coincidiendo con las muestras guardadas. Avisa si una actualización por apt cambia el formato |
| Robustez | `cargo test` con muestras guardadas | NFR-11: las 7 salidas del simulador y 5 defectuosas no cierran la aplicación |
| Integridad de datos | `cargo test` (prueba de integración con un proceso hijo) | NFR-10: matar el proceso durante el guardado 50 veces y comprobar que ningún perfil se pierde ni se daña |
| Interfaz, a mano | Cinnamon real, GTK Inspector (`GTK_DEBUG=interactive`) y Orca | Bandeja y menú, legibilidad del porcentaje, tema, teclado y lector de pantalla (NFR-13 a NFR-16) |
| Hardware, a mano | Los G522 y el log de la aplicación con marcas de tiempo | Reconexión, tiempos y audio con los auriculares reales (NFR-01 a NFR-03, NFR-08 y NFR-09) |
| Consumo y privacidad | `pidstat` (paquete sysstat), `ps -o rss` y `ss -tunap` | NFR-06, NFR-07 y NFR-19 |
| Estática | `cargo fmt --check` y `cargo clippy -- -D warnings` | Estilo y errores comunes |
| Cobertura | `cargo llvm-cov` | NFR-20: ≥ 80 % de líneas en los módulos de headsetcontrol, perfiles y reaplicación |
| Dependencias | `quoralfw audit .` (base OSV) | Bibliotecas de Rust con vulnerabilidades conocidas |
| Paquete | `cargo deb` y `lintian` | Que el `.deb` se construye y no tiene errores de empaquetado (NFR-21) |

Lo que la construcción tiene que dar para que esto funcione (entrada para la arquitectura de la fase 3):
- **Motor intercambiable:** un trait de motor, con dos implementaciones: la real, que lanza headsetcontrol, y la falsa, con guion de respuestas.
- **Tiempo inyectable:** un reloj que se pueda simular.
- **Log de diagnóstico:** con marcas de tiempo, en `~/.local/state/`, para medir los NFR de tiempo con los auriculares reales.
- **Modo simulador:** activado por una variable de entorno, `G522_TEST_DEVICE=<N>`, que hace hablar a la aplicación con `headsetcontrol --test-device <N> -d f00b:a00c`. Sirve para la máquina virtual, que no tiene auriculares.

## What is automated
El extractor saca los bloques `gherkin` de cada historia y los etiqueta con su US. Así los escenarios no se copian a mano, y el documento de la funcionalidad es la única fuente. Al terminar, `cargo xtask escenarios` escribe una fila por escenario en `docs/test-results.md` (US, nombre exacto del escenario, pass o fail, evidencia), que es lo que el marco cuenta para marcar una funcionalidad como Tested. Las filas de las pruebas a mano las añado yo con la fecha y la evidencia (captura o extracto del log).

Un escenario marcado "A + manual" necesita las dos cosas: la prueba automática en verde y la comprobación a mano, porque lo que se ve o el hardware real no se pueden simular del todo.

| Historias | Escenarios | Cómo |
|---|---|---|
| US-01, US-02, US-03 | 9 | Automáticos. US-03 usa las salidas reales de los G522 (encendidos, apagados y cargando) capturadas en el spike |
| US-04 | 2 | A mano: el icono y el menú en la bandeja de Cinnamon |
| US-05, US-06 | 4 | A + manual: el estado del icono (texto y señal de carga) se prueba automáticamente; que se vea bien, a mano |
| US-07 | 4 | Automáticos, con un notificador falso |
| US-08, US-09, US-10, US-11 | 10 | A + manual: lo que recibe headsetcontrol y el estado se prueban automáticamente; una pasada a mano por la ventana con los G522 |
| US-12 | 3 | Automáticos |
| US-13, US-15, US-16 | 10 | Automáticos |
| US-14 | 2 | A + manual: el cambio de perfil es automático; los 2 clics desde la bandeja, a mano |
| US-17 | 2 | "Arranque con la sesión", a mano (iniciar sesión en Cinnamon); "Aplica el perfil al arrancar", automático |
| US-18, US-19 | 5 | Automáticos, con el motor falso y el reloj simulado; además, US-18 a mano con los G522 para NFR-02 y NFR-09 |
| US-20 | 2 | A + manual: la señal de salida de suspensión (logind) se simula; una suspensión real a mano |
| US-23 | 5 | A + manual: los textos de los dos idiomas, el idioma guardado y los números, automáticos con el catálogo; una pasada a mano por la ventana y la bandeja en inglés |

| NFR | Cómo |
|---|---|
| NFR-04, NFR-10, NFR-11, NFR-20 | Automáticos, en cada cambio (CI) |
| NFR-01, NFR-02, NFR-03, NFR-08, NFR-09 | A mano con los G522, midiendo con el log y un cronómetro. Antes de publicar y cuando cambie la reaplicación |
| NFR-05, NFR-06, NFR-07, NFR-19 | Medidos a mano con un script en este equipo, antes de publicar. NFR-07 necesita 7 días de uso |
| NFR-12, NFR-18, NFR-21 | A mano en la máquina virtual limpia, con el `.deb` y el modo simulador |
| NFR-13, NFR-14, NFR-15, NFR-16, NFR-17 | A mano: capturas con Mint-Y claro y Mint-Y-Dark, teclado, Orca y capturas de la ventana en inglés (NFR-17, request 0007) |

Coste: el extractor y el informe cuestan unas 3 h de las 6 h de pruebas de la viabilidad. Si se comen demasiado, el plan B son tests de Rust con el nombre del escenario y las filas escritas a mano.

## Environments and test data
- **Este equipo (desarrollo):** Linux Mint 22.3, Cinnamon 6.6 sobre X11, GTK 4.14, headsetcontrol 4.4.0 del PPA y los G522 reales con su receptor. Aquí corren las pruebas automáticas, las de interfaz y las de hardware.
- **Máquina virtual limpia:** Linux Mint 22.3 en GNOME Boxes, con el PPA de headsetcontrol y sin auriculares. Sirve para instalar el `.deb` y probarlo en modo simulador (NFR-12, NFR-18, NFR-19 y NFR-21).
- **CI:** GitHub Actions con `ubuntu-24.04`, la misma base que Mint 22.3. Sin headsetcontrol, sin pantalla y sin auriculares: las pruebas usan el motor falso y las muestras guardadas.

**Datos de prueba:**
- **Muestras de headsetcontrol**, en `tests/fixtures/headsetcontrol/`: las salidas JSON del simulador (`--test-device 0` a `6`), las de los G522 reales encendidos, apagados y cargando, capturadas en el spike, y 5 salidas defectuosas hechas a mano.
- **Perfiles inventados**, como "Juegos", "Películas" y "Llamadas".

La aplicación no maneja datos personales, y las muestras no contienen ninguno: solo el modelo y los identificadores USB de los auriculares.

## Continuous integration
En cada push y pull request:
- **El workflow que ya existe, `quoralfw.yml`,** ejecuta `quoralfw check .`. Ese archivo lo escribe el marco, así que no se toca.
- **Un workflow nuevo, `rust.yml`,** se crea en la fase 4 y ejecuta, por este orden:
  - `cargo fmt --check` y `cargo clippy -- -D warnings`;
  - `cargo test`, con las unitarias, los escenarios, la robustez y la integridad de datos;
  - `cargo llvm-cov`, que falla si la cobertura de los módulos de NFR-20 baja del 80 %;
  - `cargo deb` y `lintian`;
  - `quoralfw audit .`.

Un cambio se rechaza si falla cualquiera de esos pasos. Las pruebas de contrato, de interfaz, de hardware y de la máquina virtual no corren en CI, porque necesitan headsetcontrol, pantalla o los auriculares. Se hacen antes de publicar cada versión, y la de contrato también después de cada actualización de headsetcontrol por apt.

## Release threshold
Para publicar la 1.0.0 tiene que cumplirse todo esto:

- **Escenarios:** 53 de 53 con una fila "pass" en `docs/test-results.md`, de modo que las 5 funcionalidades estén en Tested.
- **NFR:** los 21 dentro de su umbral; NFR-02 y NFR-03 con el valor confirmado tras el spike.
- **CI:** en verde. Formato, 0 avisos de clippy, pruebas, cobertura ≥ 80 % y 0 errores de lintian.
- **Validación:** `quoralfw check .` con 0 errores.
- **Dependencias:** `quoralfw audit .` sin vulnerabilidades conocidas, salvo una justificada por escrito.
- **Paquete:** el `.deb` instalado y funcionando en la máquina virtual limpia.
- **Fallos:** 0 abiertos que cierren la aplicación, apliquen ajustes equivocados o pierdan perfiles.
- **BRD:** los criterios de éxito 2, 3 y 4 comprobados. El criterio 1 (2 semanas sin usar la terminal) se mide después de publicar, en la validación.
