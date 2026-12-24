<!-- status: approved 2026-12-24 · seal 583c8808c698 -->
# ADR-0004 · Textos de la interfaz en un catálogo propio en español e inglés

- Date: 2026-12-24
- Origin: request 0007 (conversación con Claude Code del 2026-12-24)

## Context
El usuario quiere elegir en la propia aplicación si está en español o en inglés, y que cambie todo: la ventana y sus diálogos, el menú de la bandeja y su texto de ayuda, los textos de ayuda y los nombres accesibles de los controles, y los avisos (FT-07). Hoy hay unas 170 cadenas en español escritas en el código, repartidas entre `g522-core` (estados, errores, informes y avisos) y `g522-control` (ventana, bandeja y avisos de batería). NFR-17 pedía que pasaran por gettext.

## Options considered
- **gettext** (gettext-rs, archivos `.po` y `.mo`): es el estándar en Linux y lo que pedía NFR-17. En contra: cambiar de idioma con la aplicación en marcha obliga a trucos con `LANGUAGE`, hay que instalar los `.mo` en el `.deb` y encontrarlos en desarrollo, y xgettext no lee Rust.
- **Fluent** (fluent-rs, archivos `.ftl`): moderno y con buen manejo de plurales. En contra: tres bibliotecas nuevas, archivos que cargar, y una clave que falta solo se descubre en ejecución.
- **Catálogo propio en Rust**: un tipo con todos los textos y una función que devuelve cada uno en el idioma elegido, con un `match` por idioma. A favor: el compilador obliga a que cada texto tenga los dos idiomas, el cambio es inmediato y no hay nada que instalar ni bibliotecas nuevas. En contra: añadir un idioma es tocar código, y los plurales se resuelven a mano.

## Decision
Los textos van en un catálogo propio en `g522-core` (módulo `textos`), con `Idioma::Espanol` e `Idioma::Ingles`, y el idioma elegido se guarda en `estado.json`, como la vista del ecualizador.

## Consequences
- Todos los textos visibles pasan por el catálogo, también los de `g522-core`. NFR-17 se mide con una prueba que recorre el catálogo en los dos idiomas.
- Al cambiar de idioma, la ventana y el menú de la bandeja se vuelven a pintar; los avisos que salen después ya van en el idioma nuevo.
- Los textos con datos (niveles, nombres, rutas) son funciones con parámetros, y los números se escriben con coma o con punto según el idioma (RULE-24).
- Añadir un tercer idioma es añadir una variante a `Idioma`, y el compilador señala cada texto que falta.
- Los textos que pone GTK siguen el idioma del sistema.
