# Plan

Una rama y un pull request por fase. Un commit por tarea. El detalle de cada tarea está en
`SPEC.md`, con el mismo número. Las tareas `[Rares]` las hace Rares; el resto, `/forge-phase`.

## Fase 0: red de seguridad

- [x] 0.1 Formato y avisos de clippy
- [x] 0.2 Semilla desde fuera: `Game::new(seed)`
- [x] 0.3 Tests de las reglas actuales
- [x] 0.4 Partida de referencia con piloto automático
- [x] 0.5 Capturas opacas y opción `--gallery`
- [x] 0.6 Quitar `--screenshot`, `--self-test` y el código de Windows
- [x] 0.7 Integración continua
- [x] 0.8 Documentación al día

**Terminada cuando:** `cargo test` pasa sin abrir ventana y falla si se quitan las paredes o el
choque con el cuerpo. La galería es idéntica antes y después de la tarea 0.6.

## Fase 1: extraer el núcleo

- [x] 1.1 Crear `core/` con `Cell`, `Dir`, `Rules` y `Rng`
- [x] 1.2 `World` con sus tests
- [x] 1.3 `Game` usa `World`; las partículas tienen su propio azar

**Terminada cuando:** pasan los tests de `core/`, `cargo tree -p snake-core` muestra una sola
línea y la galería coincide con `shots/base`.

## Fase 2: separar la presentación

- [x] 2.1 `view/` y `theme.rs`
- [x] 2.2 `app.rs`: pantallas y reloj
- [x] 2.3 `fx.rs`: partículas y destello activados por eventos
- [x] 2.4 `input.rs` y `gallery.rs`; `main.rs` queda en menos de 100 líneas
- [x] 2.5 Test de los textos del marcador

**Terminada cuando:** la galería es idéntica a `shots/base` y en `view/` no aparece `&mut`.

## Fase 3: corregir los tres fallos visuales

- [x] 3.1 Destello dorado al ganar
- [x] 3.2 Partículas independientes de los FPS
- [x] 3.3 La pausa congela los efectos

**Terminada cuando:** cada corrección tiene su test y en la galería solo cambia `paused.png`.

## Fase 4: sensación de juego

- [x] 4.1 Movimiento suave
- [x] 4.2 Pausa de 0,6 s antes del panel final
- [x] 4.3 Sonido y tecla `M`
- [x] 4.4 Récord guardado
- [x] 4.5 Nueva curva de velocidad
- [x] 4.6 Documentación al día
- [x] 4.7 [Rares] Juega y da el visto bueno a la curva y los sonidos (confirmado el 2026-12-20)

**Terminada cuando:** el récord sobrevive a cerrar y abrir, y la tarea 4.7 está hecha.

## Fase 5: publicar

- [x] 5.1 Escalar el juego a la ventana
- [x] 5.2 Página web
- [x] 5.3 Publicación automática: web y ejecutable
- [x] 5.4 [Rares] Ver el icono de la ventana en la barra de tareas (confirmado el 2026-12-20)
- [x] 5.5 README en inglés
- [x] 5.6 Rares publica el repositorio y la versión 1.0.0

**Terminada cuando:** otra persona abre el enlace y juega, o descarga el `.exe`, sin instalar Rust.

## Fase 6: icono de `snake.exe` en el Explorador

- [x] 6.1 Separar el dibujo del icono de macroquad
- [x] 6.2 Escribir el formato `.ico`
- [x] 6.3 `build.rs` mete el icono en `snake.exe`
- [x] 6.4 Comprobar Windows (MSVC) en la integración continua
- [x] 6.5 Versión 1.1.0 y documentación
- [x] 6.6 [Rares] Ver el icono en el Explorador (confirmado por Rares el 2026-12-20, antes de publicar
  la v1.1.0)

**Terminada cuando:** `exe_contains_every_size` pasa en este PC (windows-gnu) y en el trabajo
`windows` de GitHub Actions (MSVC), las cinco capturas son iguales y no hay archivos de imagen nuevos
en el repositorio. Rares confirmó la 6.6 antes del merge.

## Cambios

- [x] C1 Aplicar las mejoras menores del auditor de la fase 6
- [x] C2 Reiniciar con cualquier tecla tras morir
- [x] C3 Lengua a intervalos irregulares
