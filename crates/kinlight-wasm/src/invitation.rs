// Rust guideline compliant 2026-11-30
//! Passphrases and invitations of future beneficiaries.

use kinlight_core::{ControlWords, Passphrase};
use wasm_bindgen::prelude::wasm_bindgen;
use zeroize::Zeroizing;

use crate::Error;

/// Draws a new passphrase: six random words separated by hyphens.
///
/// The page shows it once to the person, who writes it down. It is never sent to anybody.
///
/// # Errors
///
/// Fails with `unexpected` when the browser cannot provide random numbers.
#[wasm_bindgen(js_name = generatePassphrase)]
pub fn generate_passphrase() -> Result<String, Error> {
    Ok(Passphrase::generate()?.expose().to_owned())
}

/// What the page shows to a future beneficiary. Nothing in it is a secret.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Invitation(pub(crate) kinlight_core::Invitation);

#[wasm_bindgen]
impl Invitation {
    /// Returns the code to send to the owner, written `KL1-XXXX-XXXX-...`.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn code(&self) -> String {
        self.0.code().to_string()
    }

    /// Returns the four words to read aloud to the owner, in order.
    #[wasm_bindgen(getter, js_name = controlWords)]
    #[must_use]
    pub fn control_words(&self) -> Vec<String> {
        to_list(self.0.control_words())
    }
}

pub(crate) fn to_list(words: &ControlWords) -> Vec<String> {
    words
        .as_slice()
        .iter()
        .copied()
        .map(str::to_owned)
        .collect()
}

/// Reads a typed passphrase by value, to wipe the copy that JavaScript made in our memory.
pub(crate) fn read_passphrase(typed: String) -> Passphrase {
    Passphrase::new(Zeroizing::new(typed).as_str())
}
