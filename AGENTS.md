# AGENTS.md — medellin-metro

## Proyecto
`medellin-metro`: CLI en Rust para consultar el Metro de Medellín.
Alcance v1: líneas A (Niquía ↔ La Estrella) y B (San Antonio ↔ San Javier),
incluido el transbordo en San Antonio. Cable, tranvía y BRT quedan fuera de v1.
CI en GitHub Actions exige: `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.

## Reglas de trabajo
- NO ejecutar `git commit`, `git pull`, `git push` ni `git merge`. El humano revisa y commitea.
- Al final de cada tarea, listar los cambios realizados (archivo + descripción breve).
- NO usar `#[allow(...)]` como parche para silenciar warnings de clippy. Si un lint se queja, refactorizar (p. ej. agrupar argumentos en un struct).
- NO usar `unwrap()` ni `expect()` en carga de datos, parseo ni salida al usuario. Manejar errores con `Result`/`Option`.
- Los datos de estaciones y líneas viven en `data/metro.toml`; no hardcodear estaciones en el código.
- Cambios mínimos y aditivos; una tarea = un commit lógico. No refactorizar módulos estables sin necesidad.

## Idioma y estilo del código (obligatorio)
- **Un solo idioma en todo el código**: inglés. Nombres de variables, funciones, structs, enums, campos, módulos y tests en inglés. Esto aplica también a comentarios y doc comments.
- **Prohibido mezclar español e inglés** en identificadores o comentarios dentro de un mismo archivo.
- Los textos visibles al usuario (CLI: mensajes, ayuda, nombres de estaciones si se muestran) pueden estar en español, pero deben estar centralizados en constantes/strings.
- No introducir identificadores en español.

## Documentación (obligatorio)
- **Todo el código nuevo debe estar documentado** en inglés: doc comments `///` en funciones, structs, enums y campos públicos; comentarios internos solo donde el *por qué* no sea obvio.
- Documentar el propósito, parámetros, retorno y errores relevantes.
- Los módulos deben tener un doc comment `//!` al inicio explicando su responsabilidad.
- No dejar funciones públicas sin doc comment.

## Comandos de verificación
1. `cargo check`
2. `cargo fmt -- --check`
3. `cargo clippy --all-targets -- -D warnings`
4. `cargo test`

## Tests
- Tests unitarios para lógica pura (sin TTY).
- Nombres de tests en inglés, descriptivos (`route_between_lines_passes_through_san_antonio`, no `test1`).
- Si un cambio toca carga de datos o rutas, añadir/actualizar tests que cubran el caso.

## Convenciones
- Sin `unsafe`.
- Sin dependencias nuevas sin justificación en la lista de cambios.
- Mantener el formato que exige `cargo fmt`.
