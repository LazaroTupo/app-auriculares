<!-- status: approved 2026-12-23 · seal fd62dff0d27c -->
# FT-03 · Ajustes de los auriculares

Epic: EP-01 · Serves: BR-02, BR-05 · Priority: Must · Version: 1.0.0

## What and why
Una ventana con todo lo que los G522 permiten controlar en Linux: ecualizador (presets, curva de 10 bandas y curvas propias; el paramétrico está en FT-06), sidetone, apagado automático, luces, avisos de voz y LED del micrófono. Junto a cada ajuste se ve si está aplicado. Sirve para ajustar los auriculares sin terminal y saber qué tienen aplicado, aunque no se pueda leer de ellos.

## Functional requirements
- FR-13: El sistema debe ofrecer una ventana con todos los ajustes controlables de los G522.
- FR-14: El sistema debe permitir elegir uno de los 5 presets de ecualizador de los auriculares.
- FR-15: El sistema debe permitir ajustar cada una de las 10 bandas del ecualizador entre −6 y +6 dB, en pasos de 0,5 dB.
- FR-16: El sistema debe permitir guardar la curva actual, de 10 bandas o paramétrica, como curva propia con nombre.
- FR-17: El sistema debe permitir elegir, renombrar y borrar las curvas propias.
- FR-18: El sistema debe permitir ajustar el sidetone en los 10 niveles que guardan los auriculares, de apagado al máximo.
- FR-19: El sistema debe mostrar el nivel de sidetone leído de los auriculares cuando están conectados.
- FR-20: El sistema debe permitir fijar el apagado automático entre 0 y 90 minutos, donde 0 es nunca.
- FR-21: El sistema debe permitir encender o apagar las luces.
- FR-22: El sistema debe permitir activar o desactivar los avisos de voz.
- FR-23: El sistema debe permitir encender o apagar el LED de silencio del micrófono.
- FR-24: El sistema debe mostrar junto a cada ajuste si está aplicado, pendiente o sin aplicar.
- FR-25: El sistema debe conservar los valores elegidos entre sesiones.

## Business rules
- RULE-06: Mientras se arrastra un control no se envía nada a los auriculares: el valor final se envía al soltarlo.
- RULE-07: Junto al control de luces se explica que encenderlas pone el aspecto por defecto de G HUB, no el último que tuvieran.
- RULE-08: Un ajuste cambiado con los auriculares apagados o sin receptor queda pendiente hasta que se aplica con éxito.
- RULE-09: Sin valores guardados, todos los ajustes se muestran sin aplicar, porque los auriculares no permiten leerlos. La excepción es el sidetone, que se lee.
- RULE-10: El ecualizador tiene un único valor activo: un preset de los auriculares, una curva de 10 bandas o un ajuste paramétrico, propios o hechos a mano. Los tres escriben el mismo ecualizador de los auriculares, así que aplicar uno sustituye al anterior.

## User stories

### US-08 · Elegir un preset del ecualizador
As a usuario de los G522, I want elegir uno de los presets del ecualizador en una ventana so that cambie el sonido sin recordar opciones de terminal.

Covers: FR-13, FR-14, NFR-15, NFR-16

```gherkin
Scenario: elegir un preset con los auriculares conectados
  Given los G522 están conectados y la ventana de ajustes está abierta
  When elijo el preset Gaming - FPS
  Then headsetcontrol recibe el preset correspondiente
  And el ecualizador se muestra con Gaming - FPS aplicado
```

### US-09 · Ajustar la curva y guardar curvas propias
As a usuario de los G522, I want ajustar las 10 bandas y guardar la curva con un nombre so that vuelva a ella cuando quiera.

Covers: FR-15, FR-16, FR-17

```gherkin
Scenario: ajustar una banda
  Given los G522 están conectados
  When subo la banda 1 a +3 dB y suelto el control
  Then headsetcontrol recibe la curva con +3 en la primera banda
  And la curva se muestra aplicada

Scenario: los valores van en pasos de 0,5 dB y dentro del rango
  Given la ventana de ajustes está abierta
  When intento llevar una banda por encima de +6 dB
  Then la banda se queda en +6 dB

Scenario: guardar una curva propia
  Given he ajustado una curva a mano
  When la guardo con el nombre Películas
  Then Películas aparece en la lista de curvas propias

Scenario: borrar una curva propia
  Given existe la curva propia Películas
  When la borro
  Then deja de aparecer en la lista de curvas propias
```

### US-10 · Ajustar el sidetone
As a usuario de los G522, I want ajustar cuánto me oigo por el micrófono y ver el nivel real so that hable cómodo sin gritar.

Covers: FR-18, FR-19

```gherkin
Scenario: subir el sidetone
  Given los G522 están conectados con el sidetone apagado
  When elijo el nivel 5 de 9
  Then headsetcontrol recibe el sidetone correspondiente
  And el sidetone se muestra aplicado en el nivel 5

Scenario: mostrar el nivel leído
  Given el sidetone de los G522 está en el nivel 3
  When abro la ventana de ajustes con los auriculares conectados
  Then el sidetone se muestra en el nivel 3, leído de los auriculares
```

### US-11 · Apagado automático, luces, avisos de voz y LED
As a usuario de los G522, I want ajustar el apagado automático, las luces, los avisos de voz y el LED del micrófono so that los auriculares se comporten como prefiero.

Covers: FR-20, FR-21, FR-22, FR-23

```gherkin
Scenario: apagado automático a los 30 minutos
  Given los G522 están conectados
  When fijo el apagado automático en 30 minutos
  Then headsetcontrol recibe un tiempo de inactividad de 30
  And el ajuste se muestra aplicado

Scenario: apagar las luces
  Given los G522 están conectados
  When apago las luces
  Then headsetcontrol recibe la orden de luces apagadas
  And el ajuste se muestra aplicado

Scenario: desactivar los avisos de voz y encender el LED
  Given los G522 están conectados
  When desactivo los avisos de voz y enciendo el LED de silencio del micrófono
  Then headsetcontrol recibe los dos ajustes
  And los dos se muestran aplicados
```

### US-12 · Ver qué está aplicado
As a usuario de los G522, I want ver junto a cada ajuste si está aplicado, pendiente o sin aplicar so that sepa qué tienen mis auriculares aunque no se pueda leer de ellos.

Covers: FR-24, FR-25, NFR-10

```gherkin
Scenario: cambio con los auriculares apagados
  Given los G522 están apagados
  When apago las luces
  Then el ajuste de luces se muestra pendiente

Scenario: primer arranque sin valores guardados
  Given es la primera vez que se abre la aplicación
  When abro la ventana de ajustes
  Then todos los ajustes salvo el sidetone se muestran sin aplicar

Scenario: los valores se conservan
  Given apliqué el preset Media y el apagado automático en 30 minutos
  When cierro la aplicación y la vuelvo a abrir
  Then la ventana muestra el preset Media y el apagado automático en 30 minutos
```

## Out of scope
- Ecualizador paramétrico: FT-06.
- Color RGB, Blue VO!CE y volumen: los G522 no los exponen en headsetcontrol.
- Perfiles con nombre que agrupan todos los ajustes: FT-04.
- Volver a aplicar los ajustes al reconectar: FT-05.
