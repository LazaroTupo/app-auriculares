<!-- status: approved 2026-12-23 · seal 1bee440994fb -->
# ADR-0003 · Dibujar el porcentaje en el icono con cairo

- Date: 2026-12-23
- Origin: construcción de US-05 y US-06. Es una pregunta abierta de `docs/architecture.md` ("Porcentaje dentro del icono"). Revisado el mismo día a petición del usuario, que pidió números más suaves y un icono translúcido y con borde

## Context
El objetivo 3 del BRD pide ver la batería sin abrir nada. La bandeja usa StatusNotifierItem (ksni), que, a diferencia de XApp, no muestra texto junto al icono, así que el porcentaje tiene que ir dibujado dentro. El icono se ve a unos 22 px en el panel de Cinnamon, y NFR-14 exige que los niveles se lean bien a 22 px y a 32 px.

## Options considered
- **Fuente de píxeles propia de 3×5, escalada a número entero.** A favor: sin dependencias, nítida, y se prueba contando píxeles. En contra: aspecto pixelado, y el "100" a 22 px solo cabe a escala 1. Fue la primera versión, y el usuario la vio tosca.
- **cairo con la fuente del sistema.** A favor: cairo ya viene con GTK, así que no añade dependencias; los números salen suavizados; y permite fondo translúcido, esquinas redondeadas y borde. En contra: el resultado depende de la fuente "Sans" del sistema, y las pruebas solo pueden comprobar propiedades (colores, transparencia, bordes libres), no píxeles exactos.
- **tiny-skia con una fuente TrueType incrustada.** A favor: el mismo resultado en cualquier sistema. En contra: dos dependencias más y un archivo de fuente con su licencia.
- **Iconos por tramos** (vacío, 25 %, 50 %, 75 %, lleno) con el porcentaje en el tooltip. En contra: no cumple el objetivo 3.

## Decision
El icono se dibuja con cairo, en 22, 32 y 48 px:
- **Fondo:** un cuadrado redondeado gris muy oscuro y translúcido (55 % de opacidad), sin borde.
- **Número:** en blanco y negrita, con la familia de fuente del escritorio, la misma que usa el texto del panel. Se lee al arrancar de la configuración de GTK, que Cinnamon rellena; en este equipo es Ubuntu. Va centrado, a un 62 % del alto, y se reduce si no cabe en el 80 % del ancho.
- **Cargando:** el fondo pasa a verde translúcido, también al 55 % (FR-10).
- **Desconectados:** una raya gris de extremos redondeados en lugar del número (FR-11).

Ajustes pedidos por el usuario el 2026-12-23: más transparencia, sin borde y la tipografía del panel.

## Consequences
- **Legibilidad:** se revisó una vista previa de los niveles 1, 5, 9, 10, 19, 20, 50, 64, 99 y 100, cargando y desconectado, a 22 y 32 px, sobre fondo claro y oscuro (`cargo test -p g522-control -- --ignored vista_previa`). Todos se leen, incluido el "100" a 22 px. Falta la comprobación a mano de NFR-14 en el panel real.
- **Sin dependencias nuevas:** cairo llega con gtk4. El dibujo se hace en el hilo de la bandeja, con su propia superficie, sin tocar el bucle de GTK.
- **Conversión:** cairo guarda ARGB premultiplicado en el orden de bytes del procesador, y ksni pide ARGB sin premultiplicar en orden de red. Se convierte al dibujar.
- **Si cambia la fuente del sistema,** cambia el aspecto de los números. Las pruebas comprueban que se vean, que no toquen los bordes y los colores del fondo.
