<!-- status: approved 2026-12-23 · seal 89b35f089591 -->
# FT-02 · Batería en la bandeja

Epic: EP-01 · Serves: BR-01 · Priority: Must · Version: 1.0.0

## What and why
Un icono en la bandeja de Cinnamon con el porcentaje de batería de los G522, que indica si se están cargando o están apagados, y avisos del escritorio antes de que se agote. Sirve para ver la batería sin abrir nada y no enterarse de que está baja cuando los auriculares ya se han apagado.

## Functional requirements
- FR-06: El sistema debe mostrar un icono en la bandeja de Cinnamon mientras la aplicación está en marcha.
- FR-07: El sistema debe ofrecer en el menú del icono abrir la ventana principal y salir de la aplicación.
- FR-08: El sistema debe consultar la batería cada 60 s mientras los auriculares están conectados.
- FR-09: El sistema debe mostrar el porcentaje de batería dentro del icono de la bandeja.
- FR-10: El sistema debe indicar en el icono cuando los auriculares se están cargando.
- FR-11: El sistema debe indicar en el icono cuando los auriculares están apagados o sin receptor, en lugar de un porcentaje.
- FR-12: El sistema debe avisar con una notificación del escritorio cuando la batería baja del 20 % y cuando baja del 10 %.

## Business rules
- RULE-04: Cada aviso de batería baja se muestra una sola vez por umbral, y solo se vuelve a armar cuando la batería sube 5 puntos por encima de ese umbral: al 25 % el aviso del 20 %, y al 15 % el del 10 %. El nivel que informan los auriculares oscila varios puntos.
- RULE-05: Mientras los auriculares no están conectados, no se muestra ningún porcentaje, ni siquiera el último conocido.
- RULE-18: El icono muestra la carga en tiempo real, tal como la informa cada lectura, sin ventana ni retardo (request 0003). Mientras cargan, los auriculares mandan a ratos una lectura suelta de "no cargo", y el icono lo refleja durante esa consulta; el usuario lo prefiere a esperar.

## User stories

### US-04 · Icono en la bandeja
As a usuario de los G522, I want un icono de la aplicación en la bandeja con un menú so that tenga la aplicación siempre a mano.

Covers: FR-06, FR-07, NFR-05

```gherkin
Scenario: el icono aparece al arrancar
  Given la aplicación no está en marcha
  When la arranco
  Then veo su icono en la bandeja del panel de Cinnamon

Scenario: menú del icono
  Given el icono está en la bandeja
  When lo pulso
  Then el menú ofrece abrir la ventana principal y salir
```

### US-05 · Ver el porcentaje de batería
As a usuario de los G522, I want ver el porcentaje de batería dentro del icono so that sepa cuánto me queda sin abrir nada.

Covers: FR-08, FR-09, NFR-08, NFR-14

```gherkin
Scenario: batería al 64 %
  Given los G522 están conectados con la batería al 64 %
  When la aplicación hace la consulta
  Then el icono muestra 64

Scenario: el nivel baja
  Given el icono muestra 64
  When 60 s después headsetcontrol informa 63
  Then el icono muestra 63
```

### US-06 · Ver si cargan o están apagados
As a usuario de los G522, I want que el icono indique si los auriculares se cargan o están apagados so that no me fíe de un número que no es real.

Covers: FR-10, FR-11

```gherkin
Scenario: cargando
  Given los G522 están conectados y headsetcontrol informa BATTERY_CHARGING al 50 %
  When la aplicación hace la consulta
  Then el icono muestra 50 y la señal de carga

Scenario: apagados
  Given el icono muestra 50
  When apago los G522 y la consulta responde que están apagados
  Then el icono muestra desconectado
  And no muestra ningún porcentaje

Scenario: la señal de carga sigue cada lectura
  Given los G522 están cargando y el icono muestra la señal de carga
  When la siguiente consulta informa BATTERY_AVAILABLE
  Then el icono deja de mostrar la señal de carga
```

### US-07 · Avisos de batería baja
As a usuario de los G522, I want un aviso al bajar del 20 % y otro al bajar del 10 % so that cargue los auriculares antes de que se apaguen.

Covers: FR-12

```gherkin
Scenario: baja del 20 %
  Given la batería estaba al 21 %
  When la consulta informa 19 %
  Then aparece una notificación de batería por debajo del 20 %

Scenario: el aviso no se repite
  Given ya se avisó de que la batería bajó del 20 %
  When la consulta informa 18 %
  Then no aparece otra notificación

Scenario: el aviso se vuelve a armar al cargar
  Given ya se avisó de que la batería bajó del 20 %
  When la batería sube al 25 % y después vuelve a bajar al 19 %
  Then aparece de nuevo el aviso del 20 %

Scenario: el aviso no se vuelve a armar por oscilaciones
  Given ya se avisó de que la batería bajó del 20 %
  When la batería sube al 22 % y después vuelve a bajar al 19 %
  Then no aparece otra notificación

Scenario: baja del 10 %
  Given la batería estaba al 11 %
  When la consulta informa 9 %
  Then aparece una notificación de batería por debajo del 10 %
```

## Out of scope
- Detectar la reconexión y volver a aplicar los ajustes: FT-05.
- La ventana con los ajustes: FT-03.
- Historial o gráficas de batería: fuera del BRD.
