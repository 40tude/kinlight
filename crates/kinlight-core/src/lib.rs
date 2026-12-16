//! Kinlight core: vault file format, cryptography and invitation codes.
//!
//! Pure logic only: no file system, no network, no wasm-specific code,
//! so the same code runs in the browser (via kinlight-wasm) and natively
//! (via kinlight-cli).

/// Identifier of the vault file format implemented by this crate.
pub const FORMAT_ID: &str = "kinlight-v1";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_id_is_v1() {
        assert_eq!(FORMAT_ID, "kinlight-v1");
    }
}
