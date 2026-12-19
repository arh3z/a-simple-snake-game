# Estado

## Ahora

- **Fase:** 5, publicar. Tareas 5.1 y 5.5 hechas en `phase-5`. Las 5.2, 5.3 y 5.4 tienen el código
  escrito, pero no están comprobadas. 5.6 la hace Rares.
- **Rama:** `phase-5`, creada desde `main` (0516c70).
- **Siguiente tarea:** 5.2 (comprobar la versión web en Chrome).
- **Bloqueos:**
  - **Compilado para `wasm32` en el PC de Rares** (`cargo build --release --target wasm32-unknown-unknown`).
    Dio un aviso de import sin usar en `record.rs`, corregido en el commit de esta fecha. Falta la
    prueba en Chrome, que es la que cierra 5.2.
  - **No compilado para `wasm32` aquí.** La nube no puede descargar `static.rust-lang.org` (el proxy
    lo rechaza con 403). Hay que compilar en el PC de Rares, con los comandos de `SPEC.md` (5.2).
  - **Workflows sin probar.** Nunca se han ejecutado en GitHub. Las versiones `actions/checkout@v7`,
    `upload-pages-artifact@v5` y `deploy-pages@v5` vienen de la especificación y no se han
    verificado.
  - **Web en Chrome (5.2):** el juego se ve entero a 900 × 600 y el récord sobrevive a recargar. El
    sonido de comer se oye; el de choque no se oye en la web, aunque en escritorio sí. Un choque
    genera el evento `Died` (test `a_crash_is_reported_to_the_sound` en la nube), así que el fallo
    está en la web. El aviso de `glBindTexture` salió una vez y desapareció. Hay un diagnóstico
    en `audio.rs`: `info!`/`error!` de miniquad, que llegan a la consola del navegador.
    Resultado del diagnóstico: el sonido de choque carga (`loaded: true`) y se llama a reproducirlo.
    Los WAV son válidos (mono, 16 bits, 22 050 Hz, pico 11.367). Experimento temporal: el choque usa
    las notas de comer (commit de esta fecha, «Temporarily play the eat sound on death»). `DIED`
    lleva `allow(dead_code)` mientras dure el experimento.
  - **Icono y consola sin probar en Windows.** El icono se ha visto como imagen de 64 px, no en la
    barra de tareas. `windows_subsystem` se comprueba con una compilación `--release`.
  - **Galería:** las cinco capturas cambian en los bordes de las letras, como indica 5.1. Hay que
    mirarlas a mano, no solo el hash.
  - **Licencia:** el repositorio no tiene archivo de licencia. El README no menciona ninguna.
    Pregunta a Rares qué licencia quiere antes de publicar.

## Situación del proyecto

El núcleo está en `core/` (`snake-core`, sin dependencias): `World`, `Rules`, `Rng`, `Cell` y `Dir`.
`src/app.rs` es el único que avanza el mundo; `src/view/` solo dibuja y no recibe `&mut`; `src/fx.rs`
reacciona a eventos; `src/input.rs` lee teclas; `src/gallery.rs` escribe las capturas. `src/main.rs`
tiene 68 líneas. Los tests de reglas y la partida de referencia están en `core/tests/`. Todavía no hay
versión web.

## Últimas sesiones

Máximo cinco, la más reciente arriba. Formato:

```text
### AAAA-MM-DD · modelo · fase
Hecho: tareas y commits.
Comprobado: qué se ejecutó y con qué resultado.
Pendiente: lo que queda a medias, dudas para Rares.
```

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

### 2026-12-19 · Claude Haiku 5.5 · fase 1

Hecho: tareas 1.1 a 1.3 en `phase-1`, creada desde `main`. `core/` tiene `World`, `Rules`, `Rng`,
`Cell` y `Dir`; `Game` contiene un `World` y las partículas usan un `Rng` aparte.
Comprobado: `cargo test --workspace` pasa (8 reglas, 1 partida de referencia con las semillas
1, 7 y 42 de `SPEC.md`). `cargo clippy -D warnings` y `cargo fmt --check` sin avisos. La galería
coincide con la regenerada desde `9aed0bf`. `cargo tree -p snake-core` muestra una sola línea.
Pendiente: comprobar lo anterior en Windows. Las tres tareas van en un solo commit, porque los tests
de `World` necesitan `Rules`, `Rng` y `Cell` a la vez.

### 2026-12-19 · Claude Haiku 5.5 · fase 0

Hecho: tareas 0.1 a 0.8, un commit por tarea en `phase-0`. Se trabajó en un clon de la rama en la
nube, a partir de un paquete de git del repositorio de Rares.
Comprobado: `cargo fmt --all --check` sin diferencias; `cargo clippy --workspace --all-targets -- -D
warnings` sin avisos; `cargo test --workspace` con 8 tests en verde. Al quitar la comprobación de
paredes y el choque con el cuerpo, falla el test correspondiente; después se restauró el código. La
galería se generó dos veces con los mismos hashes, y tras la tarea 0.6 sale igual que antes.
Pendiente: ver Bloqueos. Falta que Rares compruebe en Windows, suba la rama y abra el pull request.

### 2026-12-19 · Claude Opus 5.5 · preparación

Hecho: análisis del código, plan, especificación y esta carpeta. No se ha cambiado el código.
Comprobado: los valores de `SPEC.md` salen de ejecutar prototipos en Linux con Rust 1.97.
Pendiente: confirmar en Windows el sonido (fase 4) y los flujos de GitHub (0.7 y 5.3).
