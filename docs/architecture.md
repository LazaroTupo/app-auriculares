<!-- status: approved 2026-12-24 · seal e9af04077b01 -->
# Architecture · app-auriculares

The validator requires three Mermaid diagrams in this document: a C4 context diagram (`C4Context`), a C4 container diagram (`C4Container`) and at least one sequence diagram (`sequenceDiagram`).

G522 Control es un único proceso residente escrito en Rust (ADR-0001). Habla con los G522 solo a través de headsetcontrol, lanzado como proceso aparte con `-o json` (ADR-0002). La lógica vive en una biblioteca sin GTK y la interfaz es una capa fina encima, para que casi todo se pueda probar sin auriculares ni pantalla (`docs/test-strategy.md`).

## Context (C4 level 1)
Yo uso la aplicación desde la bandeja y la ventana. La aplicación habla con:
- **headsetcontrol**, que a su vez habla con los G522 por el receptor;
- **el escritorio Cinnamon:** la bandeja (StatusNotifierItem a través de `xapp-sn-watcher`), el servicio de notificaciones y el arranque con la sesión;
- **logind**, que avisa cuando el PC sale de suspensión;
- **el disco**, donde guarda los perfiles.

```mermaid
C4Context
  title Contexto de G522 Control
  Person(yo, "Yo", "Usuario de los G522 en Linux Mint")
  System(app, "G522 Control", "Batería, ajustes y perfiles de los G522, y reaplicación al reconectar")
  System_Ext(hsc, "headsetcontrol 4.4", "CLI del PPA. Habla HID con los auriculares")
  System_Ext(g522, "Logitech G522 y receptor LIGHTSPEED", "Guardan sus ajustes. Solo se leen la batería y el sidetone")
  System_Ext(cinnamon, "Escritorio Cinnamon", "Bandeja vía xapp-sn-watcher, notificaciones y autostart XDG")
  System_Ext(logind, "systemd-logind", "Señal de suspensión y reanudación por D-Bus")
  Rel(yo, app, "Usa", "bandeja y ventana")
  Rel(app, hsc, "Lanza y lee", "proceso, -o json")
  Rel(hsc, g522, "Lee y ajusta", "HID USB")
  Rel(app, cinnamon, "Muestra icono y avisos", "D-Bus")
  Rel(logind, app, "Avisa al reanudar", "D-Bus")
```

## Containers (C4 level 2)
Solo hay un proceso propio: el binario `g522-control`, que arranca con la sesión y se queda residente. headsetcontrol se lanza como un proceso aparte en cada consulta. Los datos son dos archivos JSON y un log, en las carpetas XDG del usuario.

```mermaid
C4Container
  title Contenedores de G522 Control
  Person(yo, "Yo")
  System_Boundary(sys, "G522 Control") {
    Container(bin, "g522-control", "Rust, gtk4-rs, ksni, notify-rust, zbus", "Proceso residente: bandeja, ventana, avisos y coordinación con headsetcontrol")
    ContainerDb(perfiles, "perfiles.json", "JSON en ~/.config/g522-control/", "Perfiles, perfil activo y curvas propias")
    ContainerDb(estado, "estado.json", "JSON en ~/.local/state/g522-control/", "Estado de cada ajuste: aplicado, pendiente o sin aplicar")
    ContainerDb(log, "g522-control.log", "texto en ~/.local/state/g522-control/", "Llamadas a headsetcontrol con marcas de tiempo")
  }
  System_Ext(hsc, "headsetcontrol", "Proceso aparte por consulta")
  System_Ext(cinnamon, "Cinnamon", "Bandeja SNI y notificaciones")
  System_Ext(logind, "logind", "PrepareForSleep")
  Rel(yo, bin, "Usa")
  Rel(bin, perfiles, "Lee y escribe", "escritura atómica")
  Rel(bin, estado, "Lee y escribe", "escritura atómica")
  Rel(bin, log, "Escribe")
  Rel(bin, hsc, "Lanza", "-d 046d:0b18 -o json")
  Rel(bin, cinnamon, "Icono, menú y avisos", "D-Bus")
  Rel(logind, bin, "Reanudación", "D-Bus")
```

**Qué instala el `.deb`** (cargo-deb):
- **Binario:** `/usr/bin/g522-control`.
- **Entradas `.desktop`:** una en `/usr/share/applications/` y otra de arranque con la sesión en `/etc/xdg/autostart/`. Cinnamon permite desactivarla en "Aplicaciones al inicio".
- **Iconos:** en `/usr/share/icons/hicolor/`.
- **Traducciones:** en `/usr/share/locale/`.
- **Dependencias:** `headsetcontrol (>= 4.4)` y `libgtk-4-1 (>= 4.14)`.

## Components (C4 level 3)
El repositorio es un workspace de cargo con dos crates y una herramienta:

- **`crates/g522-core`:** biblioteca sin GTK con toda la lógica. Es lo que prueban `cargo test` y los escenarios.
- **`crates/g522-control`:** binario con la ventana, la bandeja, los avisos y el vigilante de suspensión.
- **`xtask`:** `cargo xtask escenarios` extrae los escenarios de los documentos de funcionalidad, los ejecuta con cucumber-rs y escribe las filas de `docs/test-results.md`.

```mermaid
C4Component
  title Componentes de g522-control
  Container_Boundary(ui, "g522-control (binario)") {
    Component(ventana, "Ventana", "gtk4-rs, sin libadwaita", "Ajustes (FT-03 y FT-06) y perfiles (FT-04)")
    Component(bandeja, "Bandeja", "ksni", "Icono con el porcentaje dibujado, menú de perfiles, reaplicar, abrir y salir")
    Component(avisos, "Avisos", "notify-rust", "Batería baja, fallos al aplicar y problemas con headsetcontrol")
    Component(suspension, "Vigilante de suspensión", "zbus", "Escucha PrepareForSleep de logind")
  }
  Container_Boundary(core, "g522-core (biblioteca)") {
    Component(coord, "Coordinador", "hilo propio", "Monitor de conexión, aplicador y estado. Único dueño del motor")
    Component(motor, "Motor", "trait Engine", "HeadsetControlEngine lanza el proceso. FakeEngine responde en las pruebas")
    Component(bateria, "Batería", "Rust", "Carga en tiempo real (RULE-18) y umbrales con margen (RULE-04)")
    Component(eq, "Ecualizador", "Rust", "Preset, 10 bandas o paramétrico (RULE-10), cambio de modo (RULE-19 y RULE-20) y forma de la curva para la gráfica")
    Component(store, "Perfiles y estado", "serde_json", "Reglas de perfiles, importar y exportar, escritura atómica")
    Component(reloj, "Reloj", "trait Clock", "Real, o simulado en las pruebas")
  }
  Rel(ventana, coord, "Órdenes y estado", "canales")
  Rel(bandeja, coord, "Órdenes y estado", "canales")
  Rel(suspension, coord, "Reanudado", "canal")
  Rel(coord, avisos, "Pide avisos")
  Rel(coord, motor, "Consulta y aplica")
  Rel(coord, bateria, "Lecturas")
  Rel(coord, store, "Lee y guarda")
  Rel(ventana, eq, "Curva para la gráfica")
  Rel(coord, reloj, "Espera y hora")
```

**Hilos.**
- **Bucle de GTK:** la ventana vive en el hilo principal.
- **Coordinador:** vive en su propio hilo y es el único que llama a headsetcontrol, así que las llamadas nunca se solapan sobre el HID.
- **Bandeja y vigilante de suspensión:** cada uno corre en su hilo de D-Bus.
- **Comunicación:** todos hablan con el coordinador por canales (`async-channel`). La ventana recibe el estado con `glib::spawn_future_local`, así que el bucle de GTK nunca espera a headsetcontrol (NFR-04).

**Monitor de conexión** (dentro del coordinador). Todas las consultas llevan `-d 046d:0b18 -b -o json --timeout 500`, y cada consulta trae también la batería.
- **Conectados:** consulta cada 1,5 s, para notar el apagado en ≤ 3 s (NFR-03).
- **Apagados o sin receptor:** consulta en bucle con 0,2 s de pausa. Cada consulta tarda 0,5–1,0 s, así que se nota la vuelta en ≤ 1,3 s, y los auriculares responden 4,5 s después de encenderlos (NFR-02).
- **Qué cuenta como conectado:** que llegue la batería, aunque el estado sea `partial` (RULE-17).
- **Atascos:** si headsetcontrol no termina en 5 s, el motor lo mata y la consulta cuenta como fallida.

**Aplicador** (dentro del coordinador).
- **Cuándo aplica** el perfil activo y los pendientes: al arrancar (FR-35), cuando el monitor detecta la vuelta (FR-37), al reanudar (FR-40) y a mano (FR-41).
- **Cómo:** una sola llamada con todos los ajustes, y lectura de `actions` uno a uno (RULE-01). Lo que falle se reintenta una vez (FR-38). Si sigue fallando, se avisa y queda pendiente (FR-39).
- **Sidetone:** se elige en niveles 0–9 y se envía como `round(nivel × 128 / 9)`. Por ejemplo, el nivel 7 se envía como 100 y se lee de vuelta como paso 7.

**Batería.**
- **Valor mostrado:** el icono se refresca cada 60 s (FR-08), y además en cuanto cambia la conexión o la carga. Así las oscilaciones del nivel no lo hacen parpadear.
- **Carga:** se muestra en tiempo real, tal como la dice cada lectura (RULE-18, request 0003), aunque los auriculares manden a ratos una lectura suelta de "no cargo".
- **Avisos:** se disparan al cruzar el 20 % y el 10 %, y se rearman a +5 puntos (RULE-04).

## Main flows (sequence)

### Reaplicar al encender los auriculares (FT-05)
El flujo principal: los auriculares vuelven y reciben el perfil activo con lo pendiente.

```mermaid
sequenceDiagram
  participant C as Coordinador
  participant M as Motor
  participant H as headsetcontrol
  participant G as G522 y receptor
  participant P as Perfiles y estado
  participant B as Bandeja
  participant N as Avisos
  loop Apagados, pausa de 0,2 s
    C->>M: consultar con timeout de 500 ms
    M->>H: -d 046d:0b18 -b -o json --timeout 500
    H->>G: lectura HID sin respuesta
    H-->>M: partial y BATTERY_UNAVAILABLE en 0,5 a 1,0 s
    M-->>C: apagados
  end
  Note over G: Enciendo los auriculares
  C->>M: consultar con timeout de 500 ms
  M->>H: -d 046d:0b18 -b -o json --timeout 500
  H->>G: lectura HID
  H-->>M: batería BATTERY_CHARGING y sidetone sin respuesta, partial
  M-->>C: conectados por RULE-17
  C->>P: perfil activo y ajustes pendientes
  P-->>C: ajustes
  C->>M: aplicar todos los ajustes
  M->>H: una llamada con -e o -p, -s, -i, -l, -v y el LED
  H->>G: escrituras HID
  H-->>M: actions con status por ajuste
  M-->>C: resultados por ajuste
  opt Alguno falló
    C->>M: aplicar de nuevo solo los que fallaron
    M->>H: segunda llamada
    H-->>M: actions
    M-->>C: resultados
    C->>N: aviso de los que siguen fallando
  end
  C->>P: marcar aplicados o pendientes con escritura atómica
  C->>B: conectados y batería
```

### Cambiar de perfil desde la bandeja (FT-04)

```mermaid
sequenceDiagram
  actor U as Yo
  participant B as Bandeja
  participant C as Coordinador
  participant P as Perfiles y estado
  participant M as Motor
  participant H as headsetcontrol
  participant V as Ventana
  U->>B: clic en el icono
  B-->>U: menú con los perfiles
  U->>B: elijo Películas
  B->>C: activar Películas, por canal
  C->>P: guardar Películas como activo
  alt Conectados
    C->>M: aplicar los ajustes de Películas
    M->>H: una llamada con todos los ajustes
    H-->>M: actions
    M-->>C: resultados por ajuste
    C->>P: marcar aplicados o pendientes
  else Apagados o sin receptor
    C->>P: marcar todo pendiente por RULE-08
  end
  C->>B: perfil activo y estado
  C->>V: perfil activo y estado, vía glib
```

### Batería y avisos (FT-02)

```mermaid
sequenceDiagram
  participant C as Coordinador
  participant T as Batería
  participant B as Bandeja
  participant N as Avisos
  C->>T: lectura con nivel, estado de carga y hora
  T->>T: carga de la lectura actual por RULE-18
  T->>T: umbrales de 20 y 10 con rearme a +5 por RULE-04
  alt Pasaron 60 s o cambió la carga o la conexión
    T-->>C: valor que mostrar
    C->>B: dibujar el porcentaje y la señal de carga
  end
  opt Acaba de cruzar un umbral armado
    T-->>C: aviso de batería baja
    C->>N: notificación del escritorio
  end
```

## Data
Todo queda en el equipo del usuario, en sus carpetas XDG. No hay datos personales ni red (NFR-19).

| Archivo | Qué guarda | Cuánto dura |
|---|---|---|
| `~/.config/g522-control/perfiles.json` | Versión del formato, perfil activo, perfiles con todos sus ajustes y curvas propias del ecualizador | Hasta que el usuario lo borre |
| `~/.local/state/g522-control/estado.json` | El estado de cada ajuste del perfil activo (aplicado, pendiente o sin aplicar), la vista del ecualizador y el idioma de la interfaz (ADR-0004) | Se reescribe tras cada aplicación |
| `~/.local/state/g522-control/g522-control.log` | Cada llamada a headsetcontrol, con hora, duración y resultado | Rota a 1 MB, con 3 copias |
| Archivo exportado (lo elige el usuario) | Los perfiles y las curvas propias, en el mismo formato que `perfiles.json` | Lo que el usuario quiera |

Un perfil guarda: el ecualizador (un preset de 0 a 4; una curva de 10 valores entre −6 y +6 en pasos de 0,5; o un ajuste paramétrico de 10 filtros, cada uno con frecuencia de 20 a 20 000 Hz, ganancia de −6 a +6 dB en pasos de 0,5 y Q de 0,1 a 7,9), el sidetone (0–9), el apagado automático (0–90 min), las luces, los avisos de voz y el LED de silencio del micrófono (encendido o apagado).

- **Escritura atómica (NFR-10):** se escribe a un archivo temporal en la misma carpeta, se hace `fsync` y se renombra.
- **Formato versionado:** el campo `version` permite migrarlo en versiones futuras.
- **Importar:** valida todo el archivo antes de tocar nada (FR-33).

## External integrations
- **headsetcontrol (PPA, `api_version` 1.x).** Es el motor de todo.
  - **Al arrancar** se comprueba que existe y que su versión es compatible (FR-01, FR-02). Si no, se avisa y los controles quedan desactivados.
  - **Cada llamada** tiene un límite de 5 s. Una respuesta inesperada no cierra la aplicación (NFR-11), y lo que falla queda pendiente.
  - **Si se actualiza por apt,** la prueba de contrato lo vigila.
- **Bandeja de Cinnamon (StatusNotifierItem vía `xapp-sn-watcher`).** Si no está disponible, el icono no aparece, pero la aplicación sigue funcionando y la ventana se abre desde el menú del sistema.
- **Notificaciones (`org.freedesktop.Notifications`).** Si fallan, el aviso queda solo en el log.
- **logind (`PrepareForSleep`).** Si no está, no hay reaplicación al reanudar, pero sigue la reaplicación a mano (FR-41).

## Testability
Cómo cumple la arquitectura los requisitos de `docs/test-strategy.md`:
- **Motor intercambiable:** el trait `Engine` tiene dos implementaciones, `HeadsetControlEngine` (el proceso real) y `FakeEngine` (un guion de respuestas, que incluye las muestras reales de `tests/fixtures/headsetcontrol/`).
- **Tiempo:** el trait `Clock` permite simular los 60 s de la batería y los tiempos de reconexión sin esperar.
- **Sin pantalla:** `g522-core` no depende de GTK, así que los escenarios corren en CI sin pantalla ni auriculares.
- **Log con marcas de tiempo:** mide NFR-01, NFR-02, NFR-03 y NFR-09 con los auriculares reales.
- **Modo simulador:** `G522_TEST_DEVICE=<N>` cambia el motor a `headsetcontrol --test-device <N> -d f00b:a00c`. Sirve para la máquina virtual sin auriculares.

## Risks and open questions
- **Coste de consultar cada 1,5 s con los auriculares conectados.** Lanzar un proceso tan a menudo puede acercarse al límite de CPU (NFR-06, ≤ 1 %) o afectar al audio (NFR-08). Durante la prueba se consultó 3 veces por segundo con música sonando y no se notaron cortes, pero no se midió. Hay dos alternativas: el modo `headsetcontrol -f` (un solo proceso que repite la consulta), o alargar el intervalo cuando no hay cambios. Se mide con el primer prototipo, y la decisión va a un ADR.
- **Porcentaje dentro del icono (NFR-14):** dibujar los números a 22 px con una fuente de mapa de bits propia, o con tiny-skia y una fuente incrustada. Si no se lee bien, se usa un icono por tramos con el porcentaje en el tooltip. Se decide en la construcción, con capturas.
- **ksni y el menú de la bandeja en Cinnamon:** hay que confirmar pronto (hito 2) que `xapp-sn-watcher` muestra bien el menú con la lista de perfiles.
- **gtk4-rs con GTK 4.14:** hay que fijar las versiones de los crates con la característica `v4_14` y comprobar que compilan con el `libgtk-4-dev` de Mint 22.3.
- **Avisos de voz:** no se sabe si se conservan al apagar. No cambia la arquitectura, porque el perfil activo se reaplica entero al reconectar.
- **Wayland:** fuera de alcance. StatusNotifierItem y la detección funcionan en Cinnamon sobre X11, que es la plataforma soportada (NFR-12).
