<!-- status: approved 2026-12-24 · seal 447fe7c05a50 -->
# Test results · app-auriculares

Results only, not the requirements nor the strategy: every row cites by its ID what it checks, following `docs/test-strategy.md`. A feature counts as tested when every scenario of its user stories has a row with "pass".

## Run
- **Fecha:** 2026-12-24, en el equipo de desarrollo (Linux Mint 22.3, Cinnamon sobre X11, GTK 4.14, headsetcontrol 4.4.0), en la rama `construccion/ft-03`.
- **Escenarios:** `G522_RESULTADOS=<archivo> cargo test -p g522-core --test escenarios` ejecuta los bloques `gherkin` de `docs/requirements/features/` con el motor falso y el reloj simulado, y escribe el resultado de cada escenario. Los resultados a mano vienen de las pasadas del usuario con los G522 que recoge el ROADMAP.
- **Resto:** `cargo test` (37 pruebas del binario, 176 de la biblioteca, 62 escenarios, NFR-10 y NFR-11), `cargo test -- --ignored contrato` (5 de 5 contra el simulador del headsetcontrol instalado), `cargo llvm-cov -p g522-core`, `cargo deb -p g522-control`, `quoralfw audit .` y mediciones con la aplicación en marcha (AT-SPI, D-Bus, `/proc` y `ss`). Los scripts de medición se describen en cada fila.
- **Resultado:** de 69 escenarios, 69 pass y 0 fail (FT-07, el idioma de la interfaz, entró con la request 0007). De 21 NFR, 10 pass, 0 fail y 11 pendientes de medir a mano con los G522, en la máquina virtual limpia o con días de uso. Las 7 funcionalidades de la 1.0.0 quedan probadas.

## Success criteria of the BRD

| Criterion | Result | Evidence |
|---|---|---|
| 1. Durante 2 semanas no uso la terminal para ajustar los auriculares | pendiente | Necesita 2 semanas de uso real con la 1.0 instalada |
| 2. Tras apagar y encender los auriculares, los ajustes del perfil activo vuelven solos en 5 s o menos | pendiente | Se mide con NFR-02 (10 ciclos con los G522). En automático, el perfil se aplica en la misma consulta que detecta la vuelta (US-18) |
| 3. Veo la batería sin abrir ninguna ventana, y recibo el aviso al bajar del 20 % y del 10 % | pendiente | El icono con el porcentaje se comprobó a mano en el panel (US-05 y US-06, 2026-12-23); los avisos del 20 % y del 10 % pasan en automático (US-07). Falta ver un aviso real al bajar la batería |
| 4. Las 9 funciones de la 1.0 funcionan desde la interfaz | pass | El usuario comprobó a mano con los G522 la batería (FT-02), los presets, el ecualizador de 10 bandas, el sidetone, el apagado automático, las luces, los avisos de voz y el LED (FT-03), y el ecualizador paramétrico (FT-06) |

## User story scenarios

| US | Scenario | Result | Evidence |
|---|---|---|---|
| US-01 | headsetcontrol compatible | pass | Automático (cucumber, 2026-12-24) |
| US-01 | headsetcontrol no está instalado | pass | Automático (cucumber, 2026-12-24) |
| US-01 | api_version incompatible | pass | Automático (cucumber, 2026-12-24) |
| US-02 | varios ajustes en una sola llamada | pass | Automático (cucumber, 2026-12-24) |
| US-02 | un ajuste falla y el resto no | pass | Automático (cucumber, 2026-12-24) |
| US-02 | hay otro auricular conectado | pass | Automático (cucumber, 2026-12-24) |
| US-03 | auriculares encendidos | pass | Automático (cucumber, 2026-12-24) |
| US-03 | auriculares apagados | pass | Automático (cucumber, 2026-12-24) |
| US-03 | receptor desenchufado | pass | Automático (cucumber, 2026-12-24) |
| US-03 | recién encendidos | pass | Automático (cucumber, 2026-12-24) |
| US-04 | el icono aparece al arrancar | pass | A mano: el usuario lo comprobó en Cinnamon con los G522 (2026-12-23) |
| US-04 | menú del icono | pass | A mano: el usuario lo comprobó en Cinnamon con los G522 (2026-12-23) |
| US-05 | batería al 64 % | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario en Cinnamon con los G522 (2026-12-23) |
| US-05 | el nivel baja | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario en Cinnamon con los G522 (2026-12-23) |
| US-06 | cargando | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario en Cinnamon con los G522 (2026-12-23) |
| US-06 | apagados | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario en Cinnamon con los G522 (2026-12-23) |
| US-06 | la señal de carga sigue cada lectura | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario en Cinnamon con los G522 (2026-12-23) |
| US-07 | baja del 20 % | pass | Automático (cucumber, 2026-12-24) |
| US-07 | el aviso no se repite | pass | Automático (cucumber, 2026-12-24) |
| US-07 | el aviso se vuelve a armar al cargar | pass | Automático (cucumber, 2026-12-24) |
| US-07 | el aviso no se vuelve a armar por oscilaciones | pass | Automático (cucumber, 2026-12-24) |
| US-07 | baja del 10 % | pass | Automático (cucumber, 2026-12-24) |
| US-08 | elegir un preset con los auriculares conectados | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (pasada por la ventana de FT-03) |
| US-09 | ajustar una banda | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (pasada por la ventana de FT-03) |
| US-09 | los valores van en pasos de 0,5 dB y dentro del rango | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (pasada por la ventana de FT-03) |
| US-09 | guardar una curva propia | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (pasada por la ventana de FT-03) |
| US-09 | borrar una curva propia | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (pasada por la ventana de FT-03) |
| US-10 | subir el sidetone | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (pasada por la ventana de FT-03) |
| US-10 | mostrar el nivel leído | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (pasada por la ventana de FT-03) |
| US-11 | apagado automático a los 30 minutos | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (pasada por la ventana de FT-03) |
| US-11 | apagar las luces | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (pasada por la ventana de FT-03) |
| US-11 | desactivar los avisos de voz y encender el LED | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (pasada por la ventana de FT-03) |
| US-12 | cambio con los auriculares apagados | pass | Automático (cucumber, 2026-12-24) |
| US-12 | primer arranque sin valores guardados | pass | Automático (cucumber, 2026-12-24) |
| US-12 | los valores se conservan | pass | Automático (cucumber, 2026-12-24) |
| US-13 | crear un perfil | pass | Automático (cucumber, 2026-12-24) |
| US-13 | un cambio se guarda en el perfil activo | pass | Automático (cucumber, 2026-12-24) |
| US-13 | nombre repetido | pass | Automático (cucumber, 2026-12-24) |
| US-14 | cambiar desde la bandeja | pass | Automático (cucumber, 2026-12-24) y menú de la bandeja pulsado por D-Bus. A mano: el usuario instaló el `.deb` y lo comprobó el 2026-12-24 («funciona todo bien») |
| US-14 | cambiar con los auriculares apagados | pass | Automático (cucumber, 2026-12-24) |
| US-15 | renombrar un perfil | pass | Automático (cucumber, 2026-12-24) |
| US-15 | borrar un perfil que no está activo | pass | Automático (cucumber, 2026-12-24) |
| US-15 | no se puede borrar el perfil activo | pass | Automático (cucumber, 2026-12-24) |
| US-16 | exportar | pass | Automático (cucumber, 2026-12-24) |
| US-16 | importar | pass | Automático (cucumber, 2026-12-24) |
| US-16 | importar un nombre que ya existe | pass | Automático (cucumber, 2026-12-24) |
| US-16 | archivo con valores fuera de rango | pass | Automático (cucumber, 2026-12-24) |
| US-17 | arranque con la sesión | pass | Automático (cucumber, 2026-12-24), sobre la entrada de arranque del `.deb`. A mano: el usuario instaló el `.deb` y lo comprobó el 2026-12-24 («funciona todo bien»): arranca sola con la sesión |
| US-17 | aplica el perfil al arrancar | pass | Automático (cucumber, 2026-12-24) |
| US-18 | encender los auriculares | pass | Automático (cucumber, 2026-12-24) |
| US-18 | se aplican también los cambios pendientes | pass | Automático (cucumber, 2026-12-24) |
| US-18 | primer uso sin perfiles | pass | Automático (cucumber, 2026-12-24) |
| US-19 | falla una vez y el reintento funciona | pass | Automático (cucumber, 2026-12-24) |
| US-19 | sigue fallando tras el reintento | pass | Automático (cucumber, 2026-12-24) |
| US-20 | salir de suspensión | pass | Automático (cucumber, 2026-12-24), con la señal de logind simulada. A mano: el usuario instaló el `.deb` y lo comprobó el 2026-12-24 («funciona todo bien») |
| US-20 | volver a aplicar a mano | pass | Automático (cucumber, 2026-12-24); la opción de la bandeja se pulsó por D-Bus con el simulador. El sidetone cambiado fuera se adopta como valor del perfil (FR-19), como decidió el usuario el 2026-12-24 |
| US-21 | ajustar un filtro del paramétrico | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (FT-06 y request 0006) |
| US-21 | pasar a paramétrico sin cambiar el sonido | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (FT-06 y request 0006) |
| US-21 | elegir un preset en la vista paramétrica | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (FT-06 y request 0006) |
| US-21 | los valores del paramétrico se quedan dentro del rango | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (FT-06 y request 0006) |
| US-21 | volver a 10 bandas desde un ajuste paramétrico propio | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (FT-06 y request 0006) |
| US-22 | la curva muestra el efecto de los filtros | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (FT-06 y request 0006) |
| US-22 | arrastrar un filtro en la curva | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (FT-06 y request 0006) |
| US-22 | guardar un ajuste paramétrico | pass | Automático (cucumber, 2026-12-24) y a mano por el usuario con los G522 (FT-06 y request 0006) |
| US-23 | cambiar a inglés | pass | Automático (cucumber, 2026-12-24) y a mano: el usuario reinstaló el `.deb` y comprobó el 2026-12-24 que la interfaz cambia de idioma y que se guarda |
| US-23 | los avisos siguen el idioma | pass | Automático (cucumber, 2026-12-24) y a mano: el usuario reinstaló el `.deb` y comprobó el 2026-12-24 que la interfaz cambia de idioma y que se guarda |
| US-23 | el idioma se recuerda | pass | Automático (cucumber, 2026-12-24) y a mano: el usuario reinstaló el `.deb` y comprobó el 2026-12-24 que la interfaz cambia de idioma y que se guarda |
| US-23 | sin idioma elegido | pass | Automático (cucumber, 2026-12-24) y a mano: el usuario reinstaló el `.deb` y comprobó el 2026-12-24 que la interfaz cambia de idioma y que se guarda |
| US-23 | los números siguen el idioma | pass | Automático (cucumber, 2026-12-24) y a mano: el usuario reinstaló el `.deb` y comprobó el 2026-12-24 que la interfaz cambia de idioma y que se guarda |

## Non-functional requirements

| NFR | Threshold | Measured | Result |
|---|---|---|---|
| NFR-01 | ≤ 1 s para aplicar un perfil completo | Sin medir: necesita 10 cambios de perfil con los G522 y marcas de tiempo, y la aplicación todavía no escribe un log con ellas. En automático, el perfil va en una sola llamada (US-14) | pendiente |
| NFR-02 | ≤ 5 s desde el encendido hasta el último ajuste | Sin medir: 10 ciclos de apagado y encendido con los G522. El spike del 2026-12-23 midió que responden 4,5 s después de encenderlos | pendiente |
| NFR-03 | ≤ 3 s para notar el apagado o la vuelta | Sin medir con la 1.0 (los mismos 10 ciclos). El spike del 2026-12-23 midió 1,3 s al apagarlos, con la misma consulta (`--timeout 500`) | pendiente |
| NFR-04 | 0 bloqueos del bucle de GTK de más de 100 ms | 0 bloqueos. Con un headsetcontrol falso que tarda 4,5 s y el interruptor de las luces pulsado, el hilo de GTK respondió por AT-SPI en 1,7 ms como máximo (mediana 0,8 ms) en 960 medidas durante 20 s | pass |
| NFR-05 | ≤ 2 s desde el arranque hasta el icono | 0,135 s como máximo en 5 arranques: tiempo hasta que el icono queda registrado en el vigilante de la bandeja (binario de release, simulador) | pass |
| NFR-06 | ≤ 1 % de un núcleo en reposo durante 10 min | 0,12 % de `g522-control` de media en 10 min con los G522 conectados y solo la bandeja (lo que mide `pidstat -p`, leído de `/proc`). Los headsetcontrol que lanza cada 1,5 s suman otro 1,00 %: con ellos, 1,12 %, por encima del umbral. El usuario decidió el 2026-12-24 darlo por bueno contando solo el proceso, como mide el método acordado | pass |
| NFR-07 | ≤ 150 MB de RSS, y crecimiento ≤ 10 % en 7 días | 114,0 MB al arrancar y 116,5 MB como máximo en 10 min (VmRSS). Falta la medida tras 7 días de uso | pendiente |
| NFR-08 | 0 cortes audibles en 30 min | Sin medir: 30 min de música con los G522 y escucha a mano | pendiente |
| NFR-09 | ≥ 19 de 20 ciclos con todos los ajustes confirmados | Sin medir: 20 ciclos de apagado y encendido con los G522. En automático pasan los escenarios de US-18 y US-19 | pendiente |
| NFR-10 | 0 perfiles perdidos o dañados en 50 cierres forzados | 0 en 50 cierres con `SIGKILL` a mitad de guardar (`tests/integridad.rs`), y 0 en 150 al repetirla 3 veces. La prueba detecta un guardado que no sea atómico | pass |
| NFR-11 | 0 cierres con 12 salidas inesperadas | 0 cierres con las 7 salidas del simulador y las 5 defectuosas, por la comprobación al arrancar, aplicar, la consulta y la reaplicación (`tests/robustez.rs`). La prueba detecta un pánico | pass |
| NFR-12 | 100 % de los escenarios pasan en la plataforma soportada | En este equipo: 62 de 62 escenarios automáticos y 5 de 5 pruebas de contrato con headsetcontrol 4.4.0 (api_version 1.10). Falta la máquina virtual limpia con el simulador | pendiente |
| NFR-13 | ≤ 2 clics para cambiar de perfil desde la bandeja | 2: los perfiles están en el primer nivel del menú (comprobado por D-Bus), y el usuario lo usó a mano el 2026-12-24 | pass |
| NFR-14 | 10 de 10 valores legibles a 22 y 32 px en dos temas | Sin medir: capturas del panel con Mint-Y claro y Mint-Y-Dark. El icono se revisó a mano en el panel oscuro (US-05, 2026-12-23) | pendiente |
| NFR-15 | 0 colores o CSS propios fuera del icono, y 0 textos ilegibles en 2 temas | 0: la ventana solo usa clases del tema (`dim-label`, `error`, `flat`, `linked`, `suggested-action`) y la gráfica pinta con los colores del tema. Capturas de las dos vistas con Mint-Y-Aqua y Mint-Y-Dark-Aqua, todo legible | pass |
| NFR-16 | 100 % de los controles con teclado y nombre accesible | 39 de 39 controles con nombre accesible y alcanzables con el foco (recorrido por AT-SPI de la ventana, las dos vistas y el menú de perfiles). Falta la pasada a mano con Tab y Orca | pendiente |
| NFR-17 | 100 % de los textos propios visibles en español y en inglés (request 0007) | La prueba automática recorre los textos del catálogo (ADR-0004) en los dos idiomas: todos están en los dos, con los mismos datos, y ninguno en inglés lleva tildes, ñ, ¿, ¡ ni «». En el binario no queda ningún texto visible fuera del catálogo. El usuario comprobó a mano la ventana y la bandeja en inglés el 2026-12-24 | pass |
| NFR-18 | 0 usos de sudo, pkexec o setuid para usarla | 0 en el código (las 2 apariciones de `sudo` son el texto que explica cómo instalar headsetcontrol) y ningún archivo setuid en el `.deb`. Falta usarla como usuario normal en la máquina virtual | pendiente |
| NFR-19 | 0 conexiones de red | 0 conexiones TCP o UDP de `g522-control` ni de headsetcontrol en 60 muestras de `ss -tunap`, una cada 10 s durante 10 min | pass |
| NFR-20 | 1 módulo con todas las llamadas, y ≥ 80 % de cobertura | 1 módulo: `engine.rs` es el único que lanza procesos. Cobertura de las líneas de producción (sin los módulos de prueba): headsetcontrol 90,0 %, perfiles 96,0 % y reaplicación 91,0 % (`cargo llvm-cov`) | pass |
| NFR-21 | 1 orden de instalación, 0 pasos después y un `.deb` ≤ 10 MB | `.deb` de 1,50 MB, que depende de headsetcontrol e instala la entrada de arranque con la sesión. Falta instalarlo en la máquina virtual limpia | pendiente |

## Integration
- **Piezas propias:** la biblioteca `g522-core` (coordinador, perfiles y reaplicación) y el binario `g522-control` (ventana, bandeja, avisos y vigilante de suspensión) se probaron juntos con el simulador: aplicar el perfil al arrancar, cambiar de perfil y volver a aplicarlo pulsando la bandeja por D-Bus, y exportar e importar en la ventana por AT-SPI.
- **headsetcontrol 4.4.0:** 5 de 5 pruebas de contrato contra el simulador del instalado, y 10 min de consultas a los G522 reales sin errores (NFR-06).
- **Escritorio:** el icono se registra en `xapp-sn-watcher` (NFR-05), y el vigilante de suspensión se conecta a logind sin errores. Falta una suspensión real (US-20) y ver las notificaciones de verdad.
- **headsetcontrol al arrancar (US-01):** hasta el 2026-12-24 solo lo comprobaba el núcleo (los escenarios pasaban), pero la ventana no enseñaba el aviso ni desactivaba los ajustes. Desde entonces, el coordinador lo comprueba al arrancar y la ventana muestra el aviso, en el idioma elegido, y desactiva los ajustes si headsetcontrol falta o no es compatible.
- **Integración continua:**
  - `rust` (formato, clippy y pruebas) falló en todos los commits de `construccion/ft-03` porque GitHub no tenía las bibliotecas de GTK 4 y clippy no compilaba `g522-control`. Desde `922f7c7` instala `libgtk-4-dev`, y pasa.
  - `quoralfw check` falla porque GitHub no puede usar la acción `LazaroTupo/ops-marco-lab`. Ese flujo lo escribe `quoralfw install-hooks`; en este equipo, `quoralfw check .` no da errores. El usuario decidió el 2026-12-24 dejarlo así por ahora: se arregla en `ops-marco-lab`.

## Security review
- **Secretos:** ninguno. Los hooks revisan cada commit, y `quoralfw check --public .` no encuentra secretos; solo pide revisar `docs/feasibility.md`, que enseña las horas estimadas.
- **Dependencias** (`quoralfw audit .`, 2026-12-24): de 250 bibliotecas, 5 tienen avisos, y ninguno es una vulnerabilidad explotable en lo que se instala:
  - `time` 0.3.45 (denegación de servicio, moderada; corregida en la 0.3.47) solo entra en macOS, con `mac-notification-sys`: no se compila en Linux ni va en el `.deb`. La versión corregida necesita un Rust más nuevo que el mínimo del proyecto (1.85);
  - `humantime` 2.4.0 (sin mantenimiento) solo se usa en las pruebas, con cucumber;
  - `zbus_names`, `zvariant` y `zvariant_derive` 5.x (sin mantenimiento, sin versión que lo corrija) sí van en el paquete: llegan con zbus 5, que usan ksni, notify-rust y el vigilante de suspensión.
- **Datos sensibles:** no los hay. La aplicación no usa la red (NFR-19) ni privilegios (NFR-18), y guarda sus archivos en `~/.config/g522-control/` y `~/.local/state/g522-control/` con los permisos del usuario.

## Personal data
No maneja datos personales: guarda solo los ajustes de los auriculares, los nombres de perfiles y de curvas que elige el usuario, y el estado de cada ajuste, en su carpeta personal y sin enviarlos a ningún sitio.
