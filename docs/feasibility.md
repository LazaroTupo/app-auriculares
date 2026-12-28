<!-- status: approved 2026-12-27 · seal 81e2a0dfe146 -->
# Feasibility · app-auriculares

Your internal study to decide whether to go ahead. It is not shown to the client: what the client signs is the proposal, which takes the effort and the timeline from here. It is done with the approved BRD, so the estimate is rough; the analysis refines it.

## Estimate
Horas de mi tiempo, trabajando como marca el marco: Claude Code escribe los documentos y el código, y yo decido, reviso y pruebo con los auriculares.

Confirmado el 2026-12-22:
- todo en Rust, que conozco, aunque sin experiencia específica en GTK ni en empaquetado `.deb`;
- dedico 5 h a la semana;
- no tengo máquina virtual, así que montarla entra en las horas del paquete.

Si programara a mano, habría que multiplicar por 1,8 aproximadamente.

| Part of the scope | Estimate | Actual | Notes |
|---|---|---|---|
| Comprobaciones con los auriculares (spike) | 1 h | | Qué se pierde al apagar, y qué devuelve y cuánto tarda headsetcontrol con los auriculares apagados y cargando. El sidetone y el estado de carga ya se resolvieron leyendo el código y el dispositivo. Se hace al empezar la fase 2, antes de fijar los NFR de BR-04 |
| Análisis y diseño de la 1.0 (fases 2 y 3) | 8 h | | Funcionalidades con sus historias, NFR, estrategia de pruebas, arquitectura y bocetos de la bandeja y la ventana |
| Base de la aplicación | 6 h | | Instalar rustup y `libgtk-4-dev`, proyecto cargo, configuración en `~/.config/`, traducción preparada (gettext) y proceso residente con autostart. Coordinar el bucle de GTK con la bandeja y las llamadas a headsetcontrol, que van en hilos aparte |
| BR-01 · Batería en la bandeja y avisos | 9 h | | Icono StatusNotifierItem (ksni) con el porcentaje dibujado dentro, consulta cada 60 s y avisos con notify-rust al 20 % y al 10 %, con rearme |
| BR-02 · Ajustes desde el escritorio | 16 h | | Ventana gtk4-rs con presets, 10 bandas a 0,5 dB, curvas propias, sidetone (10 pasos reales), apagado automático, luces, avisos de voz y LED. La parte más grande: hay que probar cada control en los auriculares |
| BR-03 · Perfiles | 9 h | | Crear, renombrar, borrar y activar perfiles, guardarlos en JSON con serde y cambiarlos desde el menú de la bandeja |
| BR-04 · Reaplicar al reconectar | 8 h | | Detectar la vuelta de los auriculares, aplicar el perfil y lo pendiente en una llamada, confirmar con `actions`, reintentar y avisar. Depende del spike |
| BR-05 · Saber qué está aplicado | 3 h | | Estado de cada ajuste: aplicado, pendiente o sin aplicar. El sidetone se lee del auricular |
| BR-06 · Exportar e importar perfiles | 3 h | | Validar el archivo y rechazar valores fuera de rango |
| BR-07 · Compatibilidad con headsetcontrol | 3 h | | Módulo único de llamadas con `-d 046d:0b18`, comprobación de `api_version` y aviso |
| Paquete `.deb` | 6 h | | cargo-deb con dependencias, entrada de menú, autostart e icono, y prueba en un Mint 22.3 limpio (máquina virtual) |
| Pruebas, integración y publicación (fases 5 y 6) | 6 h | | Pruebas automáticas (`cargo test`) contra el dispositivo simulado (`--test-device`), pasada manual con los auriculares, CHANGELOG |
| Toda la versión 1.0.0, sin repartir por partes | — | 20 h | Horas reales del dueño, unas 20 h en total, anotadas al terminar |
| **Total** | **78 h** | **20 h** | Con un 20 % de margen: 94 h |

Lo que ya está comprobado en este equipo, el 2026-12-22:

- **Velocidad:** cada llamada a headsetcontrol tarda 0,08 s, así que aplicar un perfil completo cabe de sobra en el objetivo de 5 s.
- **Varias opciones por llamada:** una sola llamada acepta varias (`-s 64 -l 1 -i 30 -v 0`) y devuelve en `actions` el resultado de cada ajuste (`status`, `value` y `error_message`). Probado contra el dispositivo simulado.
- **Siempre con `-d`:** si hay más de un dispositivo, headsetcontrol rechaza todas las órdenes ("Multiple devices, specify with -d"). Por eso la aplicación tiene que pasar siempre `-d 046d:0b18`.
- **Batería:** la de los G522 solo ha informado `BATTERY_AVAILABLE` y el nivel, porque no estaban cargando.
- **El sidetone sí se lee** de los G522 (`-s` sin valor): ahora está en 0, es decir, apagado. El auricular solo guarda 10 pasos (0–9), así que la lectura es aproximada: 64 se lee como 56.
- **El preset del ecualizador no se puede leer** ("This headset can't read back equalizer-preset"). Lo demás tampoco: solo la batería y el sidetone.
- **Dispositivo simulado:** `--test-device N` reproduce cada estado: normal (0), batería no disponible con `status: partial` y nivel −1 (1, 4 y 5), cargando con `BATTERY_CHARGING` y `time_to_full_min` (2) y llena (6). Las pruebas automáticas cubrirán esos casos sin los auriculares.
- **Aspecto nativo en Rust:** una ventana GTK 4.14 sin libadwaita coge el tema de Mint (Mint-Y-Dark-Aqua), y Cinnamon muestra iconos StatusNotifierItem gracias a `xapp-sn-watcher`, que está en marcha. Son las dos piezas que Rust necesita para verse nativo.
- **Rust no está instalado todavía** (`cargo` no existe). Se instala con rustup al empezar la construcción.

Leído en el código de headsetcontrol (rama principal, con el commit del 2026-12-22; la 4.4.0 instalada puede diferir en detalles):
- **Auriculares apagados:** con el receptor enchufado y los auriculares apagados, la batería sale `BATTERY_UNAVAILABLE` con nivel −1, el dispositivo `partial` y el error "Headset is powered off or not connected". Es la señal para detectar la reconexión consultando. Pero solo llega después de agotar el tiempo de espera de lectura HID (5 s por defecto, ajustable con `--timeout`).
- **Carga:** el estado de carga se lee del auricular, y los valores 1 y 2 dan `BATTERY_CHARGING`.
- **Luces:** "encender las luces" aplica el aspecto por defecto de G HUB (dos zonas, azul y magenta, brillo 100), no el último que tuvieran.
- **Persistencia:** ni el código ni la documentación dicen si los ajustes sobreviven a un apagado. Sigue pendiente para el spike.

## Timeline
Con 5 h a la semana y sin fecha fija. Hitos, con las horas acumuladas y la semana aproximada:

1. **Spike, análisis y diseño:** 9 h, semana 2 (principios de enero de 2027).
2. **Base, BR-07 y BR-01:** ya se ve la batería en la bandeja, algo útil a diario. 27 h, semana 6 (principios de febrero).
3. **BR-02 y BR-05:** todos los ajustes desde la ventana. 46 h, semana 10 (principios de marzo).
4. **BR-03, BR-04 y BR-06:** perfiles y reaplicación. 66 h, semana 14 (finales de marzo).
5. **`.deb`, pruebas y publicación de la 1.0:** 78 h, semana 16 (mediados de abril).

- **Con el margen del 20 %** (94 h), la 1.0 se publica hacia el 4 de mayo de 2027.
- **Validación:** el criterio de éxito 1 (2 semanas sin usar la terminal) añade dos semanas de uso real, así que el proyecto se da por validado a mediados de mayo de 2027.
- **Vacaciones:** las semanas de Navidad probablemente rindan menos, y el calendario lo absorbe con el margen.

## Delivery risks
- **gtk4-rs y StatusNotifierItem son nuevos para mí**, aunque conozco Rust. gtk-rs es verboso con los callbacks, y la ventana, la bandeja y las consultas a headsetcontrol van en hilos distintos que hay que coordinar. El hito 2 empieza por la bandeja, para enfrentarse pronto a lo desconocido. Si se atasca más de 4 h, se replantea en un ADR.
- **El porcentaje dentro del icono puede leerse mal.** StatusNotifierItem no muestra texto junto al icono, así que el número se dibuja dentro, y a tamaño de panel (unos 22 px) puede no leerse bien. Si pasa, se usa un icono por tramos con el porcentaje en el tooltip, y el objetivo 3 se revisa en el análisis.
- **La reconexión hay que detectarla consultando.** El receptor sigue enchufado cuando los auriculares se apagan, así que el sistema no avisa de nada y hay que preguntar a headsetcontrol cada pocos segundos mientras están desconectados.
  - headsetcontrol ya distingue "apagado" de "encendido", y cada consulta con los auriculares encendidos cuesta 0,08 s.
  - Con ellos apagados, cada consulta espera el tiempo de espera HID (5 s por defecto) antes de responder "apagado", lo que se come casi todo el objetivo de 5 s. Se mitiga bajando `--timeout`.
  - En el spike se mide con los auriculares reales, y se comprueba también que consultar con frecuencia no afecte al audio.
- **No se sabe qué se pierde al apagar.** Si los G522 guardan sus ajustes, BR-04 se reduce mucho (unas 4 h menos). La estimación cubre el peor caso, que es perderlo todo.
- **Las luces no recuerdan el aspecto anterior.** Al encenderlas desde headsetcontrol vuelve el aspecto por defecto de G HUB. No cambia horas, pero conviene explicarlo en la interfaz.
- **Dependencia de terceros:** headsetcontrol lo mantiene un proyecto externo con pocos colaboradores, y llega por un PPA. Si una actualización rompe el formato, la comprobación de `api_version` lo detecta, y se fija la versión con `apt-mark hold` mientras se adapta.
- **Empaquetado `.deb` sin experiencia previa.** cargo-deb lo simplifica, pero para probarlo en limpio hace falta una máquina virtual con Mint 22.3. Su montaje está incluido en las 6 h.
- **Disponibilidad:** 5 h a la semana durante unos 4 meses y medio es el riesgo mayor, por cansancio o abandono. Lo mitigan los hitos, cada uno útil por sí mismo, y que el paramétrico ya está fuera de la 1.0.

## Cost and value
- **Coste:** unas 78 h de mi tiempo (94 h con margen), repartidas en unos 4 meses y medio. Cero euros: todo es software libre.
- **Alternativa barata:** un script de unas pocas líneas que lance headsetcontrol con mis ajustes al iniciar sesión, más un alias para la batería. Costaría unas 3 h y cubriría parte de BR-04, pero no la batería a la vista (BR-01), ni los perfiles (BR-03), ni saber qué está aplicado (BR-05), ni los ajustes sin terminal (BR-02).
- **Valor:**
  - usar los G522 en Linux con mis ajustes siempre aplicados, sin terminal ni Windows;
  - enterarme de la batería antes de que se apaguen: hoy está al 7 % y no hay ningún aviso;
  - aprender gtk4-rs y empaquetado para Linux;
  - una herramienta MIT publicable para otras personas con G522 en Linux.

## Decision
**Seguir (go), con el alcance de la 1.0 tal como está en el BRD.** Técnicamente no hay bloqueos:
- headsetcontrol responde rápido, aplica varios ajustes en una llamada y confirma cada uno;
- distingue cuándo los auriculares están apagados e informa de la carga;
- Rust con gtk4-rs y StatusNotifierItem se integra con Cinnamon, comprobado con el tema y el servicio de la bandeja de este equipo.

Los riesgos que quedan son de plazo, no de viabilidad, y los hitos los reparten.

Condición: el spike de 1 h no hace falta para decidir. Se hace al empezar la fase 2, antes de fijar los NFR de BR-04, y confirma qué devuelve headsetcontrol con los auriculares apagados. Si no hubiera forma fiable de detectar la reconexión, el objetivo de 5 s se revisaría en el análisis.
