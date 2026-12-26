// Rust guideline compliant 2026-11-30
//! WebAssembly bindings of `kinlight-core` for the browser interface.
//!
//! This crate only translates between JavaScript and the core: every rule lives in `kinlight-core`.
//!
//! Open a vault and read it:
//!
//! ```js
//! const vault = new Vault(json);
//! try {
//!     const view = vault.unlock(passphrase); // slow on purpose, blocks the page
//!     for (const entry of view.entries()) show(entry.title);
//! } catch (error) {
//!     showMessage(error.message); // a code such as "wrong_passphrase", never a text to display
//! }
//! ```
//!
//! Add a beneficiary, then save:
//!
//! ```js
//! // On the device of the beneficiary.
//! const passphrase = generatePassphrase();
//! const { code, controlWords } = vault.invite(passphrase);
//!
//! // On the device of the owner, once the control words were compared by phone.
//! const owner = vault.unlock(ownerPassphrase).intoOwner();
//! const id = owner.addBeneficiary("Bob", "Razowski", code);
//! owner.setVisible(entryId, id, true);
//! const json = owner.save("20261216_112543").toJson();
//! ```
//!
//! Values returned to JavaScript are copies that Rust cannot wipe from memory. Objects stay in the
//! memory of the module until `free()` is called or the browser collects them.

mod entry;
mod error;
mod import;
mod invitation;
mod limits;
mod owner;
mod vault;

use wasm_bindgen::prelude::wasm_bindgen;

#[doc(inline)]
pub use entry::Entry;
#[doc(inline)]
pub use error::Error;
#[doc(inline)]
pub use import::{Columns, CsvTable, ImportPlan, LeftOut, NewEntry};
#[doc(inline)]
pub use invitation::{Invitation, generate_passphrase};
#[doc(inline)]
pub use limits::{Limits, limits};
#[doc(inline)]
pub use owner::{Beneficiary, CodeCheck, OwnerVault};
#[doc(inline)]
pub use vault::{Vault, View};

/// Returns the vault format implemented by the embedded core.
#[wasm_bindgen(js_name = formatId)]
#[must_use]
pub fn format_id() -> String {
    kinlight_core::FORMAT_ID.to_owned()
}
