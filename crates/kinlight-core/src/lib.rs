//! Kinlight core: vault file format, cryptography and invitation codes.
//!
//! Pure logic only: no file system, no network, no wasm-specific code,
//! so the same code runs in the browser (via kinlight-wasm) and natively
//! (via kinlight-cli).

#![allow(dead_code, reason = "building blocks, wired together by the vault")]

mod crypto;
mod error;
mod id;
mod passphrase;

#[doc(inline)]
pub use error::{Error, Result};
#[doc(inline)]
pub use id::{BeneficiaryId, FicheId, Version};
#[doc(inline)]
pub use passphrase::Passphrase;

/// Identifier of the vault file format implemented by this crate.
pub const FORMAT_ID: &str = "kinlight-v1";
