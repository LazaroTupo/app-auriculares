<!-- status: approved 2026-12-23 · seal 48ed3a344710 -->
# FT-01 · Conexión con headsetcontrol

Epic: EP-01 · Serves: BR-07 · Priority: Must · Version: 1.0.0

## What and why
La pieza que habla con los G522 a través de headsetcontrol: comprueba que está instalado y es compatible, envía los ajustes y confirma cada uno, y sabe si los auriculares están conectados. Todas las demás funcionalidades se apoyan en ella. Sirve para seguir recibiendo las mejoras de headsetcontrol con apt y enterarse si una actualización deja de ser compatible.

## Functional requirements
- FR-01: El sistema debe comprobar al arrancar que headsetcontrol está instalado y, si no lo está, avisar de cómo instalarlo desde el PPA.
- FR-02: El sistema debe comprobar al arrancar la `api_version` de headsetcontrol y, si no es compatible, avisar y desactivar los controles.
- FR-03: El sistema debe dirigir todas las órdenes a los G522 con `-d 046d:0b18`.
- FR-04: El sistema debe enviar varios ajustes en una sola llamada y leer el resultado de cada uno en `actions` del JSON.
- FR-05: El sistema debe distinguir si los G522 están conectados, apagados o sin receptor a partir de la respuesta de headsetcontrol.

## Business rules
- RULE-01: Ningún ajuste se da por aplicado si headsetcontrol no devuelve `status: success` para él.
- RULE-02: Solo se acepta `api_version` 1.x. Cualquier otra se considera incompatible.
- RULE-03: La aplicación nunca incluye ni modifica código de headsetcontrol: solo lo llama como proceso aparte y lee `-o json` (ADR-0002).
- RULE-17: Los auriculares se dan por conectados en cuanto headsetcontrol devuelve la batería (`BATTERY_AVAILABLE` o `BATTERY_CHARGING`), aunque el estado general sea `partial`. Justo al encenderse, la batería responde antes que el sidetone.

## User stories

### US-01 · Comprobar headsetcontrol al arrancar
As a usuario de los G522, I want que la aplicación compruebe al arrancar que headsetcontrol está instalado y es compatible so that sepa qué hacer si no lo está.

Covers: FR-01, FR-02, NFR-11

```gherkin
Scenario: headsetcontrol compatible
  Given headsetcontrol 4.4.0 con api_version 1.10 está instalado
  When arranco la aplicación
  Then los controles quedan disponibles
  And no aparece ningún aviso

Scenario: headsetcontrol no está instalado
  Given headsetcontrol no está instalado
  When arranco la aplicación
  Then veo un aviso que explica cómo instalarlo desde el PPA
  And los controles quedan desactivados

Scenario: api_version incompatible
  Given headsetcontrol informa api_version 2.0
  When arranco la aplicación
  Then veo un aviso de versión incompatible
  And los controles quedan desactivados
```

### US-02 · Aplicar ajustes con confirmación
As a usuario de los G522, I want que cada ajuste llegue a mis auriculares y se confirme uno a uno so that sepa qué se aplicó de verdad.

Covers: FR-03, FR-04, NFR-01, NFR-04

```gherkin
Scenario: varios ajustes en una sola llamada
  Given los G522 están conectados
  When la aplicación envía el sidetone y las luces a la vez
  Then headsetcontrol recibe una sola llamada con -d 046d:0b18
  And cada ajuste queda aplicado según su resultado en actions

Scenario: un ajuste falla y el resto no
  Given los G522 están conectados
  When headsetcontrol devuelve failure para las luces y success para el sidetone
  Then el sidetone queda aplicado
  And las luces no se dan por aplicadas

Scenario: hay otro auricular conectado
  Given además de los G522 hay otro auricular compatible conectado
  When la aplicación envía un ajuste
  Then solo lo reciben los G522
```

### US-03 · Saber si los auriculares están conectados
As a usuario de los G522, I want que la aplicación sepa si mis auriculares están encendidos, apagados o sin receptor so that no intente aplicar ajustes a ciegas.

Covers: FR-05, NFR-03

```gherkin
Scenario: auriculares encendidos
  Given el receptor está enchufado y los G522 encendidos
  When la aplicación consulta a headsetcontrol
  Then el estado es conectado

Scenario: auriculares apagados
  Given el receptor está enchufado y los G522 apagados
  When la aplicación consulta a headsetcontrol y la batería sale BATTERY_UNAVAILABLE con el error de desconexión
  Then el estado es apagado

Scenario: receptor desenchufado
  Given el receptor no está enchufado
  When la aplicación consulta a headsetcontrol y no encuentra los G522
  Then el estado es sin receptor

Scenario: recién encendidos
  Given los G522 acaban de encenderse
  When la aplicación consulta a headsetcontrol y recibe la batería pero un error en el sidetone, con el estado partial
  Then el estado es conectado
```

## Out of scope
- Mostrar la batería y el estado en la bandeja: FT-02.
- Cuándo y cómo se vuelven a aplicar los ajustes al reconectar: FT-05.
- Otros modelos de auriculares: fuera de la 1.0.
