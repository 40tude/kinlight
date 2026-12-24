// Rust guideline compliant 2026-11-30
//! The error thrown to JavaScript.

use std::fmt::{self, Display, Formatter};

use js_sys::{Array, Reflect};
use wasm_bindgen::JsValue;

/// Why a call failed.
///
/// JavaScript receives an `Error` whose `message` is [`code`](Self::code). The page turns this code
/// into a text of its strings file. With `orphan_entries`, the error also has a `entryIds` array.
#[derive(Debug)]
pub struct Error(kinlight_core::Error);

impl Error {
    /// Returns a stable code, meant for the page and not for a person.
    #[must_use]
    pub fn code(&self) -> &'static str {
        let error = &self.0;
        let codes = [
            (error.is_wrong_passphrase(), "wrong_passphrase"),
            (error.is_unusable_passphrase(), "unusable_passphrase"),
            (error.is_passphrase_in_use(), "passphrase_in_use"),
            (error.is_unsupported_format(), "unsupported_format"),
            (error.is_invalid_vault(), "invalid_vault"),
            (error.is_invalid_name(), "invalid_name"),
            (error.is_duplicate_name(), "duplicate_name"),
            (error.is_too_many_beneficiaries(), "too_many_beneficiaries"),
            (error.is_too_many_entries(), "too_many_entries"),
            (error.is_too_long(), "too_long"),
            (error.is_missing_title(), "missing_title"),
            (error.is_not_found(), "not_found"),
            (error.is_invalid_code(), "invalid_code"),
            (error.is_foreign_code(), "foreign_code"),
            (error.is_damaged_entries(), "damaged_entries"),
            (!error.orphan_entries().is_empty(), "orphan_entries"),
        ];
        codes
            .into_iter()
            .find_map(|(applies, code)| applies.then_some(code))
            .unwrap_or("unexpected")
    }

    /// Returns the entries that no beneficiary sees, when they are the reason a save was refused.
    #[must_use]
    pub fn entry_ids(&self) -> Vec<String> {
        let ids = self.0.orphan_entries().iter();
        ids.map(ToString::to_string).collect()
    }
}

impl From<kinlight_core::Error> for Error {
    fn from(error: kinlight_core::Error) -> Self {
        Self(error)
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

impl From<Error> for JsValue {
    fn from(error: Error) -> Self {
        let thrown = js_sys::Error::new(error.code());
        let ids = error.entry_ids();
        if !ids.is_empty() {
            let ids: Array = ids.into_iter().map(Self::from).collect();
            Reflect::set(&thrown, &"entryIds".into(), &ids)
                .expect("a new error object accepts properties");
        }
        thrown.into()
    }
}
