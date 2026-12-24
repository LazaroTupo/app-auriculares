<!-- status: approved 2026-12-24 · seal 277a86fca0f5 -->
# Request 0007 · Opción de idioma: español e inglés en la 1.0.0

An intake request records something that comes into the project: what was asked and what was decided. The analysis goes to the BRD and the features. Once decided, it is final: if later something has to be removed or changed, that is a new request.

- Date: 2026-12-24
- Requested by: yo, el usuario y autor, al revisar los resultados de las pruebas de la 1.0.0
- Channel: conversación con Claude Code del 2026-12-24
- Type: feature
- Decision: partially accepted
- Ships in: 1.0.0

## What was asked
1. "En las decisiones tomo tu recomendación." La recomendación era sacar de la 1.0 lo de preparar la interfaz para traducirse (NFR-17, con gettext) y dejarla solo en español.
2. "Lo de la interfaz en español hazlo que sea, cámbiale, en una opción de idioma, para inglés todo y español todo; eso incluye también los textos del tooltip."

## Why it is decided this way
Las pruebas de la 1.0.0 dieron NFR-17 como fallido: ningún texto pasaba por gettext. El punto 1 proponía dejar la interfaz solo en español, pero antes de aprobarlo el usuario pidió lo contrario: poder elegir el idioma. El punto 2 sustituye al 1.

Por eso se decide:
- **Una opción de idioma en la ventana**, español o inglés, que cambia al momento todos los textos de la aplicación: la ventana y sus diálogos, el menú de la bandeja y su texto de ayuda, los textos de ayuda y los nombres accesibles de los controles, y los avisos. Se recuerda entre sesiones, y sin elegir nada la interfaz está en español (FT-07, nueva).
- **Los textos van en un catálogo propio** en lugar de gettext, porque el idioma se cambia con la aplicación en marcha y solo hay dos (ADR-0004). NFR-17 pasa a pedir los dos idiomas, y se mide con una prueba que recorre el catálogo.
- **Quedan fuera** los textos que pone GTK, como los botones del diálogo de archivos, que siguen el idioma del sistema, y los nombres de los presets, que son los de G HUB.

**Esfuerzo:** unas 6 a 8 horas: pasar las unas 170 cadenas al catálogo con su traducción, la opción en la ventana, volver a pintar la ventana y la bandeja al cambiar, y las pruebas.

## Impact

| Item | Decision | Affects | Version |
|---|---|---|---|
| 1 | rejected: lo sustituye el punto 2 | — | — |
| 2 | accepted | BRD (BR-08 nueva y el alcance), FT-07 nueva (FR-45 a FR-48, RULE-22 a RULE-24, US-23), NFR-17 (los dos idiomas), ADR-0004 nuevo, `docs/ui/style-guide.md` (sección "Aplicación" con el idioma, y los textos en los dos idiomas), `docs/architecture.md` (`estado.json` guarda el idioma) y `docs/test-strategy.md` (cómo se miden NFR-17 y US-23) | ninguna: entra en la 1.0.0 |
