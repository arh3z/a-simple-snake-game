# Estado

## Ahora

- **Fase:** terminado. v1.0.0 publicada el 2026-12-19; revisión final en `context/REVIEW.md`.
- **Rama:** `review-20261220`, creada desde `main` (d818f46). Pull request «Final review».
- **Siguiente tarea:** ninguna del plan. Quedan las dos comprobaciones de Rares (abajo) y las mejoras
  propuestas en `REVIEW.md`.
- **Pendiente de Rares:**
  - **4.7:** dar el visto bueno a la curva de velocidad. Los sonidos ya se oyeron en Chrome.
  - **5.4:** ver el icono en la barra de tareas con el `snake.exe` de la versión. Que no abra consola
    ya está comprobado: la cabecera PE del `.exe` publicado dice subsistema 2 (GUI).
  - **GIF del README:** sigue el hueco `docs/play.gif`.
- **Comprobado en GitHub (2026-12-20):** CI, Web y Release en verde; Pages sirve `index.html`,
  `snake.wasm` y `mq_js_bundle.js`; la versión v1.0.0 tiene `snake.exe`. Licencia MIT en `LICENSE`.

## Situación del proyecto

El núcleo está en `core/` (`snake-core`, sin dependencias): `World`, `Rules`, `Rng`, `Cell` y `Dir`.
`src/app.rs` es el único que avanza el mundo; `src/view/` solo dibuja y no recibe `&mut`; `src/fx.rs`
reacciona a eventos; `src/input.rs` lee teclas; `src/gallery.rs` escribe las capturas; `src/audio.rs` genera los sonidos,
`src/record.rs` guarda el récord y `src/icon.rs` dibuja el icono. `src/main.rs`
tiene menos de 100 líneas. Los tests de reglas y la partida de referencia están en `core/tests/`. La
versión web está en `web/` y se publica en GitHub Pages con cada push a `main`; las etiquetas `v*`
publican `snake.exe`.

## Últimas sesiones

Máximo cinco, la más reciente arriba. Formato:

```text
### AAAA-MM-DD · modelo · fase
Hecho: tareas y commits.
Comprobado: qué se ejecutó y con qué resultado.
Pendiente: lo que queda a medias, dudas para Rares.
```

### 2026-12-20 · Claude Sonnet 5.5 · revisión final
Hecho: auditoría completa, `context/REVIEW.md`, y `PLAN.md` y `STATUS.md` al día. Sin cambios de código.
Comprobado: fmt, clippy y tests (12 + 1 + 8) sin fallos; CI, Web y Release en verde; la web responde.
Pendiente: 4.7, el icono de 5.4 y el GIF del README.

### 2026-12-19 · Claude Haiku 5.5 · fase 5

Hecho: tarea 5.1 (cámara `camera()` y `draw_label` con `camera_font_scale`), 5.5 (README en inglés).
Escritos sin comprobar: `web/index.html` y `mq_js_bundle.js` (copiado del crate 0.4.16), los dos
workflows de `.github/workflows/`, y el icono generado en código (`src/icon.rs`) con
`windows_subsystem` en `main.rs`.
Comprobado: `cargo fmt --all --check` y `cargo clippy -D warnings` sin avisos; `cargo test --workspace`
pasa (12 en `main`, incluidos 2 nuevos del icono). La galería coincide con la base de la fase 4 solo
en los bordes de las letras, y se renovó `shots/base`. El icono de 64 px se vio como imagen. El YAML
de los workflows es válido.
Pendiente: compilar para `wasm32` y probar la web en Chrome (5.2); ejecutar los dos workflows en
GitHub (5.3); el icono y la consola en Windows (5.4); la licencia del proyecto.

### 2026-12-19 · Claude Haiku 5.5 · fase 4

Hecho: tareas 4.1 a 4.6 en `phase-4`, en un solo commit. La serpiente se desliza entre casillas
(`App::alpha`). Tras un choque o una victoria hay 0,6 s de `Screen::Ending`. Sonidos hechos en
código en `audio.rs`; `M` silencia. `record.rs` guarda el récord en `best.txt`, y `main.rs` lo
guarda cada vez que mejora. La curva nueva está en `Rules`, con `interval_decay`.
Comprobado: `cargo fmt --all --check` sin diferencias; `cargo clippy --workspace --all-targets -- -D
warnings` sin avisos; `cargo test --workspace` pasa (10 en `main`, 8 reglas, partida de referencia).
Tests nuevos: choque y pantalla final, `Enter` ignorado durante el choque, `alpha`, WAV, lectura de
récord dañado. Los tests de la curva usan los valores de la tabla de `SPEC.md`. La galería se
regeneró en Linux y `shots/base` se renovó.
Pendiente: no comprobado: los sonidos (en Linux no hay salida de audio), la compilación para
`wasm32`, y la galería en Windows. Mirar las cinco capturas a mano: la serpiente se ve
desplazada en `playing.png` porque está en medio del movimiento, y todas tienen el texto `M SOUND`.

### 2026-12-19 · Claude Haiku 5.5 · fase 3

Hecho: tareas 3.1 a 3.3 en `phase-3`. El destello es un `Flash` con color, pico y tiempo; al ganar
es dorado. Las partículas frenan por segundo, no por fotograma. En pausa no avanzan ni los efectos
ni `world_time`, pero sí `time`, que sigue para el texto.
Comprobado: `cargo fmt --all --check` y `cargo clippy -D warnings` sin avisos; `cargo test
--workspace` pasa, con 3 tests nuevos en `fx.rs` y 1 en `app.rs`. La galería de Linux coincide con
la base regenerada desde `634a31a` en todas las capturas salvo `paused.png`, como indica la tarea.
Pendiente: comprobar lo anterior en Windows y revisar `paused.png` a mano.

### 2026-12-19 · Claude Haiku 5.5 · fase 2

Hecho: tareas 2.1 a 2.5 en `phase-2`, en un solo commit. Se reparte el código en `app.rs`, `fx.rs`,
`input.rs`, `gallery.rs` y `view/` (`mod`, `theme`, `board`, `snake`, `hud`, `panels`). `main.rs`
queda en 68 líneas. `view/` no contiene ningún `&mut`. El test `labels_after_one_apple` está en
`view/hud.rs`.
Comprobado: `cargo fmt --all --check` sin diferencias; `cargo clippy --workspace --all-targets -- -D
warnings` sin avisos; `cargo test --workspace` pasa (8 reglas, partida de referencia y textos del
marcador). La galería coincide byte a byte con la regenerada desde `23bd8e9`: `title`, `playing`,
`paused`, `gameover` y `won`.
Pendiente: comprobar lo anterior en Windows. Tras el merge de esta fase, la fase 3 cambia la pausa y
el destello dorado, así que la galería cambiará en esas capturas.
