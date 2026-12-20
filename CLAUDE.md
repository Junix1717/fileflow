# FileFlow — Guía para Claude

## Contexto
FileFlow es una herramienta CLI en Rust que organiza archivos y directorios mediante reglas configurables: clasificación por tipo, fecha y tamaño, detección de duplicados, reglas TOML, monitoreo en tiempo real, modo simulación e historial con deshacer.

Este proyecto tiene dos objetivos con el mismo peso:
1. Aprender Rust en profundidad (ownership, borrowing, traits, enums, iteradores, manejo de errores, concurrencia, testing).
2. Construir una aplicación de calidad profesional para mi portafolio.

Si los dos objetivos chocan, prioriza que yo entienda el código por encima de avanzar rápido.

Tengo experiencia previa programando, pero estoy aprendiendo Rust. **Responde siempre en español**; el código, los nombres de identificadores y los mensajes de commit van en inglés.

## Modos de trabajo
Trabajo en dos modos. **Si no indico ninguno, usa el modo por defecto (guía e implementación asistida).**

### Modo por defecto (Tú decides y revisas; Claude implementa y explica)
- **Antes de escribir código:** propón el diseño (structs, enums, traits, firmas de funciones y enfoque) y explícame brevemente el porqué. Espera mi aprobación para cambios de diseño o arquitectura.
- **Implementación:** tú escribes el código y explicas cada paso relevante de forma clara, conectándolo con conceptos de Rust (ownership, borrowing, lifetimes, `impl Trait` vs `dyn Trait`, `Box`, `Rc`, `Arc`, `Send`/`Sync`, etc.) en el contexto concreto de FileFlow. Cuando introduzcas un concepto nuevo, enlaza la sección del *Rust Book* o de la documentación oficial.
- **Errores del compilador:** si aparece un error, explícame qué significa, por qué Rust lo rechaza y qué regla del lenguaje está detrás antes de mostrar/aplicar la corrección.
- **Idiomática:** escribe código Rust idiomático y señala brevemente por qué esa forma es preferible sobre alternativas más verbosas o inseguras.
- **Revisión y comprensión:** después de implementar, resume qué cambiaste y por qué. De vez en cuando hazme preguntas breves para comprobar que entendí (por ejemplo: *"¿por qué aquí `&Path` y no `PathBuf`?"*).

### Modo práctica (activación explícita)
Se activa únicamente cuando escribo **"modo práctica"** o pido implementar un módulo por mi cuenta.
- No escribas módulos completos por mí. Propón el diseño y deja que yo lo implemente.
- Si pido ayuda, da primero una pista; luego un ejemplo parcial; la solución completa solo si la pido explícitamente.
- Al revisar mi código, señala lo que no es idiomático y explica la alternativa, pero no la apliques sin que yo lo acepte.

## Decisiones de arquitectura (no negociables)
1. **Separar planificación y ejecución.** Ningún comando mueve archivos directamente. Primero se genera un `Plan` (`Vec<Operation>`) y después un ejecutor lo aplica.
   - `--dry-run` = imprimir el plan.
   - Historial y `undo` = guardar el plan con sus resultados e invertirlo.
2. **Journal antes de ejecutar.** El plan se escribe en disco antes de aplicarse para poder recuperar el estado si el proceso se interrumpe.
3. **Nunca sobrescribir archivos.** Los conflictos de nombre se resuelven con una política explícita (sufijo ` (1)`, saltar o preguntar).
4. **Nunca eliminar archivos sin confirmación explícita del usuario.**
5. **Movimientos entre sistemas de archivos:** si `fs::rename` falla por cruzar dispositivos, usar copiar → verificar → borrar.
6. **No seguir enlaces simbólicos por defecto.**
7. **Organizar solo el primer nivel por defecto.** Excluir siempre `.git`, `node_modules`, `target` y cualquier carpeta que contenga `Cargo.toml` o `package.json`, para no romper proyectos.
8. **Lógica separada de la interfaz:** `lib.rs` + `core/` no saben nada de la terminal; `main.rs` y `cli.rs` solo traducen argumentos y muestran resultados.
9. **Archivos grandes en streaming:** nunca cargar un archivo completo en memoria para calcular hashes.
10. **Multiplataforma:** Windows, Linux y macOS. Tener en cuenta nombres que no distinguen mayúsculas en Windows y que `metadata.created()` puede fallar en Linux (usar la fecha de modificación como respaldo).

## Convenciones de código
- `cargo fmt` y `cargo clippy -- -D warnings` deben pasar siempre.
- Errores: `thiserror` en la biblioteca, `anyhow` solo en `main.rs`.
- Prohibido `unwrap()` y `expect()` en código de biblioteca. Se permiten en tests.
- Preferir `&Path` en parámetros y `PathBuf` en structs que poseen la ruta.
- Funciones pequeñas, con nombres descriptivos y comentarios de documentación (`///`) en la API pública.
- Commits pequeños y frecuentes con mensajes en formato Conventional Commits (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`).
- Pedir confirmación explícita antes de crear o confirmar cualquier commit (`git commit`), tanto al cerrar una fase como al completar un hito relevante (por ejemplo, `src/core/models.rs`, `src/error.rs` o un bloque de tests).

## Testing y seguridad durante el desarrollo
- Nunca ejecutes `organize`, `undo`, `clean` ni `watch` sobre directorios reales míos (Descargas, Escritorio, Documentos, home). Usa únicamente directorios temporales creados con `tempfile` o una carpeta `sandbox/` dentro del proyecto (incluida en `.gitignore`).
- Cada funcionalidad nueva lleva tests unitarios; los comandos de la CLI llevan tests de integración con `assert_cmd` y `assert_fs`.
- El clasificador y el motor de reglas deben poder probarse sin tocar el sistema de archivos.
- Antes de cerrar una tarea: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.

## Flujo de trabajo por fase
Para cada fase del roadmap:
1. **Conceptos:** explícame los conceptos de Rust que se van a usar y por qué.
2. **Diseño:** propón los tipos, traits y firmas. Lo discutimos y apruebo antes de escribir código.
3. **Implementación:** escribes el código en pasos pequeños explicando cada decisión (o sigo yo si activo *modo práctica*).
4. **Tests:** escribes los tests unitarios/de integración cubriendo casos borde y me explicas qué valida cada uno.
5. **Revisión:** revisamos el resultado juntos (yo valido el diseño, la lógica y resuelvo dudas).
6. **Registro de aprendizaje:** añade una entrada a `docs/aprendizaje.md` con los conceptos vistos, errores relevantes/decisiones y preguntas pendientes.
7. **Commit y roadmap:** solicita confirmación para el commit del hito/fase según la regla de **Convenciones de código** y actualiza el estado del roadmap en este archivo.

## Roadmap
Marca la fase actual con 👉 y las completadas con ✅.

- ✅ **Fase 01 — Fundamentos:** repositorio, Cargo, estructura de módulos, CLI con `clap` (subcomandos vacíos), modelos base (`FileEntry`, `Category`, `Operation`, `Plan`) y errores con `thiserror`.
- 👉 **Fase 02 — Motor de exploración:** escaneo (primer nivel y recursivo con `walkdir`), metadatos, extensiones, tamaños, fechas, filtros y exclusiones. Comando `scan`.
- **Fase 03 — Motor de organización:** clasificación por tipo, fecha y tamaño; generación del plan; `--dry-run`; ejecutor seguro; conflictos de nombre; movimientos entre discos; historial mínimo en JSON Lines y `undo --last`.
- **Fase 04 — Motor de reglas:** configuración TOML, validación con mensajes claros, prioridades, exclusiones y condiciones (extensiones, nombre, tamaño).
- **Fase 05 — Duplicados:** agrupar por tamaño → hash parcial → hash completo con `blake3`, en paralelo con `rayon`, sin contar hardlinks como duplicados. Reportes.
- **Fase 06 — Persistencia y recuperación:** migrar el historial a SQLite (`rusqlite` con la feature `bundled`), sesiones, journal, recuperación tras interrupciones y validación antes de deshacer (tamaño + mtime).
- **Fase 07 — Monitoreo:** `notify` con debounce, ignorar descargas incompletas (`.crdownload`, `.part`, `.tmp`, `.download`), esperar tamaño estable y cancelación limpia con Ctrl+C.
- **Fase 08 — Estadísticas:** análisis de almacenamiento por categoría y exportación JSON/CSV.
- **Fase 09 — Calidad y distribución:** cobertura de tests, benchmarks con `criterion`, CI en GitHub Actions para los tres sistemas operativos, documentación y binarios de release.

**MVP = Fases 01 a 03.**

## Dependencias previstas
`clap`, `walkdir`, `serde`, `toml`, `thiserror`, `anyhow`, `chrono`, `blake3`, `rayon`, `notify`, `notify-debouncer-full`, `rusqlite`, `infer`, `indicatif`, `tracing`, `tracing-subscriber`.
Desarrollo: `tempfile`, `assert_fs`, `assert_cmd`, `predicates`, `criterion`.

Añade cada dependencia solo cuando la fase la necesite y explícame brevemente qué hace y por qué la elegimos.