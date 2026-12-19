# Estado

## Ahora

- **Fase:** 0 terminada en la rama `phase-0`, pendiente de revisión de Rares (la clippy de Windows es 1.100 y ya se corrigió un aviso)
- **Rama:** `phase-0` (commits locales, sin subir)
- **Siguiente tarea:** 1.1, cuando `phase-0` esté en `main` y exista `phase-1`
- **Bloqueos:**
  - La fase 0 se comprobó en Linux con Rust 1.97, no en Windows. Antes de fusionar, Rares ejecuta
    `cargo fmt --all --check`, `cargo clippy` y `cargo test` en Windows.
  - `shots/base` se generó en Linux con Xvfb. Para comparar en Windows, genera `shots/base` desde el
    commit de la tarea 0.5 y `shots/new` desde `phase-0`.
  - `actions/checkout@v7` en `ci.yml` no está verificado: la API de GitHub no estaba accesible desde
    la sesión. Comprobarlo en la primera ejecución de CI.

## Situación del proyecto

El juego sigue en `src/main.rs`, que tiene ahora 8 tests de reglas y el test de la partida de
referencia (`cargo test` no abre ventana). `--gallery <carpeta>` sustituye a `--screenshot` y
`--self-test`. `MECHANICS.md` está en inglés; `mechanics.json` se borró. Todavía no hay `core/` ni
versión web.

## Últimas sesiones

Máximo cinco, la más reciente arriba. Formato:

```text
### AAAA-MM-DD · modelo · fase
Hecho: tareas y commits.
Comprobado: qué se ejecutó y con qué resultado.
Pendiente: lo que queda a medias, dudas para Rares.
```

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
