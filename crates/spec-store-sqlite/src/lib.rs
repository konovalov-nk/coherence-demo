//! SQLite-backed persistence layer for spec artifacts.

/// Returns a short crate description.
#[must_use]
pub const fn describe() -> &'static str {
    "SQLite persistence for specs, runs, evidence, and links."
}
