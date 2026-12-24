<!-- status: approved 2026-12-24 · seal f2e81d545943 -->
# Changelog · app-auriculares

All notable changes to this project, newest first. The format follows Keep a Changelog and versions follow SemVer: MAJOR when something breaks, MINOR when something new is added and PATCH when something is fixed.

Possible sections: Added, Changed, Deprecated, Removed, Fixed and Security. Every line cites its request or its feature (for example "(FT-NN)" or "(request NNNN)"); the details live there. A bug you find yourself, or an internal improvement that changes nothing agreed, goes here directly, without a request.

## [Unreleased]

## [1.0.0] - 2026-12-24

Primera versión de G522 Control: una interfaz para Linux Mint 22.3 (Cinnamon) que controla los Logitech G522 LIGHTSPEED con headsetcontrol por debajo.

### Added
- Conexión con headsetcontrol: comprobación al arrancar, con un aviso que explica cómo instalarlo o que la versión no es compatible; los ajustes van solo a los G522, en una sola llamada y confirmados uno a uno; se distingue si los auriculares están conectados, apagados o sin receptor (FT-01, request 0002).
- Batería en la bandeja: icono con el porcentaje dibujado y la señal de carga en tiempo real, menú del icono y avisos del escritorio al bajar del 20 % y del 10 % (FT-02, request 0003).
- Ajustes de los auriculares en una sola ventana: los 5 presets, el ecualizador de 10 bandas con curvas propias, el sidetone en 10 niveles con el nivel leído de los auriculares, el LED de silencio del micrófono como interruptor, el apagado automático, las luces y los avisos de voz, con el estado de cada ajuste y el de los auriculares debajo del título; todo se recuerda entre sesiones (FT-03, request 0005).
- Perfiles: guardar los ajustes con un nombre, cambiar de perfil desde la bandeja en 2 clics o desde la ventana, renombrarlos y borrarlos, y exportarlos e importarlos en JSON (FT-04).
- Reaplicación al reconectar: arranca con la sesión y vuelve a aplicar el perfil activo al arrancar, al encender los auriculares, al salir de suspensión y a mano desde la bandeja; lo que falla se reintenta una vez y, si sigue fallando, se avisa y queda pendiente (FT-05).
- Ecualizador paramétrico: 10 filtros con frecuencia, ganancia y Q sobre una gráfica en la que se arrastran; la vista de 10 bandas o paramétrica la elige el usuario sin cambiar lo que suena (FT-06, requests 0004 y 0006).
- Idioma de la interfaz: español o inglés, a elegir en la ventana, para la ventana, la bandeja, los textos de ayuda y los avisos (FT-07, request 0007).
- Paquete `.deb` que instala la aplicación, su entrada en el menú y el arranque con la sesión, y depende de headsetcontrol del PPA (FT-05).
