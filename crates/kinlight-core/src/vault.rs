// Rust guideline compliant 2026-11-30
//! The `kinlight-v1` container and what each person sees in it.

use std::collections::BTreeMap;
use std::fmt::{self, Debug, Formatter};

use serde::{Deserialize, Serialize};

use crate::crypto::{Identity, Kdf, SealedBody, SealedSlot};
use crate::error::{Kind, Result};
use crate::slot::{KeyRing, SlotBody, decode, decode_array, decode_key, encode};
use crate::{
    Entry, EntryId, FORMAT_ID, FORMAT_REVISION, MAX_BENEFICIARIES, OwnerVault, Passphrase,
    PersonName, Version,
};

/// Name of the key derivation function, as written in the file.
const KDF_ALG: &str = "argon2id";

/// An encrypted vault, as stored in the HTML file.
///
/// Nothing in it is readable without a passphrase, except the version, the number of people, the
/// number of entries and their approximate size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vault {
    pub(crate) version: Version,
    /// Format revision of the file, 0 when the file does not say.
    pub(crate) revision: u32,
    pub(crate) kdf: Kdf,
    pub(crate) slots: Vec<SealedSlot>,
    pub(crate) entries: BTreeMap<EntryId, SealedBody>,
    /// Order of the entries in the file. Shuffled at each save.
    pub(crate) order: Vec<EntryId>,
}

/// What a passphrase opened.
#[derive(Debug)]
pub enum Unlocked {
    /// The owner, who sees and edits everything.
    Owner(OwnerVault),
    /// A beneficiary, who reads the entries opened to them.
    Beneficiary(BeneficiaryView),
}

impl Vault {
    /// Reads the JSON block of a vault file. Unknown fields are ignored.
    ///
    /// # Errors
    ///
    /// Fails when the text is not a `kinlight-v1` vault, or is damaged, or carries key derivation
    /// parameters outside of the accepted range.
    pub fn from_json(json: impl AsRef<str>) -> Result<Self> {
        #[derive(Deserialize)]
        struct Probe {
            format: String,
        }
        let json = json.as_ref();
        let probe: Probe = serde_json::from_str(json)?;
        if probe.format != FORMAT_ID {
            return Err(Kind::UnsupportedFormat.into());
        }
        serde_json::from_str::<VaultJson>(json)?.try_into()
    }

    /// Writes the JSON block of a vault file.
    ///
    /// The output is safe inside an HTML `<script>` element: it cannot contain `<`.
    ///
    /// # Panics
    ///
    /// Never in practice: the structure only holds text and numbers.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(&VaultJson::from(self))
            .expect("text and numbers always serialize")
    }

    /// Returns the save time of this file.
    #[must_use]
    pub fn version(&self) -> &Version {
        &self.version
    }

    /// Tells whether this file has a higher format revision than this crate writes.
    ///
    /// It can still be read, but it must not be saved again: its new fields would be lost.
    #[must_use]
    pub fn is_newer(&self) -> bool {
        self.revision > FORMAT_REVISION
    }

    /// Opens the vault with the passphrase of any person. Slow on purpose.
    ///
    /// # Errors
    ///
    /// Fails when the passphrase opens nothing, see
    /// [`Error::is_wrong_passphrase`](crate::Error::is_wrong_passphrase). A damaged entry is not an
    /// error: the others stay readable, see [`BeneficiaryView::damaged_count`] and
    /// [`OwnerVault::damaged_count`].
    pub fn unlock(&self, passphrase: &Passphrase) -> Result<Unlocked> {
        let person = Identity::from_seed(&self.kdf.derive(passphrase.as_bytes()));
        let plaintext = self
            .slots
            .iter()
            .find_map(|slot| slot.open(&person, self.version.as_str()))
            .ok_or(Kind::WrongPassphrase)?;
        match serde_json::from_slice(&plaintext)? {
            SlotBody::Owner {
                first_name,
                last_name,
                keys,
                beneficiaries,
                visibility,
            } => {
                let entries = self.open_entries(&keys);
                let damaged = keys.len() - entries.len();
                let name = PersonName::new(&first_name, &last_name)?;
                OwnerVault::restore(
                    self.version.clone(),
                    self.kdf,
                    person.public(),
                    name,
                    entries,
                )
                .with_damaged(damaged)
                .with_people(beneficiaries, visibility)
                .map(Unlocked::Owner)
            }
            SlotBody::Beneficiary {
                first_name,
                last_name,
                keys,
            } => {
                let entries = self.open_entries(&keys);
                Ok(Unlocked::Beneficiary(BeneficiaryView {
                    name: PersonName::new(&first_name, &last_name)?,
                    damaged: keys.len() - entries.len(),
                    entries,
                }))
            }
        }
    }

    /// Decrypts the entries of a key ring, sorted by title. Skips the missing and damaged ones.
    fn open_entries(&self, keys: &KeyRing) -> Vec<(EntryId, Entry)> {
        let mut entries: Vec<_> = keys
            .iter()
            .filter_map(|(id, key)| Some((id.clone(), self.open_entry(id, key)?)))
            .collect();
        entries.sort_by_cached_key(|(_, entry)| entry.sort_key());
        entries
    }

    fn open_entry(&self, id: &EntryId, key: &str) -> Option<Entry> {
        let key = decode_key(key).ok()?;
        let body = self.entries.get(id)?;
        let plaintext = body.open(&key, self.version.as_str(), id.as_str())?;
        serde_json::from_slice(&plaintext).ok()
    }
}

/// The entries one beneficiary may read.
pub struct BeneficiaryView {
    name: PersonName,
    entries: Vec<(EntryId, Entry)>,
    damaged: usize,
}

impl BeneficiaryView {
    /// Returns the name of the beneficiary.
    #[must_use]
    pub fn name(&self) -> &PersonName {
        &self.name
    }

    /// Returns how many entries opened to this person are missing from the file or damaged.
    ///
    /// When it is not zero, the person must be warned and told to try another copy of the vault.
    /// The titles are encrypted with the entries, so nothing can tell which ones are affected.
    #[must_use]
    pub fn damaged_count(&self) -> usize {
        self.damaged
    }

    /// Returns the readable entries opened to this person, sorted by title. May be empty.
    pub fn entries(&self) -> impl ExactSizeIterator<Item = (&EntryId, &Entry)> {
        self.entries.iter().map(|(id, entry)| (id, entry))
    }
}

impl Debug for BeneficiaryView {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("BeneficiaryView")
            .field("entries", &self.entries.len())
            .field("damaged", &self.damaged)
            .finish_non_exhaustive()
    }
}

/// Layout of the JSON block. See `docs/FORMAT-v1.md`.
#[derive(Serialize, Deserialize)]
struct VaultJson {
    format: String,
    /// Absent from the files saved before 0.1.0-alpha.9.
    #[serde(default)]
    revision: u32,
    version: Version,
    kdf: KdfJson,
    slots: Vec<SlotJson>,
    entries: Vec<EntryJson>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct KdfJson {
    alg: String,
    salt: String,
    // "KiB" keeps its usual capitals, which camelCase would lose.
    #[serde(rename = "memKiB")]
    mem_kib: u32,
    iterations: u32,
    parallelism: u32,
}

#[derive(Serialize, Deserialize)]
struct SlotJson {
    enc: String,
    ct: String,
}

#[derive(Serialize, Deserialize)]
struct EntryJson {
    id: String,
    iv: String,
    ct: String,
}

impl From<&Vault> for VaultJson {
    fn from(vault: &Vault) -> Self {
        let entry = |id: &EntryId| {
            let body = &vault.entries[id];
            EntryJson {
                id: id.to_string(),
                iv: encode(&body.iv),
                ct: encode(&body.ct),
            }
        };
        let slot = |slot: &SealedSlot| SlotJson {
            enc: encode(&slot.enc),
            ct: encode(&slot.ct),
        };
        Self {
            format: FORMAT_ID.to_owned(),
            revision: vault.revision,
            version: vault.version.clone(),
            kdf: KdfJson {
                alg: KDF_ALG.to_owned(),
                salt: encode(&vault.kdf.salt),
                mem_kib: vault.kdf.mem_kib,
                iterations: vault.kdf.iterations,
                parallelism: vault.kdf.parallelism,
            },
            slots: vault.slots.iter().map(slot).collect(),
            entries: vault.order.iter().map(entry).collect(),
        }
    }
}

impl TryFrom<VaultJson> for Vault {
    type Error = crate::Error;

    fn try_from(json: VaultJson) -> Result<Self> {
        if json.kdf.alg != KDF_ALG {
            return Err(Kind::InvalidVault("unknown key derivation function").into());
        }
        let kdf = Kdf {
            salt: decode_array(&json.kdf.salt)?,
            mem_kib: json.kdf.mem_kib,
            iterations: json.kdf.iterations,
            parallelism: json.kdf.parallelism,
        };
        kdf.check()?;
        // One slot per beneficiary plus the owner.
        if !(1..=MAX_BENEFICIARIES + 1).contains(&json.slots.len()) {
            return Err(Kind::InvalidVault("unexpected number of slots").into());
        }
        // Damage stays local: an unreadable block becomes an empty one, which no key opens, so that
        // everyone else still reads their entries.
        let slots = json
            .slots
            .iter()
            .map(|slot| SealedSlot {
                enc: decode_array(&slot.enc).unwrap_or_default(),
                ct: decode(&slot.ct).unwrap_or_default(),
            })
            .collect();
        let mut entries = BTreeMap::new();
        let mut order = Vec::with_capacity(json.entries.len());
        for entry in json.entries {
            let Ok(id) = entry.id.parse::<EntryId>() else {
                continue;
            };
            let body = SealedBody {
                iv: decode_array(&entry.iv).unwrap_or_default(),
                ct: decode(&entry.ct).unwrap_or_default(),
            };
            order.push(id.clone());
            if entries.insert(id, body).is_some() {
                return Err(Kind::InvalidVault("two entries share an identifier").into());
            }
        }
        Ok(Self {
            version: json.version,
            revision: json.revision,
            kdf,
            slots,
            entries,
            order,
        })
    }
}
