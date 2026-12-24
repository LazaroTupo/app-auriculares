<!-- status: approved 2026-12-23 · seal 62f0077383c3 -->
# Request 0004 · Ecualizador paramétrico en la 1.0

An intake request records something that comes into the project: what was asked and what was decided. The analysis goes to the BRD and the features. Once decided, it is final: if later something has to be removed or changed, that is a new request.

- Date: 2026-12-23
- Requested by: yo, el usuario y autor, al revisar la maqueta de la ventana de ajustes
- Channel: conversación con Claude Code del 2026-12-23
- Type: feature
- Decision: accepted
- Ships in: 1.0.0

## What was asked
1. "Me gusta la maqueta que vi, pero agreguemos el ecualizador paramétrico de una vez, para tenerlo, lo que hagas lo apruebo." El BRD lo dejaba fuera de la 1.0, como candidato para la 1.1.

## Why it is decided this way
El paramétrico se dejó para la 1.1 solo por plazo (5 h a la semana). Al revisarlo resulta más barato de lo que parecía, porque **no es otro ecualizador**: en los G522, el de 10 bandas y el paramétrico escriben lo mismo.

**Lo que sabemos del dispositivo:**
- El ecualizador de los auriculares son 10 filtros de tipo *peaking*. Cada filtro tiene frecuencia, ganancia y Q (el ancho). Datos sacados del código de headsetcontrol 4.4.0, leído solo para conocer el dispositivo:
  - frecuencia de 20 a 20 000 Hz, en Hz enteros;
  - ganancia de −6 a +6 dB, en pasos de 0,05;
  - Q de 0,031 a 7,969, en pasos de 1/32.
- El de 10 bandas es el mismo ecualizador con las frecuencias del preset Default (de 20 Hz a 20 kHz) y un Q fijo de 0,688 (22/32). Aplicar uno sustituye al otro, igual que pasa con los presets.
- headsetcontrol lo controla con `--parametric-equalizer FREQ,GAIN,Q,TYPE;...`. El único tipo es `peaking`. Los filtros que no se envían quedan como en el preset Default.
- Su salida JSON no informa de los límites del paramétrico, así que la aplicación los lleva como constantes del dispositivo.

**Prueba del 2026-12-23 con los G522 reales.** Las muestras están en `tests/fixtures/headsetcontrol/g522-parametrico-*.json`:
- Con un filtro plano (1 kHz, 0 dB, Q 0,688), la acción devuelve `success`.
- Con +7 dB, devuelve `failure` y "Invalid parameter", sin escribir nada.
- En los dos casos el código de salida es 0. Cuenta el `status` de cada acción, como en el resto de ajustes.
- El simulador lo acepta en el modo 0 (`simulador-parametrico.json`) y falla en el modo 1 con un error HID. Las pruebas usarán el modo 0.

**Cómo se integra en la ventana.** Es la opción A de los bocetos, con el ecualizador en dos modos:
- **Un único ecualizador activo:** un preset, una curva de 10 bandas o un ajuste paramétrico, propios o hechos a mano (RULE-10, ampliada).
- **Pasar a paramétrico no cambia el sonido:** se parte de las 10 bandas que se ven, con sus frecuencias, sus ganancias y Q 0,7. Ese 0,7 el dispositivo lo redondea a 22/32, el mismo Q que usa el de 10 bandas (RULE-19).
- **Volver a 10 bandas recupera la última curva de 10 bandas,** o la plana si no hubo ninguna (RULE-20).
- **Cada filtro se ajusta de dos formas:** arrastrando su punto en una gráfica de la curva resultante (la frecuencia en horizontal y la ganancia en vertical), o con los campos de frecuencia, ganancia y Q del filtro elegido. Como en el resto de controles, se envía al soltar (RULE-06).
- **Pasos de la interfaz:** la ganancia va en pasos de 0,5 dB, como en el de 10 bandas. El Q va de 0,1 a 7,9 en pasos de 0,1; el dispositivo lo redondea a 1/32, con un error menor de 0,016, que no se oye.
- **La gráfica** dibuja la forma aproximada de la curva con la fórmula estándar del filtro *peaking*. Es una referencia visual, no una medida.
- **Curvas propias:** pueden ser de 10 bandas o paramétricas. Los perfiles guardan la que esté activa.

**Esfuerzo:** unas 6 h más sobre las 16 h de BR-02, por la gráfica, el modo paramétrico y sus pruebas. Son más o menos 1 semana más a 5 h por semana. La viabilidad (`docs/feasibility.md`) conserva la estimación de la fase 1, y el coste de este cambio queda registrado aquí.

El usuario aprobó de antemano lo que se propusiera: "lo que hagas lo apruebo".

## Impact

| Item | Decision | Affects | Version |
|---|---|---|---|
| 1 | accepted | BRD: objetivo 5, alcance 4, la lista de funciones de la 1.0, fuera de alcance, el riesgo de plazo y el criterio de éxito 4 (de 8 a 9 funciones). FT-06 nueva (FR-42 a FR-44, RULE-19, RULE-20, US-21 y US-22), porque FT-03 ya tenía 5 historias. FT-03: qué y por qué, FR-16 (curvas propias también paramétricas), RULE-10 (un único ecualizador activo) y fuera de alcance. FT-04: RULE-14 (qué guarda un perfil). `docs/architecture.md`: qué guarda un perfil y el componente del ecualizador. `README.md` y `AGENTS.md`. Maqueta y mockups de la ventana | ninguna: entra en la 1.0.0 |
