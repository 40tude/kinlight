// Rust guideline compliant 2026-11-30
//! The content of one entry, on its way to or from the page.

use kinlight_core::EntryId;
use wasm_bindgen::prelude::wasm_bindgen;
use zeroize::Zeroize;

/// A copy of one decrypted entry. `Debug` shows no content.
///
/// Changing it does not change the vault: give it to `OwnerVault.addEntry` or
/// `OwnerVault.updateEntry`.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Entry {
    id: Option<EntryId>,
    pub(crate) content: kinlight_core::Entry,
}

#[wasm_bindgen]
impl Entry {
    /// Creates an entry with a title and empty fields. It has no identifier yet.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(title: String) -> Self {
        Self {
            id: None,
            content: kinlight_core::Entry::new(title),
        }
    }

    /// Returns the identifier, stable across saves, or `undefined` for a new entry.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn id(&self) -> Option<String> {
        self.id.as_ref().map(ToString::to_string)
    }

    /// Returns the name shown in the list of entries.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn title(&self) -> String {
        self.content.title.clone()
    }

    /// Changes the name shown in the list of entries.
    #[wasm_bindgen(setter)]
    pub fn set_title(&mut self, text: String) {
        replace(&mut self.content.title, text);
    }

    /// Returns the web address of the service.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn url(&self) -> String {
        self.content.url.clone()
    }

    /// Changes the web address of the service.
    #[wasm_bindgen(setter)]
    pub fn set_url(&mut self, text: String) {
        replace(&mut self.content.url, text);
    }

    /// Returns the account name on the service.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn login(&self) -> String {
        self.content.login.clone()
    }

    /// Changes the account name on the service.
    #[wasm_bindgen(setter)]
    pub fn set_login(&mut self, text: String) {
        replace(&mut self.content.login, text);
    }

    /// Returns the secret that opens the account; never opens the vault.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn password(&self) -> String {
        self.content.password.clone()
    }

    /// Changes the secret that opens the account.
    #[wasm_bindgen(setter)]
    pub fn set_password(&mut self, text: String) {
        replace(&mut self.content.password, text);
    }

    /// Returns the checklist, one step per line.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn procedure(&self) -> String {
        self.content.procedure.clone()
    }

    /// Changes the checklist, one step per line.
    #[wasm_bindgen(setter)]
    pub fn set_procedure(&mut self, text: String) {
        replace(&mut self.content.procedure, text);
    }

    /// Returns the free text.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn notes(&self) -> String {
        self.content.notes.clone()
    }

    /// Changes the free text.
    #[wasm_bindgen(setter)]
    pub fn set_notes(&mut self, text: String) {
        replace(&mut self.content.notes, text);
    }
}

impl Entry {
    /// Wraps a content that has no identifier yet.
    pub(crate) fn unsaved(content: kinlight_core::Entry) -> Self {
        Self { id: None, content }
    }
}

/// Copies the entries of the core, in the same order.
pub(crate) fn copy_all<'a>(
    entries: impl Iterator<Item = (&'a EntryId, &'a kinlight_core::Entry)>,
) -> Vec<Entry> {
    entries
        .map(|(id, content)| Entry {
            id: Some(id.clone()),
            content: content.clone(),
        })
        .collect()
}

/// Wipes the old text, which a plain assignment would leave in memory.
fn replace(field: &mut String, text: String) {
    field.zeroize();
    *field = text;
}
