<!-- status: approved 2026-12-23 · seal 7417aac71400 -->
# BRD · app-auriculares

What the business needs and why. With a client, the client approves it too (`quoralfw approve docs/brd.md --by "<name>"`). It is a living document: when a request that changes it is approved, it is updated here and the request remains as the record of the change.

## Problem and current situation
Necesito configurar mis auriculares Logitech G522 LIGHTSPEED en Linux Mint 22.3 (Cinnamon), y Logitech no publica G HUB para Linux. Hoy la única vía es headsetcontrol en la terminal:

- Hay que recordar una opción y un rango para cada ajuste (`-s`, `-e`, `-p`, `-i`, `-l`, `-v`…) y escribir la curva del ecualizador como diez números separados por comas.
- No hay perfiles: para volver a una combinación de ajustes hay que reescribir cada orden.
- Los auriculares no dejan leer sus ajustes (`readable_capabilities` vacío), salvo la batería, así que no hay forma de saber qué tienen aplicado ahora mismo.
- Los G522 conservan sus ajustes al apagarse (comprobado el 2026-12-23), pero cambian si los uso con G HUB en Windows, con headsetcontrol en la terminal o en otro equipo. Como no se pueden leer, no sé cuándo ha pasado, y volver a mis ajustes obliga a lanzar otra vez cada orden a mano.
- La batería solo se ve si se consulta a propósito (`headsetcontrol -b`), y a menudo me entero de que está baja cuando los auriculares ya se apagan.

Lo que necesito de verdad no es "un G HUB para Linux", sino ajustar desde el escritorio lo que estos auriculares sí permiten controlar en Linux, y que esos ajustes no se pierdan.

## Stakeholders

| Role | Who | What they care about |
|---|---|---|
| Usuario y autor | Yo | Ajustar mis G522 sin terminal, cambiar de perfil rápido, que los ajustes vuelvan solos al reconectar y ver la batería de un vistazo |
| Usuarios futuros | Otras personas con G522 en Linux, si lo publico | Instalarlo con un paquete y que funcione sin configurar nada ni usar sudo |
| Dependencia externa | Proyecto headsetcontrol (PPA) | Que se use a través de su interfaz pública (la línea de órdenes y `-o json`), sin copiar su código |

## Objectives
1. Cambiar de perfil en 2 clics como máximo, desde el icono de la bandeja.
2. Tras encender los auriculares, sus ajustes vuelven en 5 s o menos, sin tocar nada.
3. Ver la batería en 0 clics: el porcentaje está siempre en el icono de la bandeja.
4. Recibir un aviso cuando la batería baja del 20 % y otro cuando baja del 10 %.
5. Controlar desde la interfaz las 9 funciones de la versión 1.0 (ver alcance), sin abrir la terminal ni una vez.

## Scope: what it WILL do
De más a menos importante, en la versión 1.0:

1. **Batería:** porcentaje y estado de carga siempre visibles en el icono de la bandeja, con avisos del escritorio al bajar del 20 % y del 10 %, una vez por umbral. Se consulta cada 60 s.
2. **Perfiles:** tantos como quiera, con nombre, y cada uno guarda todos los ajustes. Se cambian a mano desde la bandeja o la ventana, y se pueden exportar e importar a un archivo.
3. **Reaplicación automática:** cuando los auriculares vuelven a estar disponibles (al encenderlos, al volver al alcance del receptor, al arrancar el PC o al salir de suspensión), se aplica de nuevo el último perfil activo, incluidos los cambios hechos con los auriculares apagados.
4. **Ecualizador:** los 5 presets de los auriculares, la curva de 10 bandas de −6 a +6 dB en pasos de 0,5 dB, y el ecualizador paramétrico de 10 filtros (frecuencia, ganancia y Q de cada uno). Con curvas propias guardadas con nombre, de 10 bandas o paramétricas.
5. **Sidetone** (cuánto te oyes por el micrófono), de 0 a 128.
6. **Apagado automático** tras 0 a 90 minutos de inactividad (0 = nunca).
7. **Luces** encendidas o apagadas.
8. **Avisos de voz** activados o desactivados.
9. **LED de silencio del micrófono** encendido o apagado (los G522 no tienen niveles de brillo; request 0005).
10. **Siempre a mano:** arranca al iniciar sesión, con icono en la bandeja y menú rápido de perfiles, y una ventana completa para el resto.
11. **Comprobación del motor:** al arrancar verifica que headsetcontrol está instalado y que su `api_version` es la esperada, y si no, avisa con qué hacer.

Las funciones de los puntos 1 y 4 a 9 son las 9 de la 1.0: batería, presets, ecualizador de 10 bandas, ecualizador paramétrico, sidetone, apagado automático, luces, avisos de voz y LED del micrófono.

La interfaz estará en español y en inglés, con una opción para elegir el idioma (request 0007). Si un ajuste se cambia con los auriculares apagados o fuera de alcance, se guarda y se aplica al reconectar.

## Out of scope: what it will NOT do
- **Color RGB de las luces:** los G522 no lo exponen en headsetcontrol; solo se encienden o apagan.
- **Blue VO!CE** ni ningún otro procesado del micrófono: no está soportado.
- **Volumen** de los auriculares y del micrófono: el dispositivo no lo admite en headsetcontrol; el volumen se maneja desde el sistema.
- **Otros modelos de auriculares** en la 1.0: solo los G522, aunque el diseño quedará preparado para crecer.
- **Cambio automático de perfil** según la aplicación que se abra.
- **Historial o gráficas** de batería.
- **Conexión por cable USB-C o por Bluetooth:** solo a través del receptor LIGHTSPEED.
- **Otras distribuciones, escritorios distintos de Cinnamon, Wayland, Windows o macOS.**
- **Flatpak o Snap:** complican llamar al headsetcontrol del sistema.
- **Modificar, copiar o empaquetar headsetcontrol:** se usa el del PPA tal cual, sin fork.
- **Actualizar el firmware** de los auriculares.
- **Otros idiomas** en la 1.0: solo español e inglés (request 0007).

## Business requirements

| ID | Business requirement |
|---|---|
| BR-01 | Conocer en todo momento la batería de los auriculares y enterarse antes de que se agote |
| BR-02 | Ajustar desde el escritorio, sin terminal, todo lo que los G522 permiten controlar en Linux: ecualizador, sidetone, apagado automático, luces, avisos de voz y LED del micrófono |
| BR-03 | Guardar combinaciones de ajustes con nombre (perfiles) y cambiar entre ellas rápidamente |
| BR-04 | Recuperar los ajustes elegidos cada vez que los auriculares se reconectan, sin intervenir |
| BR-05 | Saber qué ajustes tienen aplicados los auriculares (los últimos enviados), aunque el dispositivo no permita leerlos |
| BR-06 | Llevar los perfiles a otro equipo o guardar una copia de ellos |
| BR-07 | Recibir las mejoras de headsetcontrol con las actualizaciones del sistema y enterarse si una actualización deja de ser compatible |
| BR-08 | Usar la aplicación en español o en inglés, a elección del usuario (request 0007) |

## Assumptions
Comprobado con los G522 el 2026-12-23 (request 0002):

- **Ajustes:** al apagarlos y encenderlos se conservan el ecualizador, las luces y el sidetone.
- **Reconexión:** se detecta a tiempo. Los auriculares responden 4,5 s después de encenderlos, y el apagado se nota en 1,3 s, consultando a headsetcontrol con `--timeout 500`.
- **Carga:** headsetcontrol informa de si la batería se está cargando, aunque mientras carga alterna `BATTERY_CHARGING` y `BATTERY_AVAILABLE` cada minuto aproximadamente.
- **Independencia:** enviar un ajuste no altera los demás. Cambiar el ecualizador no tocó ni las luces ni el sidetone.
- **Sidetone:** se puede leer, en los 10 pasos (0–9) que guarda el auricular.

Siguen sin comprobar, y los confirmo yo:

- Si se conservan los avisos de voz desactivados: el sonido de encendido no cambia.
- Qué pasa con los ajustes si la batería se agota del todo, al desenchufar el receptor o al reiniciar el PC.
- Que la salida `-o json` mantenga su formato mientras `api_version` siga en 1.x.
- Que las reglas udev que instala el PPA (`70-headsets.rules`) permitan usar headsetcontrol sin sudo en cualquier Mint 22.3. En este equipo ya funciona así.

## Constraints
- **Plataforma:** Linux Mint 22.3 con Cinnamon 6.6 sobre X11, y los auriculares conectados por el receptor LIGHTSPEED.
- **Motor:** headsetcontrol 4.4.0 instalado desde el PPA, llamado como proceso aparte y leyendo su salida `-o json` (api_version 1.10). No es un fork ni lleva su código, para que la licencia sea propia y headsetcontrol se siga actualizando con apt.
- **Dispositivo:** no permite leer sus ajustes salvo la batería, así que la aplicación es la fuente de la verdad de lo aplicado.
- **Licencia:** MIT. El repositorio será público.
- **Permisos:** se usa sin privilegios de administrador.
- **Instalación:** paquete `.deb`.
- **Datos:** solo los ajustes y perfiles del usuario, guardados en su equipo. Sin datos personales y sin red.
- **Plazo y dedicación:** sin fecha objetivo, unas 5 horas a la semana.

## Risks
- **Una actualización de headsetcontrol cambia el JSON o las opciones.** La aplicación comprueba `api_version` al arrancar y avisa, y todas las llamadas pasan por un único punto para adaptarlas rápido. Mientras tanto se puede fijar la versión con `apt-mark hold`.
- **La detección de la reconexión depende de consultar a menudo.** Se consulta a headsetcontrol con `--timeout 500`, y así se midieron 4,5 s desde el encendido. Si una versión futura de headsetcontrol cambia esos tiempos, se revisa el objetivo de 5 s.
- **Las consultas periódicas interfieren con el audio o gastan batería.** Se mide antes de publicar (NFR-08) y se ajusta el intervalo.
- **Lo guardado y lo real se desincronizan** (alguien usa headsetcontrol en la terminal, o un botón de los auriculares cambia algo). Al reconectar se impone el perfil activo, y se puede volver a aplicar a mano en cualquier momento.
- **Los cambios en ráfaga saturan el dispositivo** (por ejemplo, al arrastrar un control del ecualizador). Se limita la frecuencia de envío.
- **Con 5 horas a la semana el proyecto se alarga y se abandona.** La 1.0 es pequeña y está priorizada. El ecualizador paramétrico entró después (request 0004) porque usa el mismo ecualizador del dispositivo que el de 10 bandas, y suma unas 6 h.

## Success criteria
1. Durante 2 semanas no uso la terminal para ajustar los auriculares.
2. Tras apagar y encender los auriculares, los ajustes del perfil activo vuelven solos en 5 s o menos.
3. Veo la batería sin abrir ninguna ventana, y recibo el aviso al bajar del 20 % y del 10 %.
4. Las 9 funciones de la 1.0 (batería, presets, ecualizador de 10 bandas, ecualizador paramétrico, sidetone, apagado automático, luces, avisos de voz y LED del micrófono) funcionan desde la interfaz.
