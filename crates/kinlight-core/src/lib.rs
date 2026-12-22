// Rust guideline compliant 2026-11-30
//! Kinlight core: vault file format, cryptography and invitation codes.
//!
//! Pure logic only: no file system, no network, no wasm-specific code,
//! so the same code runs in the browser (via kinlight-wasm) and natively
//! (via kinlight-cli).

mod crypto;
mod entry;
mod error;
mod id;
mod invitation;
mod owner;
mod passphrase;
mod slot;
mod vault;
mod words;

#[doc(inline)]
pub use entry::{Entry, PersonName};
#[doc(inline)]
pub use error::{Error, Result};
#[doc(inline)]
pub use id::{BeneficiaryId, EntryId, Version};
#[doc(inline)]
pub use invitation::{CodeHolder, ControlWords, Invitation, InvitationCode};
#[doc(inline)]
pub use owner::{Beneficiary, OwnerVault};
#[doc(inline)]
pub use passphrase::Passphrase;
#[doc(inline)]
pub use vault::{BeneficiaryView, Unlocked, Vault};

/// Identifier of the vault file format implemented by this crate.
pub const FORMAT_ID: &str = "kinlight-v1";

/// Revision of [`FORMAT_ID`] that this crate writes in each file it saves.
///
/// Increase it when a field is added. A reader ignores the fields it does not know, so saving a
/// file of a higher revision would drop them: see [`Vault::is_newer`].
pub const FORMAT_REVISION: u32 = 1;

/// Most beneficiaries a vault can have.
///
/// A product limit, also used to refuse absurd files: opening a vault tries every slot in turn.
pub const MAX_BENEFICIARIES: usize = 999;
