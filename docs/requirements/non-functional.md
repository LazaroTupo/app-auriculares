<!-- status: approved 2026-12-23 · seal f0f765ee49ca -->
# Non-functional requirements · app-auriculares

How well the whole system must work. Every NFR has a measurable threshold; the user stories that fulfil it cite it in their "Covers:" line.

NFR-02 y NFR-03 se confirmaron con los G522 el 2026-12-23 (request 0002): los auriculares responden 4,5 s después de encenderlos, y el apagado se nota en 1,3 s, consultando a headsetcontrol con `--timeout 500`. Los registros están en `tests/fixtures/headsetcontrol/medicion-2026-12-23/`. "Los G522" son los auriculares reales en este equipo; "el simulador" es `headsetcontrol --test-device`.

## Requirements

| ID | Category | Requirement | Threshold | How it is measured |
|---|---|---|---|---|
| NFR-01 | Rendimiento | Aplicar un perfil completo con los auriculares conectados, desde que se elige hasta que headsetcontrol confirma todos los ajustes | ≤ 1 s | Marcas de tiempo del log de la aplicación en 10 cambios de perfil seguidos con los G522; cuenta el máximo |
| NFR-02 | Rendimiento | Recuperar los ajustes tras encender los auriculares, desde el encendido hasta la confirmación del último ajuste (objetivo 2 del BRD) | ≤ 5 s | 10 ciclos de apagado y encendido con los G522, con cronómetro y el log; cuenta el máximo |
| NFR-03 | Rendimiento | Detectar que los auriculares se han apagado o han vuelto, desde el cambio físico hasta que la aplicación cambia de estado | ≤ 3 s | Los mismos 10 ciclos de NFR-02; cuenta el máximo |
| NFR-04 | Rendimiento | La ventana y la bandeja no se bloquean esperando a headsetcontrol | 0 bloqueos del bucle de GTK de más de 100 ms | Prueba con un headsetcontrol falso que tarda 5 s en responder: la ventana sigue respondiendo, medido con un temporizador del bucle en modo depuración |
| NFR-05 | Rendimiento | Tiempo desde que se lanza la aplicación hasta que su icono aparece en la bandeja | ≤ 2 s | 5 arranques con cronómetro en este equipo; cuenta el máximo |
| NFR-06 | Consumo | CPU en reposo, con los auriculares conectados y la ventana cerrada | ≤ 1 % de un núcleo de media durante 10 min | `pidstat -p <pid> 60 10` |
| NFR-07 | Consumo | Memoria del proceso residente con la ventana cerrada, y su crecimiento con el tiempo | ≤ 150 MB de RSS, y crecimiento ≤ 10 % en 7 días | `ps -o rss` al arrancar y tras 7 días de uso continuado |
| NFR-08 | Compatibilidad | Las consultas periódicas a headsetcontrol no afectan al sonido | 0 cortes audibles en 30 min | 30 min de música con los G522 y la consulta de batería cada 60 s; escucha manual |
| NFR-09 | Fiabilidad | Los ajustes se recuperan solos al reconectar, sin intervención | ≥ 19 de 20 ciclos con todos los ajustes confirmados | 20 ciclos de apagado y encendido con los G522, comprobando el estado en la ventana |
| NFR-10 | Integridad de datos | Los perfiles y ajustes guardados no se pierden ni se dañan si la aplicación muere a mitad de un guardado | 0 perfiles perdidos o dañados en 50 cierres forzados | Prueba automática que mata el proceso (`SIGKILL`) durante el guardado y luego lee los archivos |
| NFR-11 | Robustez | Una respuesta inesperada de headsetcontrol no cierra la aplicación | 0 cierres con 12 salidas: las 7 del simulador (`--test-device 0` a `6`) y 5 defectuosas (vacía, JSON cortado, sin `devices`, `api_version` 2.0 y el proceso termina con error) | Pruebas automáticas (`cargo test`) |
| NFR-12 | Compatibilidad | Plataforma soportada: Linux Mint 22.3, Cinnamon 6.6 sobre X11, GTK 4.14 y headsetcontrol 4.4.0 (api_version 1.10) | 100 % de los escenarios de las historias pasan | Con el simulador en una máquina virtual limpia con Mint 22.3, y con los G522 en este equipo |
| NFR-13 | Usabilidad | Cambiar de perfil desde el icono de la bandeja (objetivo 1 del BRD) | ≤ 2 clics | Conteo manual: un clic en el icono y otro en el perfil |
| NFR-14 | Usabilidad | El porcentaje dibujado en el icono de la bandeja se lee bien | 10 de 10 valores legibles (1, 5, 9, 10, 19, 20, 50, 64, 99 y 100) a 22 px y a 32 px | Revisión de capturas del panel con los temas Mint-Y claro y Mint-Y-Dark |
| NFR-15 | Usabilidad | La ventana sigue el tema GTK activo y no lo pisa con estilos propios | 0 colores o CSS propios fuera del icono de la bandeja, y 0 textos ilegibles en 2 temas | Revisión del código y de capturas con Mint-Y claro y Mint-Y-Dark |
| NFR-16 | Accesibilidad | Todos los controles de la ventana se manejan solo con teclado y tienen nombre accesible | 100 % de los controles | Pasada manual con Tab y flechas, y con el lector de pantalla Orca |
| NFR-17 | Internacionalización | La interfaz está en español y en inglés, y el usuario elige el idioma (request 0007) | 100 % de los textos propios visibles (ventana y diálogos, menú y texto de ayuda de la bandeja, textos de ayuda y nombres accesibles de los controles, y avisos) en los dos idiomas | Prueba automática que recorre el catálogo de textos en los dos idiomas, y capturas de la ventana en inglés |
| NFR-18 | Seguridad | La aplicación se usa sin privilegios de administrador | 0 usos de sudo, pkexec o setuid para usarla (instalar el `.deb` sí requiere sudo) | Revisión del código y uso como usuario normal en la máquina virtual |
| NFR-19 | Privacidad | La aplicación no usa la red: los datos quedan en el equipo | 0 conexiones de red abiertas | `ss -tunap` durante 10 min de uso, filtrado por el proceso |
| NFR-20 | Mantenibilidad | Todas las llamadas a headsetcontrol pasan por un único módulo, y la lógica tiene pruebas | 1 módulo con todas las llamadas, y cobertura de líneas ≥ 80 % en los módulos de headsetcontrol, perfiles y reaplicación | Revisión del código y `cargo llvm-cov` |
| NFR-21 | Instalación | El paquete se instala en Mint 22.3 limpio (con el PPA de headsetcontrol añadido) y funciona sin configurar nada | 1 orden de instalación, 0 pasos manuales después, y un `.deb` de ≤ 10 MB | Instalación con `sudo apt install ./<paquete>.deb` en la máquina virtual limpia |
