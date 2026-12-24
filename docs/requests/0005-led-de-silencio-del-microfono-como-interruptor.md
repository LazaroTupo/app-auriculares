<!-- status: approved 2026-12-23 · seal f33f717417cc -->
# Request 0005 · LED de silencio del micrófono como interruptor

An intake request records something that comes into the project: what was asked and what was decided. The analysis goes to the BRD and the features. Once decided, it is final: if later something has to be removed or changed, that is a new request.

- Date: 2026-12-23
- Requested by: yo, el usuario y autor, al probar US-11 con los G522
- Channel: conversación con Claude Code del 2026-12-23
- Type: fix
- Decision: accepted
- Ships in: 1.0.0

## What was asked
1. "El brillo del LED de muteado de nivel 1, 2 y 3 no se ve la diferencia, pero sí se apaga o enciende."

## Why it is decided this way
Los G522 solo encienden o apagan el LED de silencio; no tienen niveles de brillo. El código de headsetcontrol 4.4.0 para estos auriculares, leído solo para conocer el dispositivo, convierte cualquier valor de 1 a 3 en "encendido" e informa de un brillo máximo de 1. El rango 0–3 del BRD y de FR-23 venía de la opción general de headsetcontrol (`--microphone-mute-led-brightness <0-3>`), no de lo que admiten los G522.

Una escala de 0 a 3 da a entender niveles que no existen, así que se propone:
- **En la ventana:** un interruptor "LED de silencio del micrófono" en lugar de la escala, en la sección Micrófono.
- **A headsetcontrol** se envía 0 (apagado) o 1 (encendido).
- **Al cargar lo guardado,** un valor de 2 o 3 de una versión anterior cuenta como encendido.

## Impact

| Item | Decision | Affects | Version |
|---|---|---|---|
| 1 | accepted | BRD: alcance 9 ("LED de silencio del micrófono encendido o apagado"). FT-03: FR-23 y la historia US-11 (el escenario envía el LED encendido). `docs/architecture.md`: qué guarda un perfil. `docs/ui/style-guide.md`: interruptor en lugar de escala. `AGENTS.md` y `README.md`. El código: el control de la ventana y la carga de lo guardado | ninguna: entra en la 1.0.0 |
