<!-- status: draft -->
# ADR-0003 · Dibujar el porcentaje en el icono con una fuente de píxeles propia

- Date: 2026-12-23
- Origin: construcción de US-05. Es una pregunta abierta de `docs/architecture.md` ("Porcentaje dentro del icono")

## Context
El objetivo 3 del BRD pide ver la batería sin abrir nada. La bandeja usa StatusNotifierItem (ksni), que, a diferencia de XApp, no muestra texto junto al icono, así que el porcentaje tiene que ir dibujado dentro. El icono se ve a unos 22 px en el panel de Cinnamon, y NFR-14 exige que los niveles se lean bien a 22 px y a 32 px.

## Options considered
- **Fuente de píxeles propia de 3×5, escalada a número entero.** A favor: sin dependencias, nítida a tamaños pequeños, y se prueba contando píxeles. En contra: aspecto pixelado, y el "100" a 22 px solo cabe a escala 1.
- **tiny-skia con una fuente TrueType incrustada.** A favor: números suavizados y de aspecto más cuidado. En contra: dos dependencias más y un archivo de fuente con su licencia, y a 22 px el suavizado emborrona los trazos finos.
- **Iconos por tramos** (vacío, 25 %, 50 %, 75 %, lleno) con el porcentaje en el tooltip. A favor: es lo habitual en el escritorio. En contra: no cumple el objetivo 3, que pide ver el porcentaje de un vistazo.

## Decision
El porcentaje se dibuja con una fuente de píxeles propia de 3×5, en blanco sobre un cuadrado gris oscuro con las esquinas recortadas. Va a la mayor escala entera que quepa (como mucho el 65 % del alto, con un píxel de aire a los lados), y se ofrece en 22, 32 y 48 px.

## Consequences
- **Legibilidad:** se revisó una vista previa de los niveles 1, 5, 9, 10, 19, 20, 50, 64, 99 y 100 a 22 y 32 px (`cargo test -p g522-control -- --ignored vista_previa`). Todos se leen, aunque el "100" a 22 px es pequeño. Falta la comprobación a mano de NFR-14 en el panel real, con Mint-Y claro y oscuro.
- **Contraste:** el fondo propio garantiza un número blanco legible sobre cualquier panel, a cambio de no seguir el color del tema.
- **Plan B:** si en el panel el "100" no se lee bien, se puede mostrar un icono de "lleno" solo para el 100 %, sin cambiar el resto.
