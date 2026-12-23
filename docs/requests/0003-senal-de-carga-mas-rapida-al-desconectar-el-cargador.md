<!-- status: draft -->
# Request 0003 · Señal de carga más rápida al desconectar el cargador

An intake request records something that comes into the project: what was asked and what was decided. The analysis goes to the BRD and the features. Once decided, it is final: if later something has to be removed or changed, that is a new request.

- Date: 2026-12-23
- Requested by: yo, el usuario y autor, al probar US-06 con los G522
- Channel: conversación con Claude Code del 2026-12-23
- Type: improvement
- Decision: pending
- Ships in: 1.0.0

## What was asked
1. "De que desconecto y sigue verde y diciendo «cargando», no me parece." Al quitar el cargador, el icono sigue en verde y el tooltip dice "cargando" hasta 2 minutos, como marca RULE-18.

## Why it is decided this way
RULE-18 eligió 2 minutos para que el icono no parpadease, porque mientras cargan headsetcontrol alterna `BATTERY_CHARGING` y `BATTERY_AVAILABLE`. Medido en los registros de la prueba del 2026-12-23 (`tests/fixtures/headsetcontrol/medicion-2026-12-23/`), esas rachas de "sin cargar" duran como mucho **8,7 s** entre dos lecturas de carga. La única racha más larga, de 33 s, fue un apagado y encendido, no un parpadeo.

Se propone una ventana de **15 s**: evita el parpadeo con margen, y al desconectar el cargador el icono deja de indicar la carga en 15 s como mucho.

El usuario preguntó si se puede bajar más y si es un límite del servicio. No es un límite de la aplicación, sino de lo que informan los auriculares: mientras cargan dicen "sin cargar" a ratos (hasta 8,7 s medidos), y headsetcontrol solo transmite eso. Para los G522 no informa voltaje ni tiempo hasta la carga completa, así que no hay otra señal que distinga un corte real de un parpadeo. Cualquier ventana por encima de 8,7 s evita el parpadeo: **10 s** es el mínimo razonable, con menos margen.

Pendiente de la decisión del usuario: 15 s o 10 s.

## Impact

| Item | Decision | Affects | Version |
|---|---|---|---|
| 1 | pending | FT-02: RULE-18 pasa de 2 minutos a 15 s. `docs/architecture.md`: el apartado de batería. El código: `VENTANA_DE_CARGA` en `crates/g522-core/src/battery.rs` | ninguna: entra en la 1.0.0 |
