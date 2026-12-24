<!-- status: approved 2026-12-24 · seal 586f21db26b9 -->
# FT-06 · Ecualizador paramétrico

Epic: EP-01 · Serves: BR-02, BR-05 · Priority: Must · Version: 1.0.0

## What and why
Una segunda vista del ecualizador en la ventana de ajustes: 10 filtros en los que se elige la frecuencia, la ganancia y el ancho (Q) de cada uno, sobre una gráfica de la curva resultante. Sirve para corregir el sonido con más precisión que con 10 bandas fijas. En los G522 es el mismo ecualizador que el de 10 bandas, así que se cambia de una vista a otra sin perder lo que suena, y en la paramétrica los presets se ven con sus filtros exactos (requests 0004 y 0006).

## Functional requirements
- FR-42: El sistema debe permitir ajustar el ecualizador paramétrico: 10 filtros de tipo peaking, cada uno con frecuencia entre 20 y 20 000 Hz, ganancia entre −6 y +6 dB en pasos de 0,5 dB, y Q entre 0,1 y 7,9 en pasos de 0,1.
- FR-43: El sistema debe permitir ver y editar el ecualizador en la vista de 10 bandas o en la paramétrica, y cambiar de una a otra.
- FR-44: El sistema debe dibujar la curva que resulta del ecualizador paramétrico, de 20 Hz a 20 kHz, y permitir mover cada filtro arrastrando su punto en ella.

## Business rules
- RULE-19: Cambiar de vista no envía nada a los auriculares. La vista paramétrica muestra los filtros de lo aplicado: los de una curva son sus 10 bandas con Q 0,7, y los de un preset, sus filtros exactos de G HUB. La vista elegida se recuerda entre sesiones (request 0006).
- RULE-20: Al volver a la vista de 10 bandas con un ajuste paramétrico propio aplicado, se aplica el último valor de 10 bandas, o la curva plana si no hubo ninguno. Con un preset o una curva aplicados, solo cambia la vista.
- RULE-21: En la vista paramétrica, elegir un preset lo aplica y muestra sus filtros sin salir de la vista. Elegir una curva propia paramétrica desde la vista de 10 bandas pasa a la vista paramétrica.

El ecualizador sigue teniendo un único valor activo (RULE-10 de FT-03), y lo que se arrastra se envía al soltar (RULE-06).

## User stories
Each user story is built and tested in 1 or 2 days. It has a "Covers:" line with the FRs and NFRs it fulfils, and at least one scenario with Given, When and Then. Every FR above must appear in the "Covers:" line of some story.

### US-21 · Ajustar los filtros del paramétrico
As a usuario de los G522, I want ajustar la frecuencia, la ganancia y el ancho de cada filtro del ecualizador so that corrija el sonido con más precisión que con 10 bandas fijas.

Covers: FR-42, FR-43

```gherkin
Scenario: ajustar un filtro del paramétrico
  Given los G522 están conectados y el ecualizador está en modo paramétrico
  When pongo el filtro 3 en 180 Hz, +4 dB y Q 1,4
  Then headsetcontrol recibe el ecualizador paramétrico con el filtro 3 en 180 Hz, +4 dB y Q 1,4
  And el ecualizador se muestra aplicado

Scenario: pasar a paramétrico sin cambiar el sonido
  Given está aplicada una curva de 10 bandas con +3 dB en la banda de 1 kHz
  When paso el ecualizador a modo paramétrico
  Then los 10 filtros se muestran en las frecuencias de las bandas, con sus ganancias y Q 0,7
  And el filtro 6 se muestra en 1000 Hz, +3 dB y Q 0,7
  And headsetcontrol no recibe nada

Scenario: elegir un preset en la vista paramétrica
  Given los G522 están conectados y el ecualizador está en modo paramétrico
  When elijo el preset Gaming - FPS
  Then headsetcontrol recibe el preset correspondiente
  And el filtro 6 se muestra en 1250 Hz, +3,75 dB y Q 2
  And el ecualizador sigue en modo paramétrico

Scenario: los valores del paramétrico se quedan dentro del rango
  Given el ecualizador está en modo paramétrico
  When intento poner un filtro en 25000 Hz y Q 9
  Then el filtro se queda en 20000 Hz y Q 7,9

Scenario: volver a 10 bandas desde un ajuste paramétrico propio
  Given apliqué la curva propia de 10 bandas Películas y después ajusté un filtro en modo paramétrico
  When vuelvo el ecualizador a 10 bandas
  Then headsetcontrol recibe de nuevo la curva Películas
```

### US-22 · Ver y arrastrar la curva paramétrica
As a usuario de los G522, I want ver la forma de la curva y mover cada filtro arrastrándolo so that entienda qué hago sin pensar en números, y guarde el resultado.

Covers: FR-44, FR-16

```gherkin
Scenario: la curva muestra el efecto de los filtros
  Given el ecualizador paramétrico tiene solo el filtro 3 activo, en 180 Hz, +4 dB y Q 1,4
  When miro la curva
  Then la curva sube +4 dB en 180 Hz
  And se queda a menos de 0,5 dB de cero en 20 Hz y en 20 kHz

Scenario: arrastrar un filtro en la curva
  Given los G522 están conectados y el ecualizador está en modo paramétrico
  When arrastro el punto del filtro 3 hasta 2000 Hz y +2 dB y lo suelto
  Then headsetcontrol recibe el ecualizador paramétrico con el filtro 3 en 2000 Hz y +2 dB

Scenario: guardar un ajuste paramétrico
  Given he ajustado el ecualizador paramétrico a mano
  When lo guardo con el nombre Voz clara
  Then Voz clara aparece en la lista de curvas propias como paramétrica
```

## Out of scope
- Filtros distintos de peaking (shelf, paso alto o paso bajo): los G522 solo admiten peaking.
- Más de 10 filtros: el ecualizador de los G522 tiene 10.
- Presets, curva de 10 bandas y curvas propias de 10 bandas: FT-03.
