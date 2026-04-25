//! Browser runtime client protocol layer.

/// Returns a short crate description.
#[must_use]
pub const fn describe() -> &'static str {
    "Rust-side protocol/client for the browser worker."
}
