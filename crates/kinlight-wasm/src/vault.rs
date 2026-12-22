// Rust guideline compliant 2026-11-30
//! The encrypted vault and what one person sees in it.

use std::fmt::{self, Debug, Formatter};

use kinlight_core::Unlocked;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::entry::copy_all;
use crate::invitation::read_passphrase;
use crate::{Entry, Error, Invitation, OwnerVault};

/// An encrypted vault, as stored in the JSON block of the page.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Vault(pub(crate) kinlight_core::Vault);

#[wasm_bindgen]
impl Vault {
    /// Reads the JSON block of a vault file.
    ///
    /// # Errors
    ///
    /// Fails with `unsupported_format` or `invalid_vault`.
    #[wasm_bindgen(constructor)]
    pub fn new(json: &str) -> Result<Self, Error> {
        Ok(Self(kinlight_core::Vault::from_json(json)?))
    }

    /// Writes the JSON block of a vault file. It is safe inside a `<script>` element.
    #[wasm_bindgen(js_name = toJson)]
    #[must_use]
    pub fn to_json(&self) -> String {
        self.0.to_json()
    }

    /// Returns the UTC save time of this file, as `YYYYMMDD_HHMMSS`.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn version(&self) -> String {
        self.0.version().to_string()
    }

    /// Tells whether this file has a higher format revision than this page writes.
    #[wasm_bindgen(getter, js_name = isNewer)]
    #[must_use]
    pub fn is_newer(&self) -> bool {
        self.0.is_newer()
    }

    /// Opens the vault with the passphrase of any person. Slow on purpose.
    ///
    /// # Errors
    ///
    /// Fails with `wrong_passphrase` when the passphrase opens nothing, without any other hint.
    /// Fails with `invalid_vault` when the content behind a correct passphrase is unreadable.
    pub fn unlock(&self, passphrase: String) -> Result<View, Error> {
        Ok(View(self.0.unlock(&read_passphrase(passphrase))?))
    }

    /// Turns the passphrase drawn for a future beneficiary into an invitation. Slow on purpose.
    ///
    /// The vault does not change: the owner adds the person from the code.
    ///
    /// # Errors
    ///
    /// Fails with `unusable_passphrase` when it does not come from `generatePassphrase`.
    pub fn invite(&self, passphrase: String) -> Result<Invitation, Error> {
        Ok(Invitation(self.0.invite(&read_passphrase(passphrase))?))
    }
}

/// What one person sees in an opened vault.
#[wasm_bindgen]
pub struct View(Unlocked);

#[wasm_bindgen]
impl View {
    /// Tells whether this person is the owner, who sees every entry.
    #[wasm_bindgen(getter, js_name = isOwner)]
    #[must_use]
    pub fn is_owner(&self) -> bool {
        matches!(self.0, Unlocked::Owner(_))
    }

    /// Returns the name of this person, such as `Bob RAZOWSKI`.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn name(&self) -> String {
        match &self.0 {
            Unlocked::Owner(owner) => owner.name().to_string(),
            Unlocked::Beneficiary(view) => view.name().to_string(),
        }
    }

    /// Returns how many entries of this person are missing or damaged.
    ///
    /// When it is not zero, the page must warn the person and suggest another copy of the vault.
    #[wasm_bindgen(getter, js_name = damagedCount)]
    #[must_use]
    pub fn damaged_count(&self) -> usize {
        match &self.0 {
            Unlocked::Owner(owner) => owner.damaged_count(),
            Unlocked::Beneficiary(view) => view.damaged_count(),
        }
    }

    /// Returns copies of the readable entries, sorted by title.
    #[must_use]
    pub fn entries(&self) -> Vec<Entry> {
        match &self.0 {
            Unlocked::Owner(owner) => copy_all(owner.entries()),
            Unlocked::Beneficiary(view) => copy_all(view.entries()),
        }
    }

    /// Gives the editable vault to the owner, or `undefined` to a beneficiary.
    ///
    /// The view cannot be used afterwards, in both cases: check `isOwner` first.
    #[wasm_bindgen(js_name = intoOwner)]
    #[must_use]
    pub fn into_owner(self) -> Option<OwnerVault> {
        match self.0 {
            Unlocked::Owner(owner) => Some(OwnerVault(owner)),
            Unlocked::Beneficiary(_) => None,
        }
    }
}

impl Debug for View {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("View").finish_non_exhaustive()
    }
}
