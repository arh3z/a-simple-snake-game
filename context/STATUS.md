# Estado

## Ahora

- **Fase:** 0, red de seguridad
- **Rama:** `phase-0`
- **Siguiente tarea:** 0.8
- **Bloqueos:** ninguno. `shots/base` se generó en la nube (Linux + Xvfb); hay que regenerarla en Windows antes de comparar.

## Situación del proyecto

Todo el juego está en `src/main.rs` (1013 líneas) y funciona. Todavía no hay tests, ni `core/`,
ni versión web.

## Últimas sesiones

Máximo cinco, la más reciente arriba. Formato:

```text
### AAAA-MM-DD · modelo · fase
Hecho: tareas y commits.
Comprobado: qué se ejecutó y con qué resultado.
Pendiente: lo que queda a medias, dudas para Rares.
```

### 2026-12-19 · Claude Opus 5.5 · preparación

Hecho: análisis del código, plan, especificación y esta carpeta. No se ha cambiado el código.
Comprobado: los valores de `SPEC.md` salen de ejecutar prototipos en Linux con Rust 1.97.
Pendiente: confirmar en Windows el sonido (fase 4) y los flujos de GitHub (0.7 y 5.3).
