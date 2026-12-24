<!-- status: approved 2026-12-24 · seal d487965eaccb -->
# FT-07 · Idioma de la interfaz

Epic: EP-01 · Serves: BR-08 · Priority: Must · Version: 1.0.0

## What and why
Una opción en la ventana para elegir el idioma de toda la interfaz: español o inglés. Al elegirlo cambian al momento la ventana y sus diálogos, el menú de la bandeja y su texto de ayuda, los textos de ayuda y los nombres accesibles de los controles, y los avisos del escritorio; y se recuerda entre sesiones. Sirve para usar la aplicación en cualquiera de los dos idiomas (request 0007).

## Functional requirements
- FR-45: El sistema debe permitir elegir el idioma de la interfaz, español o inglés, en la ventana de ajustes.
- FR-46: El sistema debe mostrar en el idioma elegido todos sus textos: la ventana y sus diálogos, el menú de la bandeja y su texto de ayuda, los textos de ayuda y los nombres accesibles de los controles, y los avisos del escritorio.
- FR-47: El sistema debe aplicar el idioma elegido al momento, sin reiniciar la aplicación.
- FR-48: El sistema debe recordar el idioma elegido entre sesiones.

## Business rules
- RULE-22: Mientras no se elija ningún idioma, la interfaz está en español.
- RULE-23: Los nombres de los presets son los de G HUB ("Default", "Bass Boost", "Gaming", "Gaming - FPS" y "Media") y no se traducen. Los nombres de perfiles y de curvas propias son los que escribe el usuario.
- RULE-24: Los números siguen el idioma elegido: en español, con coma decimal ("+3,5 dB"); en inglés, con punto ("+3.5 dB"). Los textos que pone GTK, como los botones del diálogo de archivos y los de la barra de título, siguen el idioma del sistema.

## User stories
Each user story is built and tested in 1 or 2 days. It has a "Covers:" line with the FRs and NFRs it fulfils, and at least one scenario with Given, When and Then. Every FR above must appear in the "Covers:" line of some story.

### US-23 · Elegir el idioma de la interfaz
As a usuario de los G522, I want elegir si la aplicación está en español o en inglés so that la use en el idioma que prefiera.

Covers: FR-45, FR-46, FR-47, FR-48, NFR-17

```gherkin
Scenario: cambiar a inglés
  Given la interfaz está en español
  When elijo English en la opción de idioma de la ventana
  Then la ventana, el menú de la bandeja y su texto de ayuda se muestran en inglés al momento

Scenario: los avisos siguen el idioma
  Given elegí English como idioma
  When la batería baja del 20 %
  Then el aviso aparece en inglés

Scenario: el idioma se recuerda
  Given elegí English como idioma
  When cierro la aplicación y la vuelvo a abrir
  Then la interfaz sigue en inglés

Scenario: sin idioma elegido
  Given todavía no elegí ningún idioma
  When abro la aplicación
  Then la interfaz está en español

Scenario: los números siguen el idioma
  Given elegí English como idioma
  When una banda del ecualizador está en +3,5 dB
  Then su valor se muestra como "+3.5"
```

## Out of scope
- Otros idiomas: la 1.0 trae solo español e inglés; el catálogo de textos admite añadir más (ADR-0004).
- Traducir los textos de GTK (diálogo de archivos, botones de la barra de título): siguen el idioma del sistema.
- Elegir el idioma desde la bandeja: se elige en la ventana.
