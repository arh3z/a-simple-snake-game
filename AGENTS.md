# Snake: instrucciones para asistentes de IA

Juego Snake en Rust con macroquad. Se está refactorizando por fases: las reglas pasan a un
crate sin dependencias (`core/`) y todo lo que se ve y se oye queda fuera de él.

Aquí trabajan modelos distintos que no comparten memoria. Lo que no quede escrito en
`context/` se pierde para el siguiente.

## Antes de escribir código

1. Lee `context/STATUS.md`: fase actual, siguiente tarea y bloqueos.
2. Lee en `context/SPEC.md` el apartado «Común a todas las fases» y solo el de tu fase.
3. Lee `context/GOTCHAS.md`: errores que ya nos han costado tiempo.
4. Ejecuta `git status` y `git branch --show-current`. Si la rama no es `phase-N` o hay
   cambios sin commit que no son tuyos, para y pregunta.

## Qué contiene cada archivo

| Archivo | Para qué sirve | Cuándo se toca |
| --- | --- | --- |
| `context/STATUS.md` | Dónde estamos y qué toca ahora | En cada tarea y al cerrar la sesión |
| `context/PLAN.md` | Lista de tareas de todas las fases | Al terminar una tarea: marca `[x]` |
| `context/SPEC.md` | Contratos, valores esperados y criterios | Solo si Rares aprueba un cambio |
| `context/DECISIONS.md` | Qué se decidió y por qué | Al tomar una decisión que otro podría deshacer |
| `context/GOTCHAS.md` | Trampas conocidas y su solución | Al perder tiempo con algo que no era obvio |

Si dos archivos se contradicen, manda `SPEC.md`. Avisa de la contradicción.

## Reglas

1. Una fase por sesión. No adelantes tareas de fases posteriores.
2. No cambies reglas ni números del juego, salvo los que pide la fase 4.
3. No debilites, borres ni reescribas un test o un valor esperado para que pase.
   Si no coincide, para y explícalo.
4. Dependencias permitidas: `macroquad` 0.4 y, desde la fase 4, su opción `audio`. Ninguna más.
5. Código, comentarios, commits y README en inglés. `context/` en español.
6. Nada de `unwrap()` sobre archivos o datos externos. Nada de `unsafe`, salvo las dos
   funciones web de la fase 4.
7. No hagas `git push`, no fusiones ramas, no crees etiquetas ni toques GitHub. Lo hace Rares.
8. No uses `git commit --no-verify`, `git reset --hard` ni `git push --force`.
9. Para y pregunta si una comprobación falla dos veces seguidas, si falla el enlazador o si
   necesitas algo que no está en `SPEC.md`.

## Si trabajas desde el chat de Claude

Ahí no tienes terminal en el Windows de Rares. Tienes dos Linux distintos:

| Herramienta | Dónde corre | Para qué |
| --- | --- | --- |
| `Bash` | Tu espacio en la nube | Compilar y probar. Ya trae Rust, Xvfb y acceso a crates.io |
| `device_bash` | Una VM en el PC de Rares | git y archivos, en `$HOME/mnt/dev--a-simple-snake-game`. No tiene Rust ni puede instalarlo |

No digas que no hay Rust por mirar solo `device_bash`: ejecuta `cargo --version` en `Bash`.

1. Pide una vez `device_request_delete_permission` para `D:\dev\a-simple-snake-game`. git lo
   necesita para quitar sus `.lock`. Si Rares dice que no, no hagas commits: al acabar cada
   tarea dale los comandos `git add` y `git commit` para PowerShell y espera a que confirme.
2. Copia a la nube los archivos de `git ls-files` con `device_stage_files`. Llegan a
   `/mnt/user-data/uploads/dev--a-simple-snake-game/`; pásalos a `/home/claude/snake`. No copies
   `.cargo/config.toml` ni `rust-toolchain.toml`: piden la toolchain de Windows y cargo falla.
3. Haz la tarea y las comprobaciones en `/home/claude/snake`. La galería necesita pantalla virtual:
   `xvfb-run -a -s "-screen 0 1280x1024x24" cargo run -- --gallery shots/new`.
4. Antes de devolver nada, `git status` en `device_bash` debe estar limpio. Copia los archivos
   cambiados a `/mnt/user-data/outputs/snake/<ruta>` y súbelos con `device_commit_files` a
   `D:\dev\a-simple-snake-game\<ruta>`. Para borrar un archivo versionado, `git rm` en `device_bash`.
5. Haz el commit en `device_bash`; el hook corre allí. Después, `find .git -name "*.lock"` no debe
   mostrar nada.

## Comprobaciones

En PowerShell, desde la raíz:

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Comparación de pantallas, a partir de la tarea 0.5. Los hashes de cada pareja deben coincidir:

```powershell
cargo run -- --gallery shots/new
Get-FileHash shots/base/*.png, shots/new/*.png | Format-Table Hash, Path
```

## Al terminar cada tarea

1. Las comprobaciones pasan.
2. Marca la tarea en `context/PLAN.md`.
3. Actualiza «Ahora» en `context/STATUS.md`.
4. Haz un único commit con el código y el contexto juntos. Mensaje en inglés, en imperativo
   y con el número de tarea: `Add rule tests (0.3)`.

Un hook rechaza los commits que cambian código sin tocar `context/`. Si salta, actualiza el
contexto; no lo esquives.

## Al cerrar la sesión

1. Añade tu entrada en «Últimas sesiones» de `context/STATUS.md`, la más reciente arriba.
   Deja como máximo cinco: borra la más antigua.
2. Apunta las decisiones y trampas nuevas en sus archivos. Una o dos frases cada una.
3. Responde a Rares con: tareas hechas, salida de las comprobaciones, dudas y qué debe mirar
   él antes de continuar.

Escribe solo lo que hayas comprobado. Si algo no se ha ejecutado, dilo así.
