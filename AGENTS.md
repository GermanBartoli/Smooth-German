# Instrucciones de Smooth-German

Estas instrucciones se aplican únicamente a este repositorio. Trabajá en español y conservá las personalizaciones de Germán.

## Antes de tocar el proyecto

1. **Leé [MEJORAS.md](MEJORAS.md) completo antes de modificar, actualizar, integrar o publicar.** Para cada área afectada, identificá qué debe seguir funcionando, dónde está implementado y cómo se prueba. Contrastá el inventario con el código y el historial posterior a la última versión documentada.
2. Revisá `git status --short --branch`, `git diff`, `git diff --cached`, los archivos nuevos y `git remote -v`. Preservá los cambios del usuario. Inspeccioná el código involucrado antes de editar.
3. Mantené los cambios acotados. Respetá las preferencias guardadas, la identidad de Smooth-German y la separación de datos del original. No subas configuraciones locales, carpetas personales, imágenes de Inicio, notificaciones, sesiones de Codex, credenciales ni capturas con información privada.

## Cuando Germán pida «actualizar» este proyecto

- Si pide actualizar **el proyecto**, comprobá la última versión estable publicada por [fursonek/smooth](https://github.com/fursonek/smooth/releases/latest) e integrá lo pendiente en [GermanBartoli/Smooth-German](https://github.com/GermanBartoli/Smooth-German). Si pide una rama o revisión concreta, respetá ese alcance.
- Si pide actualizar **la aplicación instalada**, usá la última publicación estable de Smooth-German y comprobá la versión en ejecución. Si pregunta qué hace el botón, explicá su funcionamiento. El botón de la aplicación instala una publicación del fork.
- Verificá los remotos antes de usarlos. `origin` es el repositorio de Germán y `upstream` el proyecto original. Publicá únicamente en `origin`. Comprobá primero si [GitHub Actions](https://github.com/GermanBartoli/Smooth-German/actions/workflows/release.yml) ya integró o está procesando esa versión.

## Integrar una versión del autor

1. Actualizá las referencias con `git fetch --no-tags origin` y `git fetch --no-tags upstream`. Partí de la rama principal de Germán actualizada. Trabajá en una rama o copia aislada si hay cambios concurrentes.
2. Descargá la etiqueta estable original en un espacio de nombres separado. Para una etiqueta verificada en `$etiqueta`, PowerShell admite `git fetch --no-tags upstream "refs/tags/${etiqueta}:refs/tags/upstream/${etiqueta}"`. Evitá reemplazar etiquetas locales. Dos versiones con el mismo número pueden representar commits distintos.
3. Usá `git merge-base --is-ancestor "refs/tags/upstream/$etiqueta" HEAD`. El código 0 indica que ya está integrada. El 1 indica que falta integrar. Investigá cualquier otro código antes de continuar. Si ya está integrada, revisá la publicación y evitá duplicarla.
4. Revisá el historial de ambos lados y sus diferencias respecto de la base común. Anticipá conflictos con `git merge-tree --write-tree --name-only HEAD "refs/tags/upstream/$etiqueta"`. Compará los cambios entrantes con **todas** las áreas del inventario, aunque Git acepte la combinación automáticamente.
5. Integrá sobre el código de Germán. Resolvé los conflictos por comportamiento. Si ambos proyectos implementan la misma función, conservá una sola implementación que pase los casos de ambos. Evitá sustituir archivos completos por una de las dos versiones, borrar pruebas para lograr un resultado verde o restablecer el repositorio al original.
6. Conservá `AGENTS.md`, `MEJORAS.md`, los flujos propios, el origen del actualizador y las verificaciones de identidad. Revisá manualmente cambios del autor en esas rutas. Si una función no puede conservarse, detené la publicación y explicá el conflicto concreto.

## Modificaciones y comprobaciones

- Al agregar o cambiar una mejora, actualizá en el mismo cambio su comportamiento vigente, las rutas, los casos de prueba y el historial de [MEJORAS.md](MEJORAS.md). Mantené los antecedentes de las funciones reemplazadas. Para el commit que aún no existe, enlazá la versión prevista. En la revisión siguiente podés incorporar su enlace definitivo.
- Si cambia una prueba protegida, actualizá la primera columna de la tabla con el nombre completo que muestra Cargo. Mantené la cobertura y agregá la prueba de regresión correspondiente. El [flujo de publicación](.github/workflows/release.yml) comprueba la tabla. Si faltan casos, la integración requiere revisión.
- Ejecutá en Windows los controles de [integración continua](.github/workflows/ci.yml). Si falta el entorno local, usá los resultados de GitHub Actions para el mismo commit y distinguí las pruebas locales de las remotas.

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked --keep-going
cargo test --workspace --locked
cargo build --release --locked -p smooth-shell
.\target\release\smooth.exe --version
```

- Verificá en Windows los casos manuales afectados. Después de integrar una versión del autor, recorré el inventario completo. Probá ambos modos de Inicio, Win+L, Argus, la barra, la campana, Win+D y Alt+Tab, Win+Tab, el calendario, Codex y la actualización. Compará el orden completo de las ventanas. Confirmá qué menú tiene el foco y a dónde vuelve Esc. Para la cuota usá chats ficticios.
- Para comparar el aspecto, [render.rs](crates/shell/src/render.rs) incluye `barra-centrada`, `reloj-con-avisos`, `reloj-avisos-vistos`, `reloj-sin-avisos`, `tareas` y `tareas-vacias`. Reservá `inicio-local`, `carpeta-local-0` y `tareas-local` para comprobaciones privadas. `--try` deja los atajos a Windows. Para validarlos usá la aplicación en modo normal.

## Publicación y entrega

1. Revisá los cambios propios, `git diff --check`, la identidad Git personal y los finales de línea. Si hay una versión nueva, sincronizá `Cargo.toml`, los seis paquetes internos de `Cargo.lock` y las notas del flujo. No vuelvas a publicar una etiqueta existente.
2. Respetá las instrucciones de Germán para commit, push y publicación. Verificá que la rama, la etiqueta y la publicación apunten al commit probado, que el ejecutable se identifique como `Smooth-German` con la versión correcta y que su SHA-256 coincida.
3. Informá qué se integró, qué mejoras comprobaste y qué quedó pendiente. Distinguí la versión publicada de la instalada. Si actualizaste la PC, comprobá el proceso, la configuración y el inicio automático después del reinicio de Smooth.
