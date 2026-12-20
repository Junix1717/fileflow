# Registro de aprendizaje — FileFlow

## Fase 01 — Fundamentos (2026-12-20)

### Conceptos vistos

- **Estructura de crate binario + biblioteca.** `lib.rs` contiene la lógica y `main.rs` solo traduce la CLI. Así la lógica se puede probar sin la terminal y reutilizar en otros contextos.
  → [Rust Book §7](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- **`clap` con `derive`.** La CLI se describe con structs y enums (`#[derive(Parser)]`, `#[derive(Subcommand)]`), y `clap` genera el parser, `--help` y `--version`.
- **Errores con `thiserror`.** `#[derive(Error)]` implementa `Display` y `std::error::Error`. `#[source]` encadena el error original, de modo que `anyhow` en `main.rs` puede mostrar la causa completa.
  → [Rust Book §9](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- **Alias de tipo `Result<T>`.** `pub type Result<T> = std::result::Result<T, FileFlowError>;` evita repetir el tipo de error en cada firma.
- **Patrón *newtype* (`Plan`).** Envolver `Vec<Operation>` en un struct con el campo privado protege la invariante (solo se modifica con `push`) y permite añadir metadatos sin romper la API.
  → [Rust Book §20.3](https://doc.rust-lang.org/book/ch20-03-advanced-types.html)
- **Enums con datos (`Operation`).** Cada variante lleva sus propios campos, y `match` obliga a cubrirlas todas. Que no exista `Delete` hace imposible, por diseño, que un plan borre algo.
  → [Rust Book §6](https://doc.rust-lang.org/book/ch06-00-enums.html)
- **`Option<T>` para datos que pueden faltar.** `created: Option<SystemTime>` modela que `metadata.created()` no siempre está disponible en Linux.
- **`impl Into<PathBuf>` en constructores.** Acepta `&str`, `String`, `&Path` o `PathBuf` sin que quien llama tenga que convertir. Dentro, `.into()` hace la conversión una sola vez.
- **Encadenar con `Option`.** `path.extension().and_then(|e| e.to_str()).map(str::to_lowercase)`: cada paso puede fallar (sin extensión, no UTF-8) y el `None` se propaga solo, sin `if` anidados ni `unwrap()`.
- **`#[derive(Default)]`.** `Plan::new()` delega en `Self::default()`. Clippy exige `Default` cuando existe un `new()` sin argumentos (lint `new_without_default`).
- **`len()` + `is_empty()`.** Clippy pide `is_empty` siempre que hay un `len` público (`len_without_is_empty`).

### Errores y cómo se resolvieron

- Ninguno en esta fase: el código compiló y pasó clippy a la primera.

### Decisiones tomadas

- `SystemTime` (std) en lugar de `chrono` hasta que la Fase 03 necesite agrupar por fecha.
- `Category` es un enum cerrado. Las categorías personalizadas del TOML se resolverán con reglas que deciden un destino (Fase 04).
- Sin `serde` todavía: llega con el historial en la Fase 03.

### Preguntas pendientes

- Las extensiones que no son UTF-8 devuelven `None` y caerán en `Other`. ¿Merece la pena tratarlas de otra forma? (Muy raro en la práctica.)
- Compuestas como `.tar.gz`: hoy solo se ve `gz`. Para clasificar basta, pero puede importar al renombrar conflictos (`backup (1).tar.gz` frente a `backup.tar (1).gz`) en la Fase 03.
