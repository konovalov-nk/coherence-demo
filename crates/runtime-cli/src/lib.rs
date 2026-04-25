//! Runtime CLI adapter surface.

/// Returns a short crate description.
#[must_use]
pub const fn describe() -> &'static str {
    "CLI runtime adapter for constrained command execution."
}
