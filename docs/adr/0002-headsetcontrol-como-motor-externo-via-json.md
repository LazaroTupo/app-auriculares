<!-- status: approved 2026-12-23 · seal a44208c58dd4 -->
# ADR-0002 · headsetcontrol como motor externo vía JSON

- Date: 2026-12-22
- Origin: conversación de arranque del proyecto (2026-12-22), donde se decidió no hacer un fork

## Context
La aplicación tiene que hablar con los G522 LIGHTSPEED por HID. headsetcontrol 4.4.0, ya instalado desde el PPA, soporta este modelo: sidetone, batería, luces, apagado automático, avisos de voz, presets y curva del ecualizador, ecualizador paramétrico y brillo del LED del micrófono. Su salida `-o json` (api_version 1.10) describe el dispositivo y sus capacidades. Se quería que la licencia del proyecto fuera propia y que el soporte de los auriculares mejorara solo con las actualizaciones de apt.

## Options considered
- **Llamar a headsetcontrol como proceso aparte y leer `-o json`.** A favor: no se copia ni se enlaza su código (GPL-3.0), así que la licencia puede ser propia, y las correcciones llegan con apt. En contra: se depende de sus opciones y del formato del JSON, y cada orden arranca un proceso.
- **Fork de headsetcontrol con la interfaz dentro.** A favor: control total del código. En contra: obliga a GPL-3.0 y a mantener el fork al día.
- **Hablar HID directamente**, reimplementando el protocolo de Logitech. A favor: sin dependencias externas. En contra: hay que descubrir y mantener un protocolo que headsetcontrol ya resuelve.

## Decision
G522 Control usa el headsetcontrol instalado desde el PPA como proceso aparte, siempre con `-o json`, y nunca copia ni enlaza su código.

## Consequences
- **Licencia:** el proyecto puede ser MIT. Comunicarse con otro programa por la línea de órdenes no lo convierte en obra derivada, según la interpretación habitual de la FSF.
- **Compatibilidad:** al arrancar se comprueba que headsetcontrol existe y que su `api_version` es la esperada, y si no, se avisa. Todas las llamadas pasan por un único módulo, para adaptarse rápido a un cambio de formato.
- **Instalación:** el `.deb` depende del paquete headsetcontrol, así que el PPA tiene que estar añadido. El README lo explicará.
- **Rendimiento:** cada orden es un proceso. headsetcontrol acepta varias opciones en una llamada (`-s 64 -l 1`), lo que ayuda al objetivo de reaplicar en 5 s o menos. Que funcione con todas las opciones juntas se comprueba en la viabilidad.
- **Límites:** lo que headsetcontrol no soporte para los G522 (color RGB, volumen, Blue VO!CE) no se puede hacer hasta que lo añadan en headsetcontrol.
