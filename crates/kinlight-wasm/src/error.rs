// Rust guideline compliant 2026-11-30
//! The error thrown to JavaScript.

use std::fmt::{self, Display, Formatter};

use wasm_bindgen::{JsError, JsValue};

/// Why a call failed.
///
/// JavaScript receives an `Error` whose `message` is [`code`](Self::code). The page turns this code
/// into a text of its strings file.
#[derive(Debug)]
pub struct Error(kinlight_core::Error);

impl Error {
    /// Returns a stable code, meant for the page and not for a person.
    #[must_use]
    pub fn code(&self) -> &'static str {
        if self.0.is_wrong_passphrase() {
            "wrong_passphrase"
        } else if self.0.is_unsupported_format() {
            "unsupported_format"
        } else if self.0.is_invalid_vault() {
            "invalid_vault"
        } else {
            "unexpected"
        }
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
        JsError::new(error.code()).into()
    }
}
