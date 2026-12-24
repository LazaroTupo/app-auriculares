<!-- status: draft -->
# Request 0007 · Interfaz solo en español en la 1.0.0

An intake request records something that comes into the project: what was asked and what was decided. The analysis goes to the BRD and the features. Once decided, it is final: if later something has to be removed or changed, that is a new request.

- Date: 2026-12-24
- Requested by: yo, el usuario y autor, al revisar los resultados de las pruebas de la 1.0.0
- Channel: conversación con Claude Code del 2026-12-24
- Type: technical change
- Decision: accepted
- Ships in: 1.0.0

## What was asked
1. "En las decisiones tomo tu recomendación." La recomendación era sacar de la 1.0 lo de preparar la interfaz para traducirse (NFR-17, con gettext), porque la aplicación es para mí y está en español.

## Why it is decided this way
Las pruebas de la 1.0.0 (`docs/test-results.md`) dan NFR-17 como fallido: ningún texto pasa por gettext, y las unas 169 cadenas de la interfaz están escritas en español en el código. Prepararlas para traducirse lleva unas horas y no aporta nada mientras el único usuario hable español.

Por eso se decide:
- **En la 1.0, la interfaz está en español.** NFR-17 conserva su número, con un umbral que se puede medir: el 100 % de los textos propios visibles (ventana, menús de la bandeja y avisos) en español. Los textos que pone GTK, como los botones del diálogo de archivos o de la barra de título, siguen el idioma del sistema.
- **Preparar la interfaz para traducirse (gettext) queda para una versión posterior**, cuando haga falta otro idioma.

## Impact

| Item | Decision | Affects | Version |
|---|---|---|---|
| 1 | accepted | BRD (alcance: la interfaz en español, y las traducciones fuera de la 1.0), NFR-17 (requisito, umbral y cómo se mide), `docs/test-strategy.md` (cómo se mide NFR-17) y `docs/test-results.md` (resultado de NFR-17) | ninguna: entra en la 1.0.0 |
