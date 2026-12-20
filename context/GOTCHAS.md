# Trampas conocidas

Cosas que no son obvias y ya han costado tiempo. Formato: síntoma, causa y solución.

- **`get_screen_data()` devuelve la imagen boca abajo.** La primera fila de píxeles es la de
  abajo. `export_png` la endereza al guardar, pero `get_pixel` no.
- **Las capturas salen semitransparentes.** El búfer guarda alfa menor que 255 donde se dibuja
  algo translúcido. Pon a 255 el cuarto byte de cada píxel antes de guardar.
- **`Camera2D::from_display_rect` dibuja el juego boca abajo** en macroquad 0.4.16. Usa la cámara
  explícita de la tarea 5.1.
- **La versión web no enlaza: «undefined symbol: audio_init».** Rust ya no pasa
  `--allow-undefined` por defecto. Compila con `RUSTFLAGS="-C link-arg=--allow-undefined"`.
- **`register_plugin is not defined` en la consola del navegador.** Es un fallo de
  `mq_js_bundle.js` 0.4.16. Se evita con `<script>var register_plugin;</script>` antes de cargarlo.
- **Las semillas 2n y 2n+1 dan la misma partida,** porque la mezcla termina en `| 1`. No uses
  `seed + 1` como segunda semilla; usa `!seed`.
- **`get_time()` falla dentro de `cargo test`.** Necesita una ventana abierta. El tiempo y la
  semilla tienen que llegar como parámetros.
- **La serpiente recorta las esquinas al suavizar el movimiento** si se interpolan todas las
  casillas. Solo se mueven la cabeza y la punta de la cola.
- **`.cargo/config.toml` y `rust-toolchain.toml` son de este PC.** Apuntan a un enlazador
  instalado aquí. Están en `.gitignore` a propósito: no los borres ni los subas.
- **En Linux sin tarjeta de sonido** aparece un `panic` del hilo de audio. El juego sigue.
- **Los hashes de la galería pueden cambiar de una máquina a otra.** No se ha comprobado que Windows
  y Linux con Xvfb dibujen igual. Genera `shots/base` y `shots/new` en la misma máquina; si la base
  viene de otra, regénerala desde el commit con que empezó la fase.
- **El hook de commit no corre si no es ejecutable en git.** Git avisa «hook was ignored». Comprueba
  con `git ls-files -s .githooks/pre-commit`: debe mostrar `100755`.
- **Clippy más nuevo marca `chunks_exact_mut(4)`.** Desde clippy 1.100 (Windows de Rares) avisa de
  `chunks_exact_mut` con tamaño constante y `-D warnings` falla. Usa un bucle con índices.
- **Avisos en la consola de la web que no son fallos.** «Plugin … is not used in the rust code»
  (también `snake_record`, porque se importa desde `env`), «AudioContext … gesto del usuario» hasta
  la primera tecla, y un `glBindTexture … deleted texture` que sale una vez al arrancar.
- **`eprintln!` no llega a la consola del navegador.** Usa `miniquad::error!` o `info!` y pasa los
  valores como argumentos: con `{nombre}` dentro del texto y sin argumentos no se sustituye.
- **`cfg(windows)` dentro de `build.rs` es la máquina que compila, no la de destino.** Al compilar la
  web en Windows se cumple. Por eso `build.rs` mira también `CARGO_CFG_TARGET_OS`.
- **`winresource` no encuentra `windres` en este PC.** Con windows-gnu usa `windres.exe` y `ar.exe` del
  `PATH`. Aquí los pone el paquete WinLibs de winget, no el w64devkit de `.cargo/config.toml`. Si
  faltan, abre otra terminal o apunta las variables `WINDRES` y `AR` a esos programas.
- **El Explorador enseña un icono viejo o genérico.** Guarda los iconos en caché por ruta. Copia el
  `.exe` a otra carpeta o cámbiale el nombre.
- **`shots.sh` dice IGUAL tras un cambio que se ve.** La copia base y la rama comparten carpeta de
  compilación. No pongas `target-dir` en `.cargo/config.toml`.
