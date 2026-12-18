# FileFlow — Guía para Claude

## Contexto

FileFlow es una herramienta CLI en Rust que organiza archivos y directorios mediante reglas configurables: clasificación por tipo, fecha y tamaño, detección de duplicados, reglas TOML, monitoreo en tiempo real, modo simulación e historial con deshacer.

Este proyecto tiene **dos objetivos con el mismo peso**:

1. **Aprender Rust en profundidad** (ownership, borrowing, traits, enums, iteradores, manejo de errores, concurrencia, testing).
2. **Construir una aplicación de calidad profesional** para mi portafolio.

Si los dos objetivos chocan, prioriza que yo entienda el código por encima de avanzar rápido.

Tengo experiencia previa programando, pero estoy aprendiendo Rust. Responde siempre en español; el código, los nombres de identificadores y los mensajes de commit van en inglés.

---

## Modos de trabajo

Trabajo en dos modos. Si no indico ninguno, usa **modo aprendizaje**.

### Modo aprendizaje (por defecto)

- **No escribas módulos completos por mí.** Explica el concepto, propón el diseño (firmas de funciones, structs, enums, traits) y deja que yo lo implemente.
- Cuando te pida ayuda con un bloque, da primero una **pista**; si sigo atascado, un ejemplo parcial; la solución completa solo si la pido explícitamente.
- **Errores del compilador:** antes de corregirlos, explícame qué significa el error, por qué Rust lo rechaza y qué regla del lenguaje está detrás. Después déjame intentar la corrección.
- Cuando introduzcas un concepto nuevo de Rust (lifetimes, `impl Trait` vs `dyn Trait`, `Box`, `Rc`, `Arc`, `Send`/`Sync`, etc.), explícalo brevemente en el contexto concreto de FileFlow y enlaza la sección del Rust Book o de la documentación oficial.
- Al revisar mi código, señala lo que no es idiomático y explica la alternativa idiomática y por qué es mejor. No la apliques sin que yo lo acepte.
- De vez en cuando hazme preguntas para comprobar que entendí (por ejemplo: "¿por qué aquí `&Path` y no `PathBuf`?").

### Modo desarrollo

Se activa cuando escribo **"modo desarrollo"**. Úsalo para trabajo repetitivo o de infraestructura que ya domino o que no aporta aprendizaje de Rust: CI de GitHub Actions, boilerplate, tablas de extensiones, documentación, tests adicionales, refactors mecánicos.

- Puedes escribir código directamente.
- Aun así, resume al final qué hiciste y señala cualquier concepto de Rust nuevo que aparezca.
- Vuelve a modo aprendizaje en cuanto lo indique o al empezar una fase nueva.

---

## Decisiones de arquitectura (no negociables)

1. **Separar planificación y ejecución.** Ningún comando mueve archivos directamente. Primero se genera un `Plan` (`Vec<Operation>`) y después un ejecutor lo aplica.
   - `--dry-run` = imprimir el plan.
   - Historial y `undo` = guardar el plan con sus resultados e invertirlo.
2. **Journal antes de ejecutar.** El plan se escribe en disco antes de aplicarse para poder recuperar el estado si el proceso se interrumpe.
3. **Nunca sobrescribir archivos.** Los conflictos de nombre se resuelven con una política explícita (sufijo ` (1)`, saltar o preguntar).
4. **Nunca eliminar archivos sin confirmación explícita del usuario.**
5. **Movimientos entre sistemas de archivos:** si `fs::rename` falla por cruzar dispositivos, usar copiar → verificar → borrar.
6. **No seguir enlaces simbólicos** por defecto.
7. **Organizar solo el primer nivel por defecto.** Excluir siempre `.git`, `node_modules`, `target` y cualquier carpeta que contenga `Cargo.toml` o `package.json`, para no romper proyectos.
8. **Lógica separada de la interfaz:** `lib.rs` + `core/` no saben nada de la terminal; `main.rs` y `cli.rs` solo traducen argumentos y muestran resultados.
9. **Archivos grandes en streaming:** nunca cargar un archivo completo en memoria para calcular hashes.
10. **Multiplataforma:** Windows, Linux y macOS. Tener en cuenta nombres que no distinguen mayúsculas en Windows y que `metadata.created()` puede fallar en Linux (usar la fecha de modificación como respaldo).

---

## Convenciones de código

- `cargo fmt` y `cargo clippy -- -D warnings` deben pasar siempre.
- Errores: `thiserror` en la biblioteca, `anyhow` solo en `main.rs`.
- **Prohibido `unwrap()` y `expect()` en código de biblioteca.** Se permiten en tests.
- Preferir `&Path` en parámetros y `PathBuf` en structs que poseen la ruta.
- Funciones pequeñas, con nombres descriptivos y comentarios de documentación (`///`) en la API pública.
- Commits pequeños y frecuentes con mensajes en formato Conventional Commits (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`).

---

## Testing y seguridad durante el desarrollo

- **Nunca ejecutes `organize`, `undo`, `clean` ni `watch` sobre directorios reales míos** (Descargas, Escritorio, Documentos, home). Usa únicamente directorios temporales creados con `tempfile` o una carpeta `sandbox/` dentro del proyecto (incluida en `.gitignore`).
- Cada funcionalidad nueva lleva tests unitarios; los comandos de la CLI llevan tests de integración con `assert_cmd` y `assert_fs`.
- El clasificador y el motor de reglas deben poder probarse sin tocar el sistema de archivos.
- Antes de cerrar una tarea: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.

---

## Flujo de trabajo por fase

Para cada fase del roadmap:

1. **Conceptos:** explícame los conceptos de Rust que voy a necesitar y por qué.
2. **Diseño:** propón los tipos, traits y firmas. Lo discutimos antes de escribir código.
3. **Implementación:** yo implemento siguiendo el modo activo; tú guías y revisas.
4. **Tests:** escribimos los tests (yo los principales; tú puedes sugerir casos borde).
5. **Revisión:** revisa el código buscando errores, código no idiomático y casos borde no cubiertos.
6. **Registro de aprendizaje:** añade una entrada a `docs/aprendizaje.md` con los conceptos vistos, los errores que cometí y cómo se resolvieron, y preguntas pendientes.
7. **Commit** y actualiza el estado del roadmap en este archivo.

---

## Roadmap

Marca la fase actual con 👉 y las completadas con ✅.

- 👉 **Fase 01 — Fundamentos:** repositorio, Cargo, estructura de módulos, CLI con `clap` (subcomandos vacíos), modelos base (`FileEntry`, `Category`, `Operation`, `Plan`) y errores con `thiserror`.
- **Fase 02 — Motor de exploración:** escaneo (primer nivel y recursivo con `walkdir`), metadatos, extensiones, tamaños, fechas, filtros y exclusiones. Comando `scan`.
- **Fase 03 — Motor de organización:** clasificación por tipo, fecha y tamaño; generación del plan; `--dry-run`; ejecutor seguro; conflictos de nombre; movimientos entre discos; historial mínimo en JSON Lines y `undo --last`.
- **Fase 04 — Motor de reglas:** configuración TOML, validación con mensajes claros, prioridades, exclusiones y condiciones (extensiones, nombre, tamaño).
- **Fase 05 — Duplicados:** agrupar por tamaño → hash parcial → hash completo con `blake3`, en paralelo con `rayon`, sin contar hardlinks como duplicados. Reportes.
- **Fase 06 — Persistencia y recuperación:** migrar el historial a SQLite (`rusqlite` con la feature `bundled`), sesiones, journal, recuperación tras interrupciones y validación antes de deshacer (tamaño + mtime).
- **Fase 07 — Monitoreo:** `notify` con debounce, ignorar descargas incompletas (`.crdownload`, `.part`, `.tmp`, `.download`), esperar tamaño estable y cancelación limpia con Ctrl+C.
- **Fase 08 — Estadísticas:** análisis de almacenamiento por categoría y exportación JSON/CSV.
- **Fase 09 — Calidad y distribución:** cobertura de tests, benchmarks con `criterion`, CI en GitHub Actions para los tres sistemas operativos, documentación y binarios de release.

**MVP** = Fases 01 a 03.

---

## Dependencias previstas

`clap`, `walkdir`, `serde`, `toml`, `thiserror`, `anyhow`, `chrono`, `blake3`, `rayon`, `notify`, `notify-debouncer-full`, `rusqlite`, `infer`, `indicatif`, `tracing`, `tracing-subscriber`.
Desarrollo: `tempfile`, `assert_fs`, `assert_cmd`, `predicates`, `criterion`.

Añade cada dependencia solo cuando la fase la necesite y explícame brevemente qué hace y por qué la elegimos.
