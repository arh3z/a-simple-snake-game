# Estado

## Ahora

- **Fase:** 1, extraer el núcleo. Tareas 1.1 a 1.3 hechas en `phase-1`, sin subir.
- **Rama:** `phase-1`, creada desde `main` (9aed0bf).
- **Siguiente tarea:** 2.1
- **Bloqueos:**
  - Comprobar en Windows `cargo fmt`, `clippy` y `cargo test --workspace`, y la galería contra
    `shots/base` regenerada desde `9aed0bf`. Aquí se comprobó en Linux.
  - Las partículas ya no gastan números del mismo generador que las manzanas. La partida de
    referencia cambió una sola vez, como indica `SPEC.md`.

## Situación del proyecto

El núcleo está en `core/` (`snake-core`, sin dependencias): `World`, `Rules`, `Rng`, `Cell` y `Dir`.
`src/main.rs` usa `World` y tiene su propio `Rng` para las partículas. Los tests de reglas y la partida
de referencia están en `core/tests/`. Todavía no hay `app.rs`, `view/` ni versión web.

## Últimas sesiones

Máximo cinco, la más reciente arriba. Formato:

```text
### AAAA-MM-DD · modelo · fase
Hecho: tareas y commits.
Comprobado: qué se ejecutó y con qué resultado.
Pendiente: lo que queda a medias, dudas para Rares.
```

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
