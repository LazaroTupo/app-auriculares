<!-- status: approved 2026-12-24 · seal f3125ce09537 -->
# Style guide · app-auriculares

The look every screen follows: the palette, the type, the shapes and the spacing. It changes rarely, so it is approved on its own and changing a screen does not reopen it. With a client, the client approves it with `quoralfw approve docs/ui/style-guide.md --by "<name>"`. When a design skill (Hallmark, Taste) proposes a direction and you confirm it, its values come here and its mockups go to `mockups/`; the skill's own folder stays out of git.

## Direction
G522 Control parece una aplicación más de Linux Mint: GTK 4 sin libadwaita, con el tema del escritorio (Mint-Y en cualquiera de sus variantes, clara u oscura) y sin CSS propio (NFR-15). La ventana es la **opción A** de los bocetos del 2026-12-23, elegida por el usuario tras probar una maqueta interactiva:
- una sola página, con todo a la vista;
- los perfiles en un menú en la esquina de la barra de título;
- el ecualizador en dos modos, 10 bandas y paramétrico (FT-06).

Nunca debe parecerse a G HUB ni a una aplicación "gamer" con tema oscuro propio, neones o colores RGB. Tampoco debe romperse con un tema claro.

Mockups, a 720 px de ancho, que es el ancho por defecto de la ventana:
- `mockups/ventana-10-bandas-720.png`: la ventana con el ecualizador de 10 bandas;
- `mockups/ventana-parametrico-720.png`: la ventana con el ecualizador paramétrico;
- `mockups/menu-de-perfiles.png`: el menú de perfiles abierto.

## Palette
Los colores son los del tema. La aplicación solo usa colores propios en el icono de la bandeja (ADR-0003). Los valores de la columna "Dark" son de referencia, medidos en Mint-Y-Dark-Aqua, que es el tema del equipo de desarrollo. Nunca se escriben en el código: en la ventana se usa siempre el color del tema.

| Role | Light | Dark | Used for |
|---|---|---|---|
| Fondo de la ventana | del tema | del tema (`#2E2E33`) | Ventana; relleno de los puntos no elegidos de la gráfica |
| Barra de título | del tema | del tema (`#222226`) | HeaderBar |
| Texto | del tema | del tema | Etiquetas y valores. En la gráfica: rótulos al 60 %, rejilla al 12 %, línea de 0 dB al 35 %, y la campana del filtro elegido con relleno al 10 % y línea discontinua al 55 % de opacidad |
| Texto tenue | clase `dim-label` | clase `dim-label` | Estado de cada ajuste, subtítulo de estado, notas y valores de las bandas |
| Acento | `theme_selected_bg_color` | `theme_selected_bg_color` (`#1F9EDE`) | Escalas, interruptores y botón de modo activo, que dibuja GTK. En la gráfica: curva, borde de los puntos y relleno del punto elegido, más el relleno bajo la curva al 18 % |
| Icono: fondo | `rgba(33,33,33,0.55)` | igual | Icono de la bandeja con los auriculares encendidos (ADR-0003) |
| Icono: cargando | `rgba(41,143,66,0.55)` | igual | Fondo del icono mientras cargan (RULE-18) |
| Icono: tinta | blanco | igual | Auriculares y porcentaje; gris al 72 % sin conexión |

El contraste del texto lo garantiza el tema. Los únicos textos sobre colores propios son los del icono: blanco sobre gris o verde translucidos, revisados a 22 y 32 px en ADR-0003.

## Typography
La fuente es la del escritorio, que Cinnamon fija en la configuración de GTK (en este equipo, Ubuntu). La aplicación no carga fuentes propias.

| Use | Typeface | Weight | Size |
|---|---|---|---|
| Título de la ventana | la del sistema | negrita | la de GTK para HeaderBar |
| Subtítulo de estado ("Conectados · 47 %") | la del sistema | normal, `dim-label` | la de GTK |
| Títulos de sección (Ecualizador, Micrófono…) | la del sistema | negrita (`<b>`) | la de GTK |
| Etiquetas, controles y estados | la del sistema | normal | la de GTK |
| Rótulos de la gráfica (dB y Hz) | la del sistema, con Pango | normal | 10 px |
| Número de cada filtro en la gráfica | la del sistema, con Pango | normal | 9,5 px |
| Porcentaje del icono de la bandeja | la del panel | negrita | 62 % del alto del icono (ADR-0003) |

## Shapes
- **Controles:** los del tema, sin radios, bordes ni sombras propios. El selector de modo son dos `ToggleButton` agrupados con la clase `linked`.
- **Gráfica del paramétrico:** sin marco propio.
  - Curva de 2 px: el resultado de los 10 filtros juntos, que es lo que suena.
  - Debajo, la campana del filtro elegido: línea discontinua de 1,5 px (trazos de 4 px y huecos de 3 px) y relleno tenue, en el color del texto para no confundirla con la curva. Enseña qué parte de la curva es de ese filtro y qué parte viene de sus vecinos, porque con una Q baja cada filtro también sube o baja las frecuencias de alrededor.
  - Un punto por filtro: círculo de 8 px de radio con borde de 1,5 px, y su número en el centro. Marca los ajustes del filtro (su frecuencia y su ganancia), no un punto de la curva, así que la curva puede pasar por encima o por debajo de él.
  - El punto elegido va relleno del acento.
- **Foco:** el del tema. En la gráfica, el filtro elegido es el punto relleno, y su frecuencia, ganancia y Q se editan con el teclado en los campos de debajo.
- **Icono de la bandeja:** esquinas con radio del 22 % del alto, sin borde (ADR-0003).

## Spacing and layout
- **Ventana:** 720 px de ancho por defecto, y alto según el contenido (unos 660 px con 10 bandas y 705 px con el paramétrico). Márgenes: 14 px arriba, 18 px abajo y a los lados.
- **Barra de título:** a la izquierda, el menú de perfiles con el nombre del perfil activo. En el centro, "G522 Control" y, debajo, el estado de los auriculares. Sin más botones.
- **Secciones:** van en este orden y separadas por un `Separator`, con 12 px entre secciones y 10 px entre filas:
  1. Ecualizador;
  2. Micrófono: el sidetone (escala de 0 a 9) y el LED de silencio (interruptor: los G522 solo lo encienden o apagan);
  3. Energía, luces y voz;
  4. Aplicación: la fila "Idioma" con un desplegable "Español" | "English", cada idioma escrito en su lengua (FT-07).
- **Fila de ajuste:** la etiqueta a la izquierda, que ocupa el espacio libre; luego el control; y a la derecha una columna de estado de 12 caracteres, alineada a la derecha. Las escalas horizontales miden 200 px, con una marca por nivel y el número del nivel a su derecha (por ejemplo, el sidetone de 0 a 9).
- **Ecualizador:**
  - en la cabecera, el título y el selector de vista ("10 bandas" | "Paramétrico"). Cambiar de vista no cambia lo que suena, salvo al volver a 10 bandas con un ajuste paramétrico propio (request 0006); la vista elegida se recuerda;
  - debajo, la fila "Preset o curva" con su desplegable, "Guardar curva…", un botón de menú con el icono `view-more-symbolic` ("Renombrar curva…" y "Borrar curva", activo solo con una curva propia elegida) y el estado;
  - el desplegable ofrece los 5 presets, las curvas propias ("Curva propia: nombre") y, solo mientras es la activa, "Curva ajustada a mano (sin guardar)". Sin nada aplicado dice "Elige un preset";
  - los nombres se piden en un diálogo propio con el error debajo del campo ("Escribe un nombre.", "Ya hay una curva con ese nombre."); borrar pide confirmación;
  - después, el editor del modo elegido:
    - **10 bandas:** 10 escalas verticales de 150 px, con su valor encima y la frecuencia debajo.
    - **Paramétrico:** gráfica de 190 px de alto, de 20 Hz a 20 kHz en escala logarítmica y de −9 a +9 dB, con líneas en −6, −3, 0, +3 y +6. Debajo, la fila "Filtro [n] · frecuencia Hz · ganancia dB · Q", y una nota tenue: "Arrastra un punto o escribe sus valores. Discontinua: el filtro elegido. Continua: todos juntos."
- **Menú de perfiles:** un `Popover` con tres partes separadas:
  - los perfiles, con el activo marcado por el indicador de radio del tema (no un símbolo de texto) y el icono `window-close-symbolic` para borrar los demás (RULE-12);
  - "Guardar como perfil nuevo…" y "Renombrar perfil…";
  - "Exportar perfiles…" e "Importar perfiles…".

## Icons and images
- **Iconos:** los simbólicos del tema, por ejemplo `window-close-symbolic` para borrar un perfil. `audio-headset` es el icono de la bandeja mientras no hay lectura.
- **Icono de la bandeja:** dibujado con cairo, con unos auriculares minimalistas y el porcentaje, en 22, 32 y 48 px de alto (ADR-0003).
- **Avisos del escritorio:** `battery-caution` el del 20 % y `battery-empty`, urgente, el del 10 %.
- **Imágenes:** no hay.

## Texts
- Español o inglés, según la opción de idioma (FT-07, request 0007). En los dos, mayúscula solo al principio. Las unidades llevan espacio: "47 %", "30 min", "180 Hz". Los decimales llevan coma en español ("+3,5 dB", "Q 1,4") y punto en inglés ("+3.5 dB", "Q 1.4"). Los nombres de los presets son los de G HUB y no se traducen.
- Los botones dicen lo que hacen. Llevan "…" cuando abren un diálogo antes de actuar, como "Guardar curva…" o "Exportar perfiles…".
- **Sin emojis** en ningún texto de la interfaz, por decisión del usuario (2026-12-23). Los estados se distinguen por la palabra; si hace falta un símbolo, es un icono simbólico del tema.
- **Estado de cada ajuste (FR-24):** "Aplicado", "Pendiente" o "Sin aplicar", en tenue. Mientras headsetcontrol responde se ve "Aplicando…", menos de un segundo.
- **Estado de los auriculares en el subtítulo:** "Conectados · 47 %", "Conectados · 47 % · cargando", "Apagados" o "Sin receptor".
