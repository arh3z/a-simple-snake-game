# Especificación

Los números de tarea coinciden con `PLAN.md`. Los valores esperados salen de ejecutar prototipos,
no de calcularlos a mano: si no coinciden, el error está en la implementación.

## Común a todas las fases

Estructura final. Cada fase crea solo su parte.

```text
Cargo.toml              paquete snake + [workspace] members = ["core"]
core/
  Cargo.toml            paquete snake-core, sin dependencias
  src/lib.rs            solo mod y pub use
  src/grid.rs           Cell, Dir
  src/rules.rs          Rules
  src/rng.rs            Rng
  src/world.rs          World, Status, Event, Death
  tests/rules.rs        casos de la tarea 0.3
  tests/full_game.rs    partida de referencia
src/
  main.rs               ventana, opciones y modo (menos de 100 líneas)
  app.rs                App, Screen y reloj
  input.rs              Actions y read_actions()
  fx.rs                 partículas y destello
  audio.rs              fase 4
  record.rs             fase 4
  gallery.rs            opción --gallery
  icon.rs               icono de la ventana (fase 5)
  icon_art.rs           dibujo del icono, sin macroquad (fase 6)
  view/mod.rs           draw(): orden de dibujo
  view/theme.rs         medidas de pantalla y colores
  view/board.rs  view/snake.rs  view/hud.rs  view/panels.rs
build.rs                mete el icono en snake.exe (fase 6)
build/ico.rs            formato .ico, sin dependencias (fase 6)
tests/icon.rs           tests del .ico y del ejecutable (fase 6)
web/                    fase 5: index.html y mq_js_bundle.js
.github/workflows/      ci.yml en la fase 0; web.yml y release.yml en la fase 5
.forge/                 comprobaciones y capturas
```

**Dependencias permitidas:** `macroquad` 0.4 con `audio` y `snake-core`. Desde la fase 6, además,
`winresource` 0.1.34 sin sus opciones por defecto, como dependencia de compilación y solo en Windows.

`shots/base` guarda la galería de referencia y `shots/new` la recién generada. Ninguna de las dos
se sube a git. Desde la fase 6 las genera `bash .forge/shots.sh`, y no hace falta renovar nada a
mano. En las fases anteriores, cuando una tarea dice «renueva `shots/base`», copia `shots/new` encima después de
mirar las imágenes.

---

## Fase 0: red de seguridad

Todo ocurre en `src/main.rs`. No se mueve código a otros archivos.

### 0.1 Formato y avisos

`cargo fmt` y el único aviso de clippy (un `if` que se puede unir a su `match`). Ningún otro cambio.

### 0.2 Semilla desde fuera

`Game::new(seed: u64)` con `rng: (seed ^ 0x9E37_79B9_7F4A_7C15) | 1`. Al jugar, la semilla es
`(macroquad::miniquad::date::now() * 1000.0) as u64`. Los demás modos usan siempre 42.

### 0.3 Tests de reglas

En `#[cfg(test)] mod tests`. La serpiente se escribe con la cabeza primero.

| Caso | Serpiente y dirección | Manzana | Acción | Resultado |
| --- | --- | --- | --- | --- |
| Pared | (19,10) (18,10) (17,10), derecha | (0,0) | un paso | Muere por `Wall`; la cabeza sigue en (19,10) |
| Mordisco | (5,5) (5,6) (6,6) (6,5) (7,5), arriba | (0,0) | derecha, un paso | Muere por `SelfBite` |
| Cola que se aparta | (5,5) (5,6) (6,6) (6,5), arriba | (0,0) | derecha, un paso | Sigue viva; cabeza en (6,5) |
| Giro inverso | (10,10) (9,10) (8,10), derecha | (0,0) | izquierda, un paso | Se ignora; cabeza en (11,10) |
| Cola de giros | continúa el caso anterior | (0,0) | arriba, izquierda, abajo y tres pasos | El tercer giro se descarta; cabeza en (9,9) |
| Comer | (10,10) (9,10) (8,10), derecha | (11,10) | un paso | Longitud 4, 10 puntos, 1 manzana |

Velocidad, con tolerancia 1e-5:

| Manzanas | 0 | 1 | 10 | 21 | 22 | 397 |
| --- | --- | --- | --- | --- | --- | --- |
| Segundos por casilla | 0.140 | 0.1365 | 0.105 | 0.0665 | 0.065 | 0.065 |

Comprobación: anula la comprobación de paredes y ejecuta los tests; debe fallar «Pared». Haz lo
mismo con el choque con el cuerpo; debe fallar «Mordisco». Deshaz ambos cambios.

### 0.4 Partida de referencia

Un piloto recorre todo el tablero en bucle y siempre gana. Antes de cada paso se pide el giro
`lap(cabeza)`.

```rust
fn lap(c: (i32, i32)) -> (i32, i32) {
    match c {
        (0, 0) => (1, 0),
        (0, _) => (0, -1),
        (x, y) if y % 2 == 0 => if x < GRID_W - 1 { (1, 0) } else { (0, 1) },
        (x, y) => if x > 1 || y == GRID_H - 1 { (-1, 0) } else { (0, 1) },
    }
}
```

El test crea `Game::new(seed)`, llama a `start_run()` y avanza con `queue_dir` y `tick` hasta
ganar. Siempre termina en `Won`, con 3970 puntos y longitud 400.

| Semilla | Primera manzana tras `start_run()` | Pasos hasta ganar |
| --- | --- | --- |
| 1 | (9,13) | 38719 |
| 7 | (10,5) | 39413 |
| 42 | (8,11) | 40899 |

### 0.5 Capturas opacas y galería

`save_png` copia la imagen y pone a 255 el cuarto byte de cada píxel antes de guardar.

`--gallery <carpeta>` guarda `title`, `playing`, `paused`, `gameover` y `won` en PNG:

- `title`: juego recién creado con semilla 42.
- Las demás parten de una partida iniciada con serpiente (10,10) (9,10) (8,10) (8,11) (8,12)
  (9,12), manzana en (15,5), 3 manzanas comidas, 30 puntos, récord 70 y su intervalo de velocidad.
- `gameover`: serpiente (19,10) (18,10) (17,10) y un paso contra la pared.
- `won`: se fija el estado `Won`.
- Todas menos `playing` esperan 60 fotogramas de `FIXED_DT`, para que no queden partículas ni
  destello.
- Dibuja tres fotogramas antes de capturar.

Comprobación: ejecútala dos veces; los cinco hashes deben coincidir. Guarda el resultado en
`shots/base`.

### 0.6 Quitar las herramientas antiguas

Elimina `--screenshot`, `--self-test`, `run_screenshot`, `run_self_test`, `json_escape`,
`write_text`, los dos `mod win`, `HudReport` con todos sus usos y `HUD_H`. Las funciones de dibujo
pasan a recibir `&self`.

Comprobación: la galería es idéntica a `shots/base` y en el proyecto no queda la palabra `unsafe`.

### 0.7 Integración continua

`.github/workflows/ci.yml`:

```yaml
name: CI
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
        with: { components: "rustfmt, clippy" }
      - run: sudo apt-get update && sudo apt-get install -y libasound2-dev
      - run: cargo fmt --all --check
      - run: cargo clippy --workspace --all-targets -- -D warnings
      - run: cargo test --workspace
```

`libasound2-dev` hace falta desde la fase 4; se deja puesto ya. Se comprueba cuando Rares sube la
rama.

### 0.8 Documentación

- Reescribe `MECHANICS.md` en inglés como ficha del juego: tablero, movimiento, puntuación,
  colisiones, flujo y controles. Sin columna «Source», sin la introducción y sin los apartados
  «Tool modes» y «Open unknowns».
- Borra `mechanics.json`.
- En `README.md`, cambia «Other modes» por `--gallery` y quita «Build notes».

---

## Fase 1: extraer el núcleo

`core/` contiene las reglas. No menciona macroquad, colores, píxeles ni tiempo transcurrido.

### 1.1 y 1.2 Contrato

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell { pub x: i32, pub y: i32 }
pub enum Dir { Up, Down, Left, Right }              // delta(), opposite()
pub enum Death { Wall, SelfBite }
pub enum Status { Running, Dead(Death), Won }
pub enum Event { Ate { at: Cell }, Died { at: Cell, cause: Death }, Won }

pub struct Rules {                                  // Default = valores actuales
    pub width: i32, pub height: i32,                // 20, 20
    pub start_len: usize, pub max_queued: usize,    // 3, 2
    pub points_per_food: u32,                       // 10
    pub base_interval: f32, pub min_interval: f32,  // 0.140, 0.065
    pub interval_step: f32,                         // 0.0035
}
impl Rules { pub fn interval(&self, eaten: u32) -> f32; }

impl World {
    pub fn new(rules: Rules, seed: u64) -> Self;
    pub fn with_state(rules: Rules, seed: u64, snake: &[Cell], dir: Dir,
                      food: Cell, eaten: u32) -> Self;   // tests y galería
    pub fn steer(&mut self, dir: Dir);
    pub fn step(&mut self) -> Vec<Event>;
    // solo lectura: snake() dir() food() eaten() score() status()
    //               vacated() step_interval() rules()
}
```

Comportamiento de `step()`, en este orden:

1. Si la partida no está en `Running`, devuelve una lista vacía.
2. Saca un giro de la cola, si lo hay, y calcula la casilla siguiente.
3. Fuera del tablero: `Died` con causa `Wall`. La serpiente no se mueve y `at` es la casilla de la
   cabeza.
4. Sobre el cuerpo: `Died` con causa `SelfBite`. La última casilla no cuenta, salvo que en ese paso
   se coma.
5. Avanza. Sin comer, quita la cola y guarda esa casilla en `vacated`.
6. Comiendo, crece, pone `vacated` a `None`, suma una manzana y elige la siguiente. Devuelve `Ate`.
7. Si no quedan casillas libres, `food()` pasa a `None`, el estado a `Won`, y devuelve `Ate`
   seguido de `Won`.

Azar: `Rng` es el xorshift actual, con la misma mezcla de semilla, y ofrece `next_u32()` y
`next_f32()`. `World` solo lo usa para elegir manzana: lista las casillas libres fila a fila y toma
`next_u32() as usize % libres.len()`.

Los tests de las tareas 0.3 y 0.4 se trasladan a `core/tests/`. La partida de referencia cambia una
sola vez, porque las partículas dejan de gastar números aleatorios:

| Semilla | Primera manzana de `World::new` | Pasos hasta ganar |
| --- | --- | --- |
| 1 | (6,1) | 40557 |
| 7 | (7,1) | 38658 |
| 42 | (16,0) | 40449 |

### 1.3 `Game` usa `World`

`Game` contiene un `World` en lugar de sus propios campos de reglas. Las partículas usan un `Rng`
aparte. El título muestra el `World` creado con la semilla recibida, para que `title.png` no cambie.

---

## Fase 2: separar la presentación

Se reparte el código en archivos sin cambiar nada de lo que se ve.

```rust
pub enum Screen { Title, Playing, Paused, GameOver, Won }

pub struct App {
    pub world: World, pub screen: Screen, pub best: u32,
    pub fx: Fx, pub clock: f32, pub time: f32, seeds: Rng,
}
impl App {
    pub fn new(seed: u64, best: u32) -> Self;   // seeds = Rng::new(!seed)
    pub fn update(&mut self, dt: f32, actions: &Actions);
}

pub fn draw(app: &App);                          // view/mod.rs
```

Solo `app.rs` llama a `step()`, y pasa cada evento a `fx`:

```rust
self.clock += dt;
while self.screen == Screen::Playing && self.clock >= self.world.step_interval() {
    self.clock -= self.world.step_interval();
    for event in self.world.step() { self.on_event(event); }
}
```

- Cada partida nueva es un `World::new(Rules::default(), seeds.next_u32() as u64)`.
- Una flecha en el título empieza la partida y además gira, como ahora.
- 2.5: `view/hud.rs` ofrece `labels(app: &App) -> Labels` con los cuatro textos, y el dibujo los
  usa. El test comprueba que tras comer una manzana valen `10`, `10`, `LENGTH 4` y `SPEED 1.0x`.

---

## Fase 3: corregir los tres fallos visuales

| Tarea | Fallo | Cambio | Test |
| --- | --- | --- | --- |
| 3.1 | Destello rojo al ganar | `Flash { color, peak, left, total }`, con opacidad `peak * left / total`. Comer: verde, 0.055, 0.12 s. Morir: rojo, 0.20, 0.35 s. Ganar: `C_GOLD`, 0.20, 0.35 s | Tras `Won`, el color del destello es `C_GOLD` |
| 3.2 | Partículas según los FPS | `vel *= 0.94f32.powf(dt * 60.0)` | Con 100 px/s y 0.45 s de vida recorre entre 21 y 24 px a 30, 60 y 144 FPS |
| 3.3 | La pausa no congela los efectos | En `Paused` no se llama a `fx.update`. Un `world_time` que se detiene en pausa mueve la lengua y el pulso de la manzana; `time` sigue para el texto que parpadea | Una partícula no cambia de posición tras 30 fotogramas en pausa |

Renueva `shots/base`. Solo puede cambiar `paused.png`.

---

## Fase 4: sensación de juego

### 4.1 Movimiento suave

`App::alpha()` vale `clock / step_interval()`, limitado entre 0 y 1, en `Playing` y `Paused`. En las
demás pantallas vale 1. Solo se deslizan la cabeza y la punta de la cola; las casillas intermedias
se quedan en su centro.

```rust
// (point, t) from head to tail; t drives width and colour
let n = snake.len();
let denom = n.max(2) as f32 - 1.0;
path.push((centre(1).lerp(centre(0), alpha), 0.0));
for i in 1..n {
    path.push((centre(i), (i as f32 - 1.0 + alpha) / denom));
}
if let Some(cell) = world.vacated() {
    path.push((cell_center(cell).lerp(centre(n - 1), alpha), 1.0));
}
```

El dibujo recorre `path` en lugar de la serpiente, con los mismos grosores y colores. Ojos y lengua
parten de `path[0]`.

### 4.2 Ver el choque

Nueva pantalla `Screen::Ending { left: f32 }` de 0.6 s entre morir o ganar y su panel. Durante ese
tiempo los efectos siguen, `R` reinicia y `Enter` no hace nada.

### 4.3 Sonido

Opción `audio` de macroquad. Los sonidos se generan en código: WAV PCM mono de 16 bits a 22 050 Hz,
volumen 0.35 y caída lineal en cada nota, cargados con `load_sound_from_bytes`.

| Evento | Notas, una detrás de otra |
| --- | --- |
| `Ate` | 520 Hz durante 0.05 s; 780 Hz durante 0.07 s |
| `Died` | 220 Hz durante 0.12 s; 130 Hz durante 0.22 s |
| `Won` | 523, 659, 784 y 1047 Hz, 0.12 s cada una |

La tecla `M` silencia y se añade a la ayuda del pie. La galería no carga sonidos. Si un sonido no
carga, el juego sigue sin él.

### 4.4 Récord

`record.rs` ofrece `load() -> u32` y `save(best: u32)`. Se guarda cada vez que mejora.

- Windows: `%APPDATA%\snake\best.txt`. Otros sistemas: `$HOME/.local/share/snake/best.txt`.
- Si el archivo no existe o está dañado, devuelve 0. Si no se puede escribir, avisa con `eprintln!`
  y sigue.
- Web: dos funciones externas, definidas en el `index.html` de la tarea 5.2.

```rust
#[cfg(target_arch = "wasm32")]
extern "C" {
    fn snake_best_load() -> u32;
    fn snake_best_save(best: u32);
}
```

### 4.5 Dificultad

`Rules` cambia `interval_step` por `interval_decay: 0.985`, y el intervalo con `n` manzanas pasa a
ser `0.065 + 0.075 * 0.985^n`.

| Manzanas | 0 | 22 | 50 | 100 | 200 | 397 |
| --- | --- | --- | --- | --- | --- | --- |
| Segundos por casilla | 0.1400 | 0.1188 | 0.1002 | 0.0815 | 0.0687 | 0.0652 |
| Velocidad mostrada | 1.0x | 1.2x | 1.4x | 1.7x | 2.0x | 2.1x |

La partida de referencia no cambia: la velocidad no afecta a las reglas.

### 4.6 Documentación

`MECHANICS.md` y `README.md` recogen la curva, el récord guardado, el sonido y la tecla `M`.
Renueva `shots/base`.

---

## Fase 5: publicar

### 5.1 Escalar el juego

Hoy se dibuja en píxeles fijos y en una pantalla de portátil se cortaría. `view::draw` empieza
fijando esta cámara:

```rust
set_camera(&Camera2D {
    target: vec2(WIN_W as f32 / 2.0, WIN_H as f32 / 2.0),
    zoom: vec2(2.0 / WIN_W as f32, 2.0 / WIN_H as f32),
    ..Default::default()
});
```

Los textos pequeños pierden píxeles al reducirse; dibújalos con `camera_font_scale`. La galería
cambia en los bordes de las letras: renueva `shots/base`.

### 5.2 Página web

Copia `mq_js_bundle.js` de la carpeta `js/` de macroquad 0.4.16, la versión que fija `Cargo.lock`.
`web/index.html`:

```html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Snake</title>
<link rel="icon" href="data:,">
<style>
html,body{margin:0;height:100%;background:#0b0e12}
body{display:grid;place-items:center}
canvas{height:min(760px,100vh);aspect-ratio:660/760;outline:none}
</style>
</head>
<body>
<canvas id="glcanvas" tabindex="1"></canvas>
<script>var register_plugin;</script>
<script src="mq_js_bundle.js"></script>
<script>
miniquad_add_plugin({
  name: "snake_record", version: "1.0.0",
  register_plugin: (importObject) => {
    importObject.env.snake_best_load = () => {
      try { return Number(localStorage.getItem("snake.best")) || 0; } catch { return 0; }
    };
    importObject.env.snake_best_save = (best) => {
      try { localStorage.setItem("snake.best", String(best)); } catch {}
    };
  },
});
load("snake.wasm");
</script>
</body>
</html>
```

Compilar y probar en local:

```powershell
rustup target add wasm32-unknown-unknown
$env:RUSTFLAGS = "-C link-arg=--allow-undefined"
cargo build --release --target wasm32-unknown-unknown
$env:RUSTFLAGS = $null
Copy-Item target/wasm32-unknown-unknown/release/snake.wasm web/
python -m http.server 8000 --directory web
```

Comprobación: en `http://localhost:8000`, con una ventana de 900 × 600, se ve entero, no hay errores
en la consola y el récord se conserva al recargar.

### 5.3 Publicación automática

`.github/workflows/web.yml`:

```yaml
name: Web
on:
  push: { branches: [main] }
permissions: { contents: read, pages: write, id-token: write }
jobs:
  deploy:
    runs-on: ubuntu-latest
    environment: { name: github-pages, url: "${{ steps.deploy.outputs.page_url }}" }
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
        with: { targets: wasm32-unknown-unknown }
      - run: cargo build --release --target wasm32-unknown-unknown
        env: { RUSTFLAGS: "-C link-arg=--allow-undefined" }
      - run: cp target/wasm32-unknown-unknown/release/snake.wasm web/
      - uses: actions/upload-pages-artifact@v5
        with: { path: web }
      - id: deploy
        uses: actions/deploy-pages@v5
```

`.github/workflows/release.yml`:

```yaml
name: Release
on:
  push: { tags: ["v*"] }
permissions: { contents: write }
jobs:
  windows:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo build --release
      - run: gh release create $env:GITHUB_REF_NAME target/release/snake.exe --generate-notes
        env: { GH_TOKEN: "${{ github.token }}" }
```

### 5.4 Ejecutable de Windows

Al principio de `main.rs`, `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` quita
la consola solo en la versión final. El icono de la ventana se genera en código con `Conf::icon`
(16, 32 y 64 px); ahora sale el de miniquad.

### 5.5 README en inglés

En este orden: enlace para jugar y GIF, qué es en dos frases, controles, diagrama de los dos crates,
tres decisiones técnicas con su motivo, cómo compilar y probar, y cómo se usó la IA. El GIF lo graba
Rares; deja el hueco indicado.

---

## Fase 6: icono de `snake.exe` en el Explorador

El `snake.exe` de la v1.0.0 no lleva ningún icono dentro: `Conf::icon` solo cambia el de la ventana.
`build.rs` generará un `.ico` con el mismo dibujo y lo meterá en el ejecutable. No se añade ninguna
imagen al repositorio: el `.ico` se escribe en `OUT_DIR`, dentro de `target/`.

**Capturas:** iguales en todas las tareas (`bash .forge/shots.sh HEAD --same`).

### 6.1 Separar el dibujo del icono de macroquad

Archivos: `src/icon_art.rs` (nuevo), `src/icon.rs`, `src/main.rs` (`mod icon_art;`).

`build.rs` no puede usar macroquad, así que el dibujo pasa a `src/icon_art.rs`, sin ningún `use`:

- Constantes públicas de tipo `[f32; 3]`, con los valores de `theme.rs`:
  `BG = [0.043, 0.055, 0.071]`, `HEAD = [0.55, 0.98, 0.68]`, `TAIL = [0.10, 0.48, 0.29]`,
  `FOOD = [0.95, 0.25, 0.29]`.
- `pub fn render(size: usize) -> Vec<u8>` y sus funciones privadas, movidas desde `icon.rs` sin cambiar
  las cuentas: `BODY`, `APPLE`, `pixel`, `in_tile`, `distance_to_body` y `distance_to_segment`.
- `fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3]` y `fn bytes(c: [f32; 3]) -> [u8; 3]`, privadas,
  sustituyen a las que usaban `Color`.

En `src/icon.rs` quedan `icon()`, que no cambia, y los tests. Los dos tests actuales se conservan.
Test nuevo, `art_colours_match_the_theme`: `BG`, `HEAD`, `TAIL` y `FOOD` son iguales a los campos
`r`, `g` y `b` de `C_BG`, `C_HEAD`, `C_TAIL` y `C_FOOD`.

### 6.2 Escribir el formato `.ico`

Archivos: `build/ico.rs` y `tests/icon.rs` (nuevos). `build/ico.rs` no usa nada fuera de `std`:

- `pub fn encode(images: &[(usize, Vec<u8>)]) -> Vec<u8>`: el archivo completo. Cada imagen es
  `(lado, píxeles)`, con los píxeles como los da `render`: RGBA, por filas desde arriba.
- `pub fn dib(size: usize, rgba: &[u8]) -> Vec<u8>`: los bytes de una sola imagen.

Formato, con todos los números en little-endian:

| Parte | Bytes | Contenido |
| --- | --- | --- |
| Cabecera | 6 | `u16` 0, `u16` 1 (icono), `u16` número de imágenes |
| Entrada, una por imagen | 16 | `u8` ancho, `u8` alto (256 se escribe 0), `u8` 0, `u8` 0, `u16` 1, `u16` 32, `u32` longitud del `dib`, `u32` posición del `dib` en el archivo |
| `dib`: cabecera | 40 | `u32` 40, `u32` lado, `u32` 2 × lado, `u16` 1, `u16` 32 y 24 bytes a 0 |
| `dib`: color | lado × lado × 4 | BGRA, filas de abajo arriba |
| `dib`: máscara | lado × `lado.div_ceil(32) * 4` | 1 bit por píxel, filas de abajo arriba, primer píxel en el bit alto; 1 si el alfa es 0 |

Los `dib` van seguidos, en el mismo orden que las entradas. No uses PNG para el de 256.

`tests/icon.rs` incluye los dos archivos con `#[path = "../build/ico.rs"] mod ico;` y
`#[path = "../src/icon_art.rs"] mod icon_art;`. Tests, con los tamaños 16, 32, 48 y 256:

`ico_lists_the_four_sizes`: el archivo mide 285478 bytes y empieza por `0 0 1 0 4 0`.

| Entrada | Ancho escrito | Longitud | Posición |
| --- | --- | --- | --- |
| 16 | 16 | 1128 | 70 |
| 32 | 32 | 4264 | 1198 |
| 48 | 48 | 9640 | 5462 |
| 256 | 0 | 270376 | 15102 |

`drawing_has_the_expected_pixels`, en `render(256)`:

| Píxel (x, y) | Qué es | RGBA |
| --- | --- | --- |
| (0, 0) | esquina | 0, 0, 0, 0 |
| (128, 10) | fondo | 11, 14, 18, 255 |
| (64, 160) | cola | 26, 123, 74, 255 |
| (156, 89) | cerca de la cabeza | 138, 247, 171, 255 |
| (194, 184) | manzana | 242, 64, 74, 255 |

### 6.3 `build.rs` mete el icono en `snake.exe`

Archivos: `Cargo.toml`, `Cargo.lock`, `build.rs` (nuevo), `tests/icon.rs`.

En `Cargo.toml`, antes de `[profile.release]`:

```toml
[target.'cfg(windows)'.build-dependencies]
winresource = { version = "0.1.34", default-features = false }
```

`build.rs`, tal cual:

```rust
//! Gives `snake.exe` its icon. Other targets, such as the web build, need nothing.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/ico.rs");
    println!("cargo:rerun-if-changed=src/icon_art.rs");
    #[cfg(windows)]
    windows::embed_icon();
}

/// `cfg(windows)` is the machine that compiles; `CARGO_CFG_TARGET_OS` is where the game will run.
#[cfg(windows)]
mod windows {
    use std::{env, fs, path::Path};

    #[path = "../build/ico.rs"]
    mod ico;
    #[path = "../src/icon_art.rs"]
    mod icon_art;

    const SIZES: [usize; 4] = [16, 32, 48, 256];

    pub fn embed_icon() {
        if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
            return;
        }
        let images = SIZES.map(|size| (size, icon_art::render(size)));
        let out_dir = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
        let path = Path::new(&out_dir).join("snake.ico");
        fs::write(&path, ico::encode(&images)).expect("write snake.ico");
        winresource::WindowsResource::new()
            .set_icon(&path.to_string_lossy())
            .compile()
            .expect("embed the icon in snake.exe");
    }
}
```

Aquí `expect` es correcto: si el icono no se puede generar, la compilación debe fallar.

Test nuevo en `tests/icon.rs`, solo con `#[cfg(windows)]`: `exe_contains_every_size` lee el archivo
`env!("CARGO_BIN_EXE_snake")` y comprueba, para cada tamaño, que contiene seguidos todos los bytes de
`ico::dib(size, &icon_art::render(size))`.

Comprobaciones, además de `check.sh` y las capturas:

1. Quita la llamada `windows::embed_icon();` de `main` (pon `let _ = windows::embed_icon;` para que
   compile) y ejecuta `cargo test --test icon`: debe fallar solo `exe_contains_every_size`, con
   «16 px image missing from snake.exe». Deshaz el cambio.
2. `cargo build --release` termina sin errores.
3. La versión web sigue compilando:
   `RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release --target wasm32-unknown-unknown`.
4. `git status` no muestra ningún `.ico`.

### 6.4 Comprobar Windows (MSVC) en la integración continua

Archivo: `.github/workflows/ci.yml`. El ejecutable que se publica lo compila MSVC, que usa otro
compilador de recursos (`rc.exe`), y hoy eso solo se prueba al publicar. Añade este trabajo después
de `test`, sin tocar lo demás:

```yaml
  windows:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo test --workspace
      - run: cargo build --release
```

Solo se puede comprobar con la rama subida. Tras abrir el pull request, mira
`gh run list --branch phase-6` hasta que termine: los trabajos `test` y `windows` deben salir en
verde. Si `windows` falla, lee `gh run view <id> --log-failed` y corrígelo en la misma rama, sin
quitar el test. Si no se arregla, aplica la regla 9 de `AGENTS.md`.

### 6.5 Versión 1.1.0 y documentación

- `Cargo.toml`: `version = "1.1.0"` en el paquete `snake`; `Cargo.lock` cambia al compilar. Windows
  muestra esa versión en las propiedades de `snake.exe`. `core/Cargo.toml` no cambia.
- `README.md`, en «Everything is procedural», detrás de «The art, the icon and the three sounds are
  generated in code.», añade: «`build.rs` draws the same icon into `snake.exe`, so Explorer shows it
  too.»
- `context/STATUS.md`, «Situación del proyecto»: `src/icon_art.rs`, `build.rs` y `build/ico.rs`.

### 6.6 [Rares] Ver el icono en el Explorador

Después del merge, publica con `/forge-review v1.1.0`. Descarga el `snake.exe` de la v1.1.0 en una
carpeta nueva y mírala en el Explorador con iconos pequeños, medianos y muy grandes: debe verse la
serpiente verde con la manzana roja sobre fondo oscuro. Si sale un icono genérico, cambia el nombre
del archivo: el Explorador guarda en caché los iconos por ruta. De paso, al abrirlo, mira el icono de
la barra de tareas (5.4).

**Terminada cuando:** lo mismo que en `PLAN.md`.

---

## Qué está comprobado

- **Ejecutado en Linux con Rust 1.97:** los valores de los tests, la galería repetible y su igualdad
  tras la tarea 0.6, el núcleo, el movimiento suave, la cámara, la carga del sonido de comer y la
  versión web con récord en Chrome.
- **Sin ejecutar:** el enlazado con sonido en Windows, los tres flujos de GitHub, los textos con
  `camera_font_scale`, el icono y cómo suenan los efectos.
- **Fase 6, ejecutado en el Windows de Rares** con un prototipo fuera del repositorio (Rust 1.100.1,
  windows-gnu, winresource 0.1.34): clippy sin avisos; 13 + 3 + 8 + 1 tests; `render` da los mismos
  píxeles que el código actual en 16, 32, 48, 64 y 256; las cinco capturas iguales; el fallo del test
  al quitar la llamada; la versión release y la de wasm32 compilan. Windows extrae del `snake.exe`
  release los cuatro tamaños y se miraron; del `snake.exe` de la v1.0.0 no extrae ninguno.
- **Fase 6, sin ejecutar:** la compilación con MSVC (este PC no tiene `rc.exe`; lo comprueba la 6.4),
  la compilación en Linux con `build.rs` (la comprueban los trabajos `test` y Web) y cómo se ve en el
  Explorador (6.6).
