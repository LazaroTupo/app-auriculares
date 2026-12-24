<!-- status: approved 2026-12-24 · seal 0100aea98608 -->
# Request 0008 · Avisos de la auditoría de dependencias de la 1.0.0

An intake request records something that comes into the project: what was asked and what was decided. The analysis goes to the BRD and the features. Once decided, it is final: if later something has to be removed or changed, that is a new request.

- Date: 2026-12-24
- Requested by: yo, el usuario y autor, tras publicar la 1.0.0
- Channel: conversación con Claude Code del 2026-12-24
- Type: technical change
- Decision: accepted
- Ships in: —

## What was asked
1. "Prepara la request para dejar anotados los 5 avisos de la auditoría, con el motivo de cada uno."

## Why it is decided this way
La auditoría de dependencias del 2026-12-24 (`quoralfw audit .`, base OSV, 250 bibliotecas) encontró avisos en 5. Ninguno es una vulnerabilidad explotable en lo que instala el `.deb` en Linux Mint, así que se dejan como están, sin una versión de mantenimiento:

| Biblioteca | Aviso | Qué dice | Por qué se deja |
|---|---|---|---|
| `time` 0.3.45 | GHSA-r6v5-fh4h-64xc, RUSTSEC-2026-0009 (CVE-2026-25727) | Denegación de servicio por agotar la pila; corregida en la 0.3.47 | Solo entra en macOS, a través de `mac-notification-sys`, que notify-rust usa allí. En Linux no se compila y no va en el `.deb`. La 0.3.47 necesita un Rust más nuevo que el mínimo del proyecto (1.85). |
| `humantime` 2.4.0 | RUSTSEC-2026-0542 | Sin mantenimiento | Solo se usa en las pruebas, a través de cucumber; no va en el `.deb`. |
| `zbus_names` 4.3.1 | RUSTSEC-2026-0371 | Sin mantenimiento | No es una vulnerabilidad. Va en el `.deb` con zbus 5, que usan ksni (la bandeja), notify-rust (los avisos) y el vigilante de suspensión. No hay versión que lo corrija. |
| `zvariant` 5.9.2 | RUSTSEC-2026-0370 | Sin mantenimiento | Lo mismo que `zbus_names`: llega con zbus 5 y no hay versión que lo corrija. |
| `zvariant_derive` 5.9.2 | RUSTSEC-2026-0372 | Sin mantenimiento | Lo mismo que `zbus_names`: llega con zbus 5 y no hay versión que lo corrija. |

**Cuándo se revisa:** en cada auditoría nueva, y en cuanto ksni o notify-rust publiquen una versión con un zbus que ya no use estas bibliotecas, o salga un aviso que sí afecte a Linux. Entonces se propone una versión de mantenimiento con su propia request.

## Impact

| Item | Decision | Affects | Version |
|---|---|---|---|
| 1 | accepted: los 5 avisos se dejan, con el motivo de cada uno | ninguno: no cambia código ni documentos | ninguna |
