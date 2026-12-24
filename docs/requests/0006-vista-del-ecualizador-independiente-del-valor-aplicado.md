<!-- status: approved 2026-12-24 · seal 45147e6b1daa -->
# Request 0006 · Vista del ecualizador independiente del valor aplicado

An intake request records something that comes into the project: what was asked and what was decided. The analysis goes to the BRD and the features. Once decided, it is final: if later something has to be removed or changed, that is a new request.

- Date: 2026-12-23
- Requested by: yo, el usuario y autor, al probar FT-06 con los G522
- Channel: conversación con Claude Code del 2026-12-23
- Type: improvement
- Decision: accepted
- Ships in: 1.0.0

## What was asked
1. "Si le doy a cualquiera de los presets cuando estoy en la vista de paramétrico, la vista me regresa a la interfaz de 10 bandas." Se pide que, al elegir un preset en la vista paramétrica, las curvas cambien allí mismo, sin pasar a la vista de 10 bandas, "porque es la misma configuración para todo".

## Why it is decided this way
Hasta ahora la vista la decidía el valor aplicado: un preset o una curva se veían en 10 bandas, y un paramétrico en la gráfica. Los G522 tienen un único ecualizador (RULE-10), así que cualquier valor se puede mostrar en las dos vistas:

| Lo aplicado | Vista de 10 bandas | Vista paramétrica |
|---|---|---|
| Un preset | Sus 10 ganancias, aproximadas | Sus filtros exactos de G HUB |
| Una curva de 10 bandas | La curva | Los mismos 10 filtros, con Q 0,7 (los G522 lo redondean a 22/32, el Q de las bandas) |
| Un paramétrico propio | No cabe en 10 bandas fijas | Sus filtros |

Por eso se decide:
- **La vista la elige el usuario** y se recuerda entre sesiones. Cambiar de vista no envía nada a los auriculares (RULE-19).
- **En la vista paramétrica, elegir un preset** lo aplica con `-p`, como siempre, y muestra sus filtros exactos sin salir de la vista (RULE-21). Retocar un filtro lo convierte en un ajuste paramétrico propio.
- **Volver a 10 bandas con un paramétrico propio aplicado** aplica el último valor de 10 bandas, o la curva plana si no lo hay (RULE-20, ahora solo en ese caso). Con un preset o una curva aplicados, solo cambia la vista.
- **Elegir una curva propia paramétrica** estando en la vista de 10 bandas pasa a la vista paramétrica, porque no se puede mostrar de otra forma.

**Los filtros exactos de los presets** son datos de los G522: los valores de G HUB que documenta el código de headsetcontrol 4.4.0. Se copian solo esos números (frecuencia, ganancia y Q de cada filtro), sin nada de su código, que es GPL-3.0. En la vista paramétrica los presets se ven exactos; en la de 10 bandas son una aproximación, porque algunos presets de G HUB usan otras frecuencias. Por ejemplo, Gaming - FPS tiene un filtro en 1250 Hz con Q 2.

**Esfuerzo:** unas 2 o 3 horas.

## Impact

| Item | Decision | Affects | Version |
|---|---|---|---|
| 1 | accepted | FT-06: FR-43 (cambiar de vista), RULE-19 y RULE-20 reescritas, RULE-21 nueva; en US-21, el escenario de pasar a paramétrico (no se envía nada) y el de volver a 10 bandas (con un paramétrico propio), y un escenario nuevo, "elegir un preset en la vista paramétrica". `docs/ui/style-guide.md`: el selector de modo pasa a ser de vista. El código: la vista en el estado y en `estado.json`, los filtros exactos de los presets y la ventana | ninguna: entra en la 1.0.0 |
