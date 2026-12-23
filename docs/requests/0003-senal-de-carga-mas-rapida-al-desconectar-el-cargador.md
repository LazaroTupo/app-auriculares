<!-- status: approved 2026-12-23 · seal 0c56d330a781 -->
# Request 0003 · Señal de carga más rápida al desconectar el cargador

An intake request records something that comes into the project: what was asked and what was decided. The analysis goes to the BRD and the features. Once decided, it is final: if later something has to be removed or changed, that is a new request.

- Date: 2026-12-23
- Requested by: yo, el usuario y autor, al probar US-06 con los G522
- Channel: conversación con Claude Code del 2026-12-23
- Type: improvement
- Decision: accepted
- Ships in: 1.0.0

## What was asked
1. "De que desconecto y sigue verde y diciendo «cargando», no me parece." Al quitar el cargador, el icono sigue en verde y el tooltip dice "cargando" hasta 2 minutos, como marca RULE-18.

## Why it is decided this way
RULE-18 eligió 2 minutos para que el icono no parpadease, porque mientras cargan headsetcontrol alterna `BATTERY_CHARGING` y `BATTERY_AVAILABLE`. Medido en los registros de la prueba del 2026-12-23 (`tests/fixtures/headsetcontrol/medicion-2026-12-23/`), esas rachas de "sin cargar" duran como mucho **8,7 s** entre dos lecturas de carga. La única racha más larga, de 33 s, fue un apagado y encendido, no un parpadeo.

Se propone una ventana de **15 s**: evita el parpadeo con margen, y al desconectar el cargador el icono deja de indicar la carga en 15 s como mucho.

El usuario preguntó si se puede bajar más y si es un límite del servicio. No es un límite de la aplicación, sino de lo que informan los auriculares: mientras cargan dicen "sin cargar" a ratos (hasta 8,7 s medidos), y headsetcontrol solo transmite eso. Para los G522 no informa voltaje ni tiempo hasta la carga completa, así que no hay otra señal que distinga un corte real de un parpadeo. Cualquier ventana por encima de 8,7 s evita el parpadeo: **10 s** es el mínimo razonable, con menos margen.

**Prueba en crudo del 2026-12-23** (registro: `tests/fixtures/headsetcontrol/medicion-2026-12-23/carga-crudo.tsv`). Se usó headsetcontrol 4.4.0 compilado desde su código oficial, con una sola línea añadida para imprimir los bytes de la respuesta de batería antes de traducirlos. Con el cargador conectado 2 minutos:
- El tercer byte de la respuesta es el estado de carga: 0 (no carga), 1 (cargando), y a veces 2 y 4. headsetcontrol solo traduce 1 y 2 como cargando.
- Al conectar, pasa a 1 en 1,2 s. Al desconectar, pasa a 0 en 1,7 s y se queda en 0 (200 lecturas seguidas).
- Mientras carga, el propio auricular manda lecturas sueltas de 0 (22 de 322) y de 4 (7 de 322), nunca dos seguidas. El parpadeo es del auricular. Que el 4 se traduzca como "sin cargar" podría ser un fallo de headsetcontrol, que se puede reportar a su proyecto.

En esta prueba bastaría con ignorar una lectura suelta. Pero la prueba anterior, con la batería al 19 %, tuvo una racha de 8,7 s, así que **10 s es el mínimo seguro**.

**Decisión del usuario, 2026-12-23: tiempo real, sin ventana.** Vio en su panel una demostración en la que el icono sigue cada lectura, y la prefirió a las ventanas de 10 o 15 s. El icono reacciona a cada señal de carga o no carga, en la siguiente consulta (1,5 s). Acepta a cambio que una lectura suelta de "no cargo" se vea durante esa consulta.

## Impact

| Item | Decision | Affects | Version |
|---|---|---|---|
| 1 | accepted | FT-02: RULE-18 pasa a "carga en tiempo real", y el tercer escenario de US-06 cambia de "la señal de carga no parpadea" a "la señal de carga sigue cada lectura". `docs/architecture.md`: el apartado de batería. El código: desaparece la ventana de carga de `crates/g522-core/src/battery.rs` | ninguna: entra en la 1.0.0 |
