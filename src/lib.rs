//! FileFlow: organize files and directories with configurable rules.
//!
//! This library holds all the domain logic. It knows nothing about the
//! terminal: the binary (`main.rs` + `cli.rs`) translates arguments into
//! library calls and renders the results.

pub mod core;
pub mod error;
