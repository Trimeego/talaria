//! Types generated from the pinned Hermes gateway OpenRPC contract. No I/O.
//!
//! Regenerate with `cargo xtask codegen`; CI runs `cargo xtask codegen --check`.
#![allow(clippy::all, missing_docs, unused_imports)]

#[rustfmt::skip]
pub mod generated {
    pub mod methods;
    pub mod types;
}
pub use generated::{methods, types};
