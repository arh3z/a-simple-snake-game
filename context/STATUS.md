# Estado

## Ahora

- **Fase:** terminado. Fases 0 a 6 y cambios C1 a C3 fusionados en `main` (473cc0e).
- **Versión:** v1.0.0 publicada; v1.1.0 revisada (`context/REVIEW.md`), pendiente de etiquetar.
- **Rama:** `review-20261220-v1.1.0`, pull request «Final review».
- **Siguiente tarea:** ninguna del plan. Publicar v1.1.0 con `/forge-review v1.1.0` tras el merge.
- **Bloqueos:** ninguno.
- **Pendiente de Rares:** probar en el juego C2 y C3, mirar el `snake.exe` de la v1.1.0 cuando salga
  y el GIF del README (`docs/play.gif`).

## Situación del proyecto

El núcleo está en `core/` (`snake-core`, sin dependencias): `World`, `Rules`, `Rng`, `Cell` y `Dir`.
`src/app.rs` es el único que avanza el mundo; `src/view/` solo dibuja y no recibe `&mut`;
`src/fx.rs` reacciona a eventos; `src/input.rs` lee teclas; `src/gallery.rs` escribe las capturas;
`src/audio.rs` genera los sonidos, `src/record.rs` guarda el récord y `src/icon.rs` pone el icono de
la ventana, `src/icon_art.rs` dibuja el icono sin macroquad, y `build.rs` con `build/ico.rs` mete el
icono en `snake.exe` (solo en Windows). `src/main.rs` tiene menos de 100 líneas. Los tests de reglas
y la partida de referencia están en `core/tests/`. La versión web está en `web/` y se publica en
GitHub Pages con cada push a `main`; las etiquetas `v*` publican `snake.exe`.

## Últimas sesiones

Máximo cinco, la más reciente arriba. Formato:

```text
### AAAA-MM-DD · modelo · fase
Hecho: tareas y commits.
Comprobado: qué se ejecutó y con qué resultado.
Pendiente: lo que queda a medias, dudas para Rares.
```

### 2026-12-20 · Claude Sonnet 5.5 · revisión final v1.1.0

Hecho: auditoría del proyecto entero y `context/REVIEW.md`. Sin cambios de código.
Comprobado: `check.sh` en verde (28 tests); release y wasm32 compilan; CI y Web en verde; Pages y
enlaces responden 200.
Pendiente: etiquetar v1.1.0 tras el merge, si Rares dice que sí.

### 2026-12-20 · Claude Sonnet 5.5 · cambios C1 a C3

Hecho: mejoras menores del auditor, reinicio con cualquier tecla tras morir y lengua irregular, en
`phase-6` (PR #9). Rares confirmó 4.7 y 5.4.
Comprobado: `bash .forge/check.sh` en verde; tests nuevos vistos fallar antes de implementar.
Pendiente: que Rares pruebe en el juego el reinicio y la lengua.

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
