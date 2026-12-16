// Rust guideline compliant 2026-11-30
//! WebAssembly bindings of `kinlight-core` for the browser interface.
//!
//! This crate only translates between JavaScript and the core: every rule lives in `kinlight-core`.
//! Today it opens a vault and reads what one person may see.
//!
//! ```js
//! const vault = new Vault(json);
//! try {
//!     const view = vault.unlock(passphrase); // slow on purpose, blocks the page
//!     for (const fiche of view.fiches()) show(fiche.title);
//! } catch (error) {
//!     showMessage(error.message); // a code such as "wrong_passphrase", never a text to display
//! }
//! ```
//!
//! Values returned to JavaScript are copies that Rust cannot wipe from memory.

mod error;

use std::fmt::{self, Debug, Formatter};

use kinlight_core::{Passphrase, Unlocked};
use wasm_bindgen::prelude::wasm_bindgen;
use zeroize::Zeroizing;

#[doc(inline)]
pub use error::Error;

/// Returns the vault format implemented by the embedded core.
#[wasm_bindgen(js_name = formatId)]
#[must_use]
pub fn format_id() -> String {
    kinlight_core::FORMAT_ID.to_owned()
}

/// An encrypted vault, read from the JSON block of the page.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Vault(kinlight_core::Vault);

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

    /// Returns the save time of this file, as `YYYYMMDD_HHMMSS`.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn version(&self) -> String {
        self.0.version().to_string()
    }

    /// Opens the vault with the passphrase of any person. Slow on purpose.
    ///
    /// # Errors
    ///
    /// Fails with `wrong_passphrase` when the passphrase opens nothing, without any other hint.
    /// Fails with `invalid_vault` when the content behind a correct passphrase is unreadable.
    pub fn unlock(&self, passphrase: String) -> Result<View, Error> {
        // Takes the text by value, to wipe the copy that JavaScript made in our memory.
        let typed = Zeroizing::new(passphrase);
        Ok(View(self.0.unlock(&Passphrase::new(typed.as_str()))?))
    }
}

/// What one person sees in an opened vault.
#[wasm_bindgen]
pub struct View(Unlocked);

#[wasm_bindgen]
impl View {
    /// Tells whether this person is the owner, who sees every fiche.
    #[wasm_bindgen(getter, js_name = isOwner)]
    #[must_use]
    pub fn is_owner(&self) -> bool {
        matches!(self.0, Unlocked::Owner(_))
    }

    /// Returns the name of this person, such as `Pierre DURAND`.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn name(&self) -> String {
        match &self.0 {
            Unlocked::Owner(owner) => owner.name().to_string(),
            Unlocked::Beneficiary(view) => view.name().to_string(),
        }
    }

    /// Returns how many fiches of this person are missing or damaged.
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

    /// Returns the readable fiches, sorted by title. Each call decrypts nothing but copies them.
    #[must_use]
    pub fn fiches(&self) -> Vec<Fiche> {
        let copy = |(id, fiche): (&kinlight_core::FicheId, &kinlight_core::Fiche)| Fiche {
            id: id.to_string(),
            content: fiche.clone(),
        };
        match &self.0 {
            Unlocked::Owner(owner) => owner.fiches().map(copy).collect(),
            Unlocked::Beneficiary(view) => view.fiches().map(copy).collect(),
        }
    }
}

impl Debug for View {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("View").finish_non_exhaustive()
    }
}

/// A copy of one decrypted fiche. `Debug` shows no content.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Fiche {
    id: String,
    content: kinlight_core::Fiche,
}

#[wasm_bindgen]
impl Fiche {
    /// Returns the identifier, stable across saves.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn id(&self) -> String {
        self.id.clone()
    }

    /// Returns the name shown in the list of fiches.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn title(&self) -> String {
        self.content.title.clone()
    }

    /// Returns the web address of the service.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn url(&self) -> String {
        self.content.url.clone()
    }

    /// Returns the account name on the service.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn login(&self) -> String {
        self.content.login.clone()
    }

    /// Returns the secret that opens the account; never opens the vault.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn password(&self) -> String {
        self.content.password.clone()
    }

    /// Returns the checklist, one step per line.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn procedure(&self) -> String {
        self.content.procedure.clone()
    }

    /// Returns the free text.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn notes(&self) -> String {
        self.content.notes.clone()
    }
}
