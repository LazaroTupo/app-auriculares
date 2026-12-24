<!-- status: approved 2026-12-23 · seal 3b5bfcca3795 -->
# FT-04 · Perfiles

Epic: EP-02 · Serves: BR-03, BR-05, BR-06 · Priority: Must · Version: 1.0.0

## What and why
Perfiles con nombre que guardan todos los ajustes de los G522. Se cambian desde la ventana o desde el menú de la bandeja, y se pueden exportar e importar a un archivo. Sirve para pasar de una combinación a otra (juegos, películas, llamadas) en dos clics, y para llevar los perfiles a otro equipo.

## Functional requirements
- FR-26: El sistema debe permitir crear un perfil con nombre a partir de los ajustes actuales.
- FR-27: El sistema debe permitir renombrar un perfil.
- FR-28: El sistema debe permitir borrar un perfil.
- FR-29: El sistema debe permitir activar un perfil desde la ventana y desde el menú de la bandeja, aplicando todos sus ajustes.
- FR-30: El sistema debe guardar en el perfil activo cada cambio de ajuste.
- FR-31: El sistema debe mostrar cuál es el perfil activo en la ventana y en el menú de la bandeja.
- FR-32: El sistema debe exportar todos los perfiles a un archivo JSON que elige el usuario.
- FR-33: El sistema debe importar perfiles desde un archivo JSON, rechazándolo entero si está dañado o trae valores fuera de rango.

## Business rules
- RULE-11: Desde el primer ajuste que se cambia existe un perfil activo. Si no había ninguno, se crea "Predeterminado".
- RULE-12: No se puede borrar el perfil activo: antes hay que activar otro.
- RULE-13: Los nombres de perfil son únicos. Si al importar llega uno con un nombre que ya existe, se le añade un sufijo, por ejemplo "Juegos (2)", en lugar de sobrescribirlo.
- RULE-14: Un perfil guarda todos los ajustes de FT-03 y FT-06, incluido el valor activo del ecualizador (un preset, una curva de 10 bandas o un ajuste paramétrico).

## User stories

### US-13 · Guardar los ajustes como perfil
As a usuario de los G522, I want guardar los ajustes actuales como un perfil con nombre so that pueda volver a esa combinación cuando quiera.

Covers: FR-26, FR-30, NFR-10

```gherkin
Scenario: crear un perfil
  Given tengo el preset Gaming - FPS, el sidetone en 3 y las luces apagadas
  When guardo los ajustes como perfil con el nombre Juegos
  Then el perfil Juegos aparece en la lista
  And es el perfil activo

Scenario: un cambio se guarda en el perfil activo
  Given el perfil activo es Juegos
  When subo el sidetone al nivel 5
  Then el perfil Juegos guarda el sidetone en el nivel 5

Scenario: nombre repetido
  Given existe el perfil Juegos
  When intento crear otro perfil llamado Juegos
  Then se me pide otro nombre
```

### US-14 · Cambiar de perfil
As a usuario de los G522, I want cambiar de perfil desde el menú de la bandeja so that pase de una combinación a otra en dos clics.

Covers: FR-29, FR-31, NFR-01, NFR-13

```gherkin
Scenario: cambiar desde la bandeja
  Given los G522 están conectados, el perfil activo es Juegos y existe el perfil Películas
  When pulso el icono de la bandeja y elijo Películas
  Then headsetcontrol recibe todos los ajustes de Películas
  And Películas queda marcado como perfil activo en el menú y en la ventana

Scenario: cambiar con los auriculares apagados
  Given los G522 están apagados
  When elijo el perfil Películas
  Then Películas queda activo
  And sus ajustes se muestran pendientes
```

### US-15 · Renombrar y borrar perfiles
As a usuario de los G522, I want renombrar y borrar perfiles so that la lista no se llene de combinaciones que ya no uso.

Covers: FR-27, FR-28

```gherkin
Scenario: renombrar un perfil
  Given existe el perfil Películas
  When lo renombro a Cine
  Then el perfil aparece como Cine con los mismos ajustes

Scenario: borrar un perfil que no está activo
  Given el perfil activo es Juegos y existe Cine
  When borro Cine
  Then Cine deja de aparecer en la lista

Scenario: no se puede borrar el perfil activo
  Given el perfil activo es Juegos
  When intento borrar Juegos
  Then se me indica que antes debo activar otro perfil
  And Juegos sigue en la lista
```

### US-16 · Exportar e importar perfiles
As a usuario de los G522, I want exportar mis perfiles a un archivo e importarlos so that tenga una copia y pueda llevarlos a otro equipo.

Covers: FR-32, FR-33

```gherkin
Scenario: exportar
  Given existen los perfiles Juegos y Cine
  When los exporto al archivo perfiles-g522.json
  Then el archivo contiene los dos perfiles con todos sus ajustes

Scenario: importar
  Given tengo un archivo exportado con el perfil Llamadas
  When lo importo
  Then Llamadas aparece en la lista de perfiles

Scenario: importar un nombre que ya existe
  Given existe el perfil Juegos
  When importo un archivo que también trae un perfil Juegos
  Then se añade como Juegos (2)
  And el Juegos original no cambia

Scenario: archivo con valores fuera de rango
  Given un archivo trae un perfil con el sidetone en 200
  When lo importo
  Then veo un aviso de que el archivo no es válido
  And no se añade ni se cambia ningún perfil
```

## Out of scope
- Cambiar de perfil automáticamente según la aplicación que se abra: fuera del BRD.
- Volver a aplicar el perfil activo al reconectar: FT-05.
- Los controles de cada ajuste y las curvas propias del ecualizador: FT-03.
