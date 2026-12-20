# Revisión final · 2026-12-20 · v1.1.0

**Veredicto:** listo para publicar. Revisado sobre `main` en `473cc0e`. Nadie ha confirmado todavía en
el juego el reinicio con cualquier tecla ni la lengua (C2 y C3).

## Confirmado

- `bash .forge/check.sh`: fmt, clippy con `-D warnings` y 28 tests sin fallos, en Windows.
- `cargo build --release` y la compilación `wasm32` terminan bien.
- `bash .forge/shots.sh v1.0.0`: cambian `gameover` (texto «PRESS ANY KEY» y lengua), `playing` y
  `title` (lengua); `paused` y `won` salen iguales. Son los cambios de C2 y C3.
- Auditoría del proyecto entero (`forge-auditor`): APROBADO. El código cumple `SPEC.md` y `AGENTS.md`;
  `snake-core` sin dependencias; solo los dos `unsafe` web; sin `unwrap()` fuera de los tests. El número
  de tests nunca bajó y los valores esperados solo cambiaron donde lo pedía `SPEC.md`.
- `gh run list`: CI y Web en verde sobre `473cc0e`. El trabajo `windows` compila con MSVC y pasa
  `exe_contains_every_size`; `release.yml` ejecuta el mismo `cargo build --release`.
- `gh release view`: la última versión publicada es v1.0.0, con `snake.exe`. `Cargo.toml` dice 1.1.0.
- Pages: la portada, `snake.wasm` y `mq_js_bundle.js` responden 200. No se ha jugado en un navegador
  durante esta revisión.
- Los enlaces del README responden 200. Licencia MIT en `LICENSE`.
- La búsqueda de claves, tokens y rutas de usuario no encontró nada privado. No hay archivos de
  imagen ni de sonido en el repositorio.
- Todas las tareas de `PLAN.md` están marcadas. Rares confirmó 4.7, 5.4 y 6.6.

## Pendiente de Rares

- **C2:** en la web, muere y pulsa una flecha o `P`: debe empezar otra partida. `M` en el panel solo
  silencia. Durante los 0,6 s del choque solo vale `R`.
- **C3:** mira la lengua en el título y jugando: debe salir a ratos irregulares.
- **v1.1.0:** cuando se publique, descarga `snake.exe` en una carpeta nueva. Míralo en el Explorador
  con iconos pequeños y muy grandes; en «Propiedades > Detalles» debe decir 1.1.0.
- **GIF:** graba una partida, guárdala como `docs/play.gif` y sustituye el comentario del README.

## Mejoras propuestas

| Prioridad | Mejora | Por qué | Esfuerzo |
| --- | --- | --- | --- |
| Alta | GIF en el README | Es lo primero que ve quien abre el repositorio | 10 min de Rares |
| Media | Pasar C1 a C3 a `SPEC.md` | `SPEC.md` manda y no dice nada del reinicio nuevo; su «capturas iguales» de la fase 6 ya no vale frente a v1.0.0 | Pequeño |
| Media | No dibujar manzana cuando `food()` es `None` (`src/view/board.rs:54`) | Al ganar se dibuja una en (0, 0) | Pequeño |
| Media | Mencionar la licencia MIT en el README | `LICENSE` existe y el README no lo dice | Una línea |
| Baja | Tomar la dirección al reiniciar con una flecha | En el título sí se toma | Pequeño |
| Baja | No reiniciar con `Alt`, `Ctrl` o `Shift` (requiere decidirlo) | `Alt+Tab` tras morir empieza otra partida | Pequeño |
| Baja | Rechazar récords negativos en `web/index.html:23` (requiere cambiar `SPEC.md`) | Un valor manipulado llega a Rust como un número enorme | Una línea |
| Baja | Test de la velocidad mostrada (tabla de la 4.5) | Ningún test la protege | Pequeño |
| Baja | Avisar si `--gallery` no puede crear la carpeta (`src/gallery.rs:61`) | El error se ignora | Pequeño |
| Baja | Igualar la expresión de reserva de `.githooks/pre-commit` a `FORGE_CODE_REGEX` | No cubre `core/`, `build/` ni `tests/` | Una línea |

Aparte, limpieza: las ramas locales `phase-0-cloud` y `phase-1-cloud` ya están en `main` y hacen que
`sync.sh` salga con código 4.

## Para la próxima vez

- Fusionar con «Create a merge commit» o dejar de pedir un commit por tarea: con «Squash and merge»
  la fase 6 quedó como un solo commit. Las skills piden squash y `AGENTS.md` un commit por tarea.
- Pedir que los cambios sueltos de `/forge-change` que alteren reglas actualicen también `SPEC.md`.
- Los subagentes se lanzaron en segundo plano aunque las skills los piden en primer plano.
