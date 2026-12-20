# Estado

## Ahora

- **Fase:** 6, icono de `snake.exe` en el Explorador. Terminada: 6.1 a 6.6 (Rares confirmó la 6.6).
- **Rama:** `phase-6`.
- **Siguiente tarea:** ninguna del plan. Tras el merge, `/forge-review v1.1.0` publica la versión.
- **Bloqueos:** ninguno. Las tareas 4.7 y 5.4 de Rares no bloquean la fase 6.
- **Línea de partida:** `bash .forge/check.sh` en `main` (fase 6 empezada): `TODO OK`.
- **Pendiente de Rares:**
  - **4.7:** dar el visto bueno a la curva de velocidad. Los sonidos ya se oyeron en Chrome.
  - **5.4:** ver el icono en la barra de tareas. Se puede mirar con el `snake.exe` de la v1.1.0.
  - **GIF del README:** sigue el hueco `docs/play.gif`.

## Situación del proyecto

El núcleo está en `core/` (`snake-core`, sin dependencias): `World`, `Rules`, `Rng`, `Cell` y `Dir`.
`src/app.rs` es el único que avanza el mundo; `src/view/` solo dibuja y no recibe `&mut`; `src/fx.rs`
reacciona a eventos; `src/input.rs` lee teclas; `src/gallery.rs` escribe las capturas; `src/audio.rs` genera los sonidos,
`src/record.rs` guarda el récord y `src/icon.rs` pone el icono de la ventana, `src/icon_art.rs` dibuja el icono sin macroquad, y `build.rs` con `build/ico.rs` mete el icono en `snake.exe` (solo en Windows). `src/main.rs`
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

### 2026-12-20 · Claude Haiku 5.5 · fase 6

Hecho: tareas 6.1 a 6.5 en `phase-6`, un commit por tarea: `icon_art.rs`, `build/ico.rs`, `build.rs`,
el trabajo de Windows en `ci.yml`, versión 1.1.0 y README.
Comprobado: `bash .forge/check.sh` en verde tras cada tarea; `bash .forge/shots.sh HEAD --same` con las
cinco capturas IGUAL en cada tarea; test `exe_contains_every_size` falla al quitar `embed_icon()` y
pasa al restaurarlo; release y wasm32 compilan. CI de `phase-6` en el commit final (run 50646725063): `test` y `windows`
en verde, el segundo con MSVC.
Rares confirmó después la 6.6. Pendiente: publicar con `/forge-review v1.1.0` tras el merge. Fuera de la fase: `sync.sh` da código 4
por `phase-0-cloud` y `phase-1-cloud`, ramas locales ya contenidas en `main` y sin PR; no se han borrado.

### 2026-12-20 · Claude Opus 5.5 · plan de la fase 6

Hecho: `.forge/`, `.claude/settings.json`, hook, `AGENTS.md` y la fase 6 en `PLAN.md` y `SPEC.md`. Sin
cambios en el código del juego.
Comprobado: `check.sh` en verde; la fase entera en un prototipo fuera del repositorio (detalle en «Qué
está comprobado» de `SPEC.md`); `shots.sh` detecta un cambio de color de la manzana.
Pendiente: MSVC y Linux, que se comprueban en GitHub Actions con la 6.4; el Explorador (6.6).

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

