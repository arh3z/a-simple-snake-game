# Revisión final · 2026-12-20 · v1.0.0

**Veredicto:** listo con reservas. La v1.0.0 ya está publicada y funciona; faltan dos comprobaciones
que solo puede hacer Rares. No hace falta otra versión: desde la etiqueta solo se añadió `LICENSE`.

## Confirmado

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` y
  `cargo test --workspace` en Windows: sin fallos (12 tests del juego, 8 de reglas y 1 partida de
  referencia).
- `cargo run -- --gallery` genera las cinco capturas en Windows. Se miraron `playing.png` y `won.png`.
  No se compararon con una base, porque no hay `shots/base` en este PC.
- Auditoría del proyecto entero (`forge-auditor`): el código cumple `SPEC.md` y `AGENTS.md`;
  `snake-core` sin dependencias; solo los dos `unsafe` web; ningún `unwrap()`; el número de tests
  nunca bajó; el único valor esperado que cambió es la curva, como pide la 4.5. Pidió poner al día
  `STATUS.md`, y está hecho.
- `gh run list`: CI, Web y Release en verde, incluida la etiqueta `v1.0.0`.
- `gh release view`: v1.0.0 con `snake.exe`. El `.exe` descargado es de subsistema 2 (GUI), así que
  no abre consola.
- Pages: `index.html`, `snake.wasm` y `mq_js_bundle.js` responden 200. No se ha jugado en un
  navegador durante esta revisión; la prueba en Chrome de la 5.2 la hizo Rares.
- Enlaces del README: responden 200.
- Repositorio público con licencia MIT. La búsqueda de claves, tokens y rutas de usuario no encontró
  nada privado.

## Pendiente de Rares

- **4.7:** juega una partida larga (20 manzanas o más) en la web y di si la velocidad y los tres
  sonidos están bien.
- **5.4:** descarga `snake.exe` de la versión, ábrelo y mira que la barra de tareas muestre el icono
  de la serpiente y no el de miniquad.
- **GIF:** graba una partida, guárdala como `docs/play.gif` y sustituye el comentario del README.

## Mejoras propuestas

| Prioridad | Mejora | Por qué | Esfuerzo |
| --- | --- | --- | --- |
| Alta | GIF en el README | Es lo primero que ve quien abre el repositorio | 10 min de Rares |
| Media | No dibujar manzana cuando `food()` es `None` (`src/view/board.rs:55`) | Al ganar se dibuja una en (0, 0) | Pequeño |
| Media | Mencionar la licencia MIT en el README | `LICENSE` existe y el README no lo dice | Una línea |
| Baja | Rechazar récords negativos en `web/index.html:23` (requiere cambiar `SPEC.md`) | Un valor manipulado llega a Rust como un número enorme | Una línea |
| Baja | Test de la velocidad mostrada (tabla de la 4.5) | Ningún test la protege | Pequeño |
| Baja | Avisar si `--gallery` no puede crear la carpeta (`src/gallery.rs:61`) | El error se ignora | Pequeño |
| Baja | Usar `theme::mix` en `src/icon.rs` | Función duplicada | Pequeño |

Aparte: el código etiquetado como v1.0.0 no incluye `LICENSE`; la siguiente versión sí lo incluirá.

## Para la próxima vez

- Añadir `.forge/` al proyecto para que las comprobaciones y capturas tengan un solo comando.
- Decidir la licencia antes de etiquetar la primera versión.
- Hacer un commit por tarea, como pide el plan (las fases 1 a 5 fueron uno por fase).
- Cerrar `STATUS.md` en el mismo pull request que termina la última fase.
