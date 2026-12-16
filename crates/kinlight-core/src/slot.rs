// Rust guideline compliant 2026-11-30
//! Decrypted content of a slot: what one person may read.

use std::collections::BTreeMap;

use base64ct::{Base64, Encoding};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::crypto::{PublicKey, SealedSlot, SymKey, pad};
use crate::error::{Kind, Result};
use crate::{BeneficiaryId, FicheId, PersonName, Version};

/// Fiche keys held by a slot, in Base64.
pub(crate) type KeyRing = BTreeMap<FicheId, Zeroizing<String>>;

/// JSON content of a slot.
#[derive(Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(crate) enum SlotBody {
    Owner {
        first_name: String,
        last_name: String,
        keys: KeyRing,
        beneficiaries: Vec<BeneficiaryRecord>,
        visibility: BTreeMap<FicheId, Vec<BeneficiaryId>>,
    },
    Beneficiary {
        first_name: String,
        last_name: String,
        keys: KeyRing,
    },
}

/// What the owner keeps about a beneficiary. Holds no secret of that person.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BeneficiaryRecord {
    pub(crate) id: BeneficiaryId,
    pub(crate) first_name: String,
    pub(crate) last_name: String,
    pub(crate) public_key: String,
}

impl SlotBody {
    pub(crate) fn beneficiary(name: &PersonName, keys: KeyRing) -> Self {
        Self::Beneficiary {
            first_name: name.first().to_owned(),
            last_name: name.last().to_owned(),
            keys,
        }
    }

    /// Serializes, pads and encrypts the slot to `recipient`.
    pub(crate) fn seal(&self, recipient: PublicKey, version: &Version) -> Result<SealedSlot> {
        let mut json = Zeroizing::new(serde_json::to_vec(self)?);
        pad(&mut json);
        SealedSlot::seal(recipient, version.as_str(), &json)
    }
}

pub(crate) fn encode_key(key: &SymKey) -> Zeroizing<String> {
    Zeroizing::new(encode(key.as_slice()))
}

pub(crate) fn decode_key(text: &str) -> Result<SymKey> {
    decode_array(text).map(Zeroizing::new)
}

/// Standard Base64 with padding (RFC 4648, section 4).
pub(crate) fn encode(bytes: &[u8]) -> String {
    Base64::encode_string(bytes)
}

pub(crate) fn decode(text: &str) -> Result<Vec<u8>> {
    Base64::decode_vec(text).or(Err(Kind::InvalidVault("malformed Base64").into()))
}

pub(crate) fn decode_array<const N: usize>(text: &str) -> Result<[u8; N]> {
    decode(text)?
        .try_into()
        .or(Err(Kind::InvalidVault("field of unexpected length").into()))
}
