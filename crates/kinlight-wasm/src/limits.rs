// Rust guideline compliant 2026-11-30
//! The limits of the core, for the page.

use wasm_bindgen::prelude::wasm_bindgen;

/// Every limit on the content of a vault, texts counted in characters.
#[wasm_bindgen]
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Most entries a vault can have.
    pub entries: usize,
    /// Largest CSV file that is read, in bytes.
    #[wasm_bindgen(js_name = csvBytes)]
    pub csv_bytes: usize,
    /// Longest title of an entry.
    pub title: usize,
    /// Longest web address.
    pub url: usize,
    /// Longest login.
    pub login: usize,
    /// Longest password of an entry.
    pub password: usize,
    /// Longest procedure.
    pub procedure: usize,
    /// Longest notes.
    pub notes: usize,
    /// Longest first name.
    #[wasm_bindgen(js_name = firstName)]
    pub first_name: usize,
    /// Longest last name.
    #[wasm_bindgen(js_name = lastName)]
    pub last_name: usize,
}

/// Returns the limits, so that the page never writes their values itself.
#[wasm_bindgen]
#[must_use]
pub fn limits() -> Limits {
    Limits {
        entries: kinlight_core::MAX_ENTRIES,
        csv_bytes: kinlight_core::MAX_CSV_BYTES,
        title: kinlight_core::MAX_TITLE_CHARS,
        url: kinlight_core::MAX_URL_CHARS,
        login: kinlight_core::MAX_LOGIN_CHARS,
        password: kinlight_core::MAX_PASSWORD_CHARS,
        procedure: kinlight_core::MAX_PROCEDURE_CHARS,
        notes: kinlight_core::MAX_NOTES_CHARS,
        first_name: kinlight_core::MAX_FIRST_NAME_CHARS,
        last_name: kinlight_core::MAX_LAST_NAME_CHARS,
    }
}
