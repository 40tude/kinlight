//! WebAssembly bindings for kinlight-core (placeholder until V1 starts).

/// Returns the vault format implemented by the embedded core.
pub fn format_id() -> &'static str {
    kinlight_core::FORMAT_ID
}
