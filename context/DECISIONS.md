# Decisiones

Solo se añaden, la más reciente arriba. Si una deja de valer, no la borres: escribe otra que la
sustituya. Formato: fecha, decisión, motivo y qué se descartó.

### 2026-12-20 · La lengua sale en momentos irregulares

Lo pide Rares. Una salida de 0,1 s en cada tramo de 0,7 s, en un momento que sale de mezclar el
número del tramo. Depende solo de `world_time`, así que las capturas siguen siendo repetibles y la
vista no guarda estado. Se descartó usar `Rng`: habría que darle estado a la vista.

### 2026-12-20 · Tras morir, cualquier tecla reinicia

Lo pide Rares. `M` queda fuera para poder silenciar sin empezar otra partida. Solo en `GameOver`: al
ganar siguen siendo `Enter`, espacio o `R`, y durante los 0,6 s del choque no cambia nada. Sin clics
de ratón: el juego se maneja con teclado.

### 2026-12-20 · El icono del ejecutable se genera en `build.rs` con `winresource`

Rares autoriza `winresource` como dependencia de compilación solo en Windows. Motivo: el Explorador
solo lee iconos que estén dentro del `.exe`. Va sin opciones por defecto, porque `toml` solo sirve
para leer ajustes de `Cargo.toml` que no usamos. Se descartó subir un `.ico`: sería una copia del
dibujo y un archivo de imagen en el repositorio. Las cuatro imágenes van sin comprimir, sin PNG, para
no necesitar otra dependencia.

### 2026-12-20 · Los colores del icono se repiten en `icon_art.rs`

Motivo: `theme.rs` usa el `Color` de macroquad y `build.rs` no puede depender de él. Un test exige que
los dos juegos de colores sean iguales.

### 2026-12-20 · El proyecto usa `.forge/` y Haiku sube ramas

Sustituye a «lo hace Rares» de `AGENTS.md`: `/forge-phase` sube `phase-N` y abre el pull request. El
merge sigue siendo de Rares, y las etiquetas solo se crean en `/forge-review` con su sí.

### 2026-12-19 · Las partículas tienen su propio azar; los reinicios derivan la semilla

Motivo: con un solo generador, un efecto visual cambiaba la manzana siguiente. Cada reinicio usa
la semilla anterior con un paso lineal (`next_seed`), así la partida es reproducible desde el
arranque. Se descartó reutilizar el generador del mundo: cambiaría las partidas al reiniciar.

### 2026-12-19 · El repositorio es público al llegar a la fase 5

Hasta entonces es privado. Motivo: enseñarlo cuando ya tenga tests, estructura y enlace para jugar.

### 2026-12-19 · Se quitan `--screenshot`, `--self-test` y `mechanics.json`

Motivo: solo servían a la herramienta con la que se generó la primera versión. Los tests y
`--gallery` cubren lo mismo y mejor. El self-test además aprobaba con las reglas rotas.

### 2026-12-19 · Versión web en GitHub Pages, solo con teclado

Motivo: un enlace jugable vale más que una descarga. Se descartan los controles táctiles.

### 2026-12-19 · La velocidad sigue una curva en lugar de una recta con tope

Motivo: ahora llega al máximo en la manzana 22 de 397 y la dificultad se acaba ahí.

### 2026-12-19 · Sonidos generados en código

Motivo: el juego no usa archivos de imagen ni de fuente, y así tampoco de sonido.

### 2026-12-19 · Dos crates, no uno

`snake-core` no depende de nada. Motivo: el compilador impide mezclar reglas con dibujo, y los
tests no necesitan ventana.

### 2026-12-19 · Se mantienen Rust y macroquad

Motivo: con una serpiente y una manzana, Bevy, Godot o un ECS añaden más de lo que resuelven.

### 2026-12-19 · Los reinicios usan `seeds.next_u32()`

Sustituye al paso lineal de la fase 1. Motivo: lo pide `SPEC.md` y el generador ya está en `App`.
Solo cambian las partidas posteriores a la primera; la partida de referencia no cambia.

### 2026-12-19 · El arrastre de las partículas va por segundo

Motivo: a 30 y 144 FPS las partículas recorrían distinto, y la tarea 3.2 lo exige. Se separa
`world_time` (se detiene en pausa) de `time` (sigue para el texto).

### 2026-12-19 · El récord lo guarda `main.rs`, no `App`

Motivo: `App` no hace entrada y salida de archivos, así que sus tests no escriben en el disco.

### 2026-12-19 · Sonidos en un WAV de memoria, con el feature `audio` de macroquad

Motivo: no hay archivos de sonido en el proyecto. `macroquad` 0.4 tiene la opción `audio`; no se
añade ninguna dependencia.

### 2026-12-19 · La pantalla de choque congela el tablero

Motivo: 0,6 s dan tiempo a ver dónde se chocó la serpiente antes del panel. El tablero no avanza y
`Enter` no hace nada, para no empezar una partida sin querer.

### 2026-12-19 · El icono se dibuja en código

Motivo: el juego no tiene archivos de imagen. Un icono de 16, 32 y 64 px se genera con las mismas
reglas que el resto de los gráficos.

### 2026-12-19 · La vista fija una cámara en píxeles lógicos

Motivo: la ventana web se escala con CSS, y el juego tiene que dibujarse igual a cualquier tamaño.
Los textos usan `camera_font_scale` para no perder nitidez.

