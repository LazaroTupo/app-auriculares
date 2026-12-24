<!-- status: approved 2026-12-24 · seal 020b076290b9 -->
# FT-05 · Reaplicación al reconectar

Epic: EP-02 · Serves: BR-04, BR-05 · Priority: Must · Version: 1.0.0

## What and why
La aplicación arranca con la sesión y, cada vez que los G522 vuelven a estar disponibles (al encenderlos, al volver al alcance del receptor, al arrancar el PC o al salir de suspensión), les vuelve a aplicar el perfil activo con los cambios pendientes. Si algo falla, lo reintenta y avisa. Sirve para que los ajustes elegidos no se pierdan sin tener que hacer nada.

## Functional requirements
- FR-34: El sistema debe arrancar automáticamente al iniciar la sesión de Cinnamon.
- FR-35: El sistema debe aplicar el perfil activo al arrancar si los auriculares están conectados.
- FR-36: El sistema debe comprobar periódicamente, mientras los auriculares están apagados o sin receptor, si vuelven a estar disponibles.
- FR-37: El sistema debe aplicar todos los ajustes del perfil activo, incluidos los pendientes, cuando los auriculares vuelven a estar disponibles.
- FR-38: El sistema debe reintentar una vez los ajustes que fallen al volver a aplicarlos.
- FR-39: El sistema debe avisar con una notificación de los ajustes que sigan fallando tras el reintento, y dejarlos pendientes.
- FR-40: El sistema debe volver a aplicar el perfil activo al salir de suspensión.
- FR-41: El sistema debe permitir volver a aplicar el perfil activo a mano desde el menú de la bandeja.

## Business rules
- RULE-15: Al reconectar se impone siempre el perfil activo, aunque algo se haya cambiado fuera de la aplicación (headsetcontrol en la terminal o un botón de los auriculares).
- RULE-16: Si todavía no hay ningún perfil (primer uso), al reconectar no se aplica nada.

## User stories

### US-17 · Arrancar con la sesión
As a usuario de los G522, I want que la aplicación arranque sola al iniciar sesión y aplique mi perfil so that no tenga que acordarme de abrirla.

Covers: FR-34, FR-35, NFR-21

```gherkin
Scenario: arranque con la sesión
  Given la aplicación está instalada
  When inicio sesión en Cinnamon
  Then la aplicación arranca sola
  And su icono aparece en la bandeja

Scenario: aplica el perfil al arrancar
  Given el perfil activo es Juegos y los G522 están conectados
  When la aplicación arranca
  Then headsetcontrol recibe todos los ajustes de Juegos
```

### US-18 · Reaplicar al encender los auriculares
As a usuario de los G522, I want que al encender los auriculares vuelvan solos los ajustes de mi perfil so that no use otros ajustes sin darme cuenta.

Covers: FR-36, FR-37, NFR-02, NFR-09

```gherkin
Scenario: encender los auriculares
  Given el perfil activo es Juegos y los G522 están apagados
  When enciendo los G522
  Then en 5 s o menos headsetcontrol recibe todos los ajustes de Juegos
  And los ajustes se muestran aplicados

Scenario: se aplican también los cambios pendientes
  Given con los G522 apagados cambié las luces a apagadas
  When enciendo los G522
  Then headsetcontrol recibe también las luces apagadas
  And las luces dejan de mostrarse pendientes

Scenario: primer uso sin perfiles
  Given todavía no existe ningún perfil
  When enciendo los G522
  Then no se envía ningún ajuste
```

### US-19 · Reintentar y avisar de fallos
As a usuario de los G522, I want que los ajustes que fallen se reintenten y, si siguen fallando, se me avise so that sepa qué no se aplicó.

Covers: FR-38, FR-39

```gherkin
Scenario: falla una vez y el reintento funciona
  Given los G522 acaban de reconectarse
  When el sidetone falla al aplicarse y funciona en el reintento
  Then el sidetone se muestra aplicado
  And no aparece ninguna notificación

Scenario: sigue fallando tras el reintento
  Given los G522 acaban de reconectarse
  When las luces fallan al aplicarse y también en el reintento
  Then aparece una notificación que dice que las luces no se aplicaron
  And las luces se muestran pendientes
```

### US-20 · Reaplicar al salir de suspensión o a mano
As a usuario de los G522, I want que los ajustes se vuelvan a aplicar al salir de suspensión y poder forzarlo a mano so that recupere mis ajustes aunque algo los haya cambiado.

Covers: FR-40, FR-41

```gherkin
Scenario: salir de suspensión
  Given el perfil activo es Juegos
  When el PC sale de suspensión con los G522 encendidos
  Then headsetcontrol recibe todos los ajustes de Juegos

Scenario: volver a aplicar a mano
  Given cambié el sidetone con headsetcontrol en la terminal
  When elijo volver a aplicar el perfil en el menú de la bandeja
  Then headsetcontrol recibe todos los ajustes del perfil activo
```

## Out of scope
- Saber si los auriculares están conectados y aplicar con confirmación: FT-01 (aquí se usa).
- Cada cuántos segundos se comprueba la reconexión y el tiempo de espera de headsetcontrol: se fijan como NFR tras el spike de la fase 2.
- Leer qué ajustes conservan los auriculares tras apagarse: no se puede; se impone siempre el perfil activo.
