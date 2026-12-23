<!-- status: approved 2026-12-23 · seal 845c539f21a3 -->
# Request 0002 · Ajustes tras la prueba con los G522

An intake request records something that comes into the project: what was asked and what was decided. The analysis goes to the BRD and the features. Once decided, it is final: if later something has to be removed or changed, that is a new request.

- Date: 2026-12-23
- Requested by: yo, el usuario y autor, tras la prueba (spike) con los G522
- Channel: conversación con Claude Code del 2026-12-23. Los registros de la prueba están en `tests/fixtures/headsetcontrol/medicion-2026-12-23/`
- Type: improvement
- Decision: accepted
- Ships in: 1.0.0

## What was asked
1. Corregir en el BRD el supuesto de que los ajustes se pierden al apagar los auriculares, y la parte del problema y del proceso de reconexión que se apoyaba en él.
2. Mantener la reaplicación al reconectar (FT-05) tal como está, como red de seguridad frente a cambios hechos fuera de la aplicación.
3. En FT-01, dar los auriculares por conectados en cuanto headsetcontrol devuelve la batería, aunque el estado general sea `partial`.
4. En FT-02, que el icono no parpadee entre "cargando" y "sin cargar", y que los avisos de batería baja no se repitan por el baile del nivel.
5. En los NFR, que NFR-02 y NFR-03 dejen de ser provisionales, con lo medido.

## Why it is decided this way
La prueba del 2026-12-23 (tres vueltas de apagado y encendido) dio estos resultados:
- **Ajustes:** el ecualizador, las luces y el sidetone se conservan al apagar los G522. Los avisos de voz no se pudieron comprobar.
- **Tiempos:** los auriculares responden 4,5 s después de encenderlos y el apagado se nota en 1,3 s, consultando con `--timeout 500`.
- **Carga:** mientras cargan, headsetcontrol alterna `BATTERY_CHARGING` y `BATTERY_AVAILABLE` cada minuto aproximadamente, y el nivel oscila varios puntos (19 → 24).
- **Arranque:** justo al encenderse, el estado es `partial`, porque la batería ya responde y el sidetone todavía no.

La reaplicación se mantiene, porque los ajustes sí cambian cuando los auriculares se usan con G HUB en Windows, con headsetcontrol en la terminal o en otro equipo, y la aplicación no puede leerlos. Aplicar cuesta 0,1 s.

Todo entra en la 1.0.0, que todavía no se ha publicado. Las horas de la viabilidad no cambian.

## Impact

| Item | Decision | Affects | Version |
|---|---|---|---|
| 1 | accepted | `docs/brd.md` (problema, supuestos y riesgos) y `docs/processes.md` (cómo se hace hoy la reconexión) | ninguna: entra en la 1.0.0 |
| 2 | accepted | Ninguno: FT-05 no cambia | ninguna |
| 3 | accepted | FT-01: RULE-17 y un escenario en US-03 | ninguna: entra en la 1.0.0 |
| 4 | accepted | FT-02: RULE-04 cambia, RULE-18 nueva y dos escenarios (US-06 y US-07) | ninguna: entra en la 1.0.0 |
| 5 | accepted | NFR-02 y NFR-03 en `docs/requirements/non-functional.md` | ninguna |
