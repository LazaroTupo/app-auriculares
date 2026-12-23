<!-- status: approved 2026-12-22 · seal 47b1016f9f22 -->
# Business processes · app-auriculares

How the business works, so the client (or you, later on) can see it at a glance. It belongs to the BRD level: it talks about roles and steps, not about screens or user stories. The roles are the ones in "Stakeholders" of the BRD.

Each process has its BPMN diagram in `docs/processes/`: the `.bpmn` is the editable source (Camunda Modeler or bpmn.io) and the `.svg` is the picture you show. The AI reads the text of this document, not the diagram.

En las tablas, "Yo" es el usuario y autor del BRD, y "G522 Control" es la aplicación, que usa headsetcontrol por debajo.

## Ajustar los auriculares y guardar perfiles

Serves: BR-02, BR-03, BR-05, BR-06

Cambiar los ajustes de los auriculares desde el escritorio y conservarlos en perfiles con nombre, sabiendo siempre qué está aplicado.

### How it is done today
Abro una terminal y lanzo headsetcontrol con la opción de cada ajuste. Tengo que recordar opciones y rangos, y escribir la curva del ecualizador como diez números separados por comas. No hay perfiles: para volver a una combinación reescribo cada orden. Y como los auriculares no dejan leer sus ajustes, no sé qué tienen aplicado ahora mismo.

### How it will be done

| Step | Role | What they do | System |
|---|---|---|---|
| 1 | Yo | Abre la ventana o el menú del icono de la bandeja | sí |
| 2 | G522 Control | Muestra el perfil activo, con los últimos valores aplicados, y si los auriculares están conectados | sí |
| 3 | Yo | Cambia un ajuste (ecualizador, sidetone, apagado automático, luces, avisos de voz o LED del micrófono) o elige otro perfil | sí |
| 4 | G522 Control | Guarda el cambio en el perfil activo, o marca como activo el perfil elegido | sí |
| 5 | G522 Control | Si los auriculares están conectados, lo aplica con headsetcontrol y comprueba la respuesta; si no, lo deja pendiente para la reconexión | sí |
| 6 | Yo | Si quiere conservar la combinación aparte, la guarda como perfil nuevo y le pone un nombre | sí |
| 7 | G522 Control | Crea el perfil y lo deja activo | sí |

Exportar e importar perfiles sigue el mismo camino: elijo exportar o importar y la aplicación escribe o lee el archivo. Si importo un perfil y lo activo, se aplica como en los pasos 4 y 5.

### Exceptions
- **Los auriculares están apagados o fuera de alcance:** el cambio se guarda como pendiente y se aplica en el proceso de reconexión.
- **headsetcontrol devuelve un error al aplicar:** la aplicación avisa de qué ajuste falló y no lo da por aplicado. El perfil conserva el valor pedido para el siguiente intento.
- **headsetcontrol no está instalado, o su `api_version` no es la esperada:** al arrancar se avisa de qué hacer (instalarlo desde el PPA o esperar a una versión compatible de la aplicación), y los controles quedan desactivados.
- **El archivo que importo está dañado o trae valores fuera de rango:** se rechaza entero con un aviso, y no se toca ningún perfil.

### Diagram
![Ajustar los auriculares y guardar perfiles](processes/ajustar-y-guardar-perfiles.svg)

Source: `docs/processes/ajustar-y-guardar-perfiles.bpmn`.

## Reconectar y volver a aplicar los ajustes

Serves: BR-04, BR-05

Que los auriculares recuperen solos los ajustes del perfil activo cada vez que vuelven a estar disponibles.

### How it is done today
No existe. Los G522 conservan sus ajustes al apagarse (comprobado el 2026-12-23), pero cambian si los uso con G HUB en Windows, con headsetcontrol en la terminal o en otro equipo. Para volver a los míos tengo que lanzar a mano cada orden de headsetcontrol, y si no me doy cuenta, uso los auriculares con otros ajustes sin saberlo, porque no se pueden leer.

### How it will be done

| Step | Role | What they do | System |
|---|---|---|---|
| 1 | Yo | Enciende los auriculares, vuelve al alcance del receptor, arranca el PC o lo saca de suspensión | no |
| 2 | G522 Control | Detecta que los auriculares vuelven a estar disponibles | sí |
| 3 | G522 Control | Aplica con headsetcontrol todos los ajustes del perfil activo, incluidos los cambios pendientes | sí |
| 4 | G522 Control | Comprueba que headsetcontrol confirmó cada ajuste y reintenta una vez los que fallaron | sí |
| 5 | G522 Control | Actualiza el icono de la bandeja: conectado y nivel de batería | sí |
| 6 | Yo | Usa los auriculares con sus ajustes, sin tocar nada | no |

### Exceptions
- **Un ajuste sigue fallando tras el reintento:** aviso del escritorio con el ajuste que falló. Queda pendiente para la siguiente reconexión, y puedo volver a aplicarlo a mano.
- **Los auriculares se desconectan a mitad:** lo que no se confirmó queda pendiente para la siguiente reconexión.
- **Cambié algo fuera de la aplicación** (headsetcontrol en la terminal o un botón de los auriculares): la aplicación no puede saberlo, porque los ajustes no se pueden leer. Al reconectar se impone el perfil activo.
- **La aplicación no estaba en marcha:** arranca sola al iniciar sesión y aplica el perfil en ese momento.
- **Primer uso, sin ningún perfil:** no se aplica nada, y los ajustes se muestran como "sin aplicar" hasta que cambio el primero.

### Diagram
![Reconectar y volver a aplicar los ajustes](processes/reconectar-y-reaplicar.svg)

Source: `docs/processes/reconectar-y-reaplicar.bpmn`.

## Vigilar la batería

Serves: BR-01

Tener siempre a la vista la batería de los auriculares y enterarse antes de que se agote.

### How it is done today
Consulto la batería con `headsetcontrol -b` solo cuando me acuerdo. Muchas veces me entero de que está baja cuando los auriculares ya se apagan.

### How it will be done

| Step | Role | What they do | System |
|---|---|---|---|
| 1 | G522 Control | Consulta la batería con headsetcontrol cada 60 s | sí |
| 2 | G522 Control | Si los auriculares están conectados, muestra en el icono de la bandeja el porcentaje y si se están cargando; si no, muestra "desconectado" | sí |
| 3 | G522 Control | Si la batería acaba de bajar del 20 % o del 10 %, avisa con una notificación del escritorio, una sola vez por umbral | sí |
| 4 | Yo | Pone a cargar los auriculares | no |
| 5 | G522 Control | En la siguiente consulta muestra que se están cargando, y vuelve a armar cada aviso cuando la batería supera otra vez su umbral | sí |

### Exceptions
- **headsetcontrol no responde a tiempo:** se mantiene el último valor y se reintenta en la siguiente consulta. Si sigue sin responder, la bandeja muestra "desconectado".
- **headsetcontrol no informa de la carga en los G522** (supuesto por confirmar en la viabilidad): solo se muestra el porcentaje.
- **Los auriculares se apagan por batería agotada:** la bandeja pasa a "desconectado". Al cargarlos y encenderlos se sigue el proceso de reconexión.

### Diagram
![Vigilar la batería](processes/vigilar-la-bateria.svg)

Source: `docs/processes/vigilar-la-bateria.bpmn`.
