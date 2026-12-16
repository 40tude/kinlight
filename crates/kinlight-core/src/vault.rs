// Rust guideline compliant 2026-11-30
//! The `kinlight-v1` container and what each person sees in it.

use std::collections::BTreeMap;
use std::fmt::{self, Debug, Formatter};

use serde::{Deserialize, Serialize};

use crate::crypto::{Identity, Kdf, SealedBody, SealedSlot};
use crate::error::{Kind, Result};
use crate::slot::{KeyRing, SlotBody, decode, decode_array, decode_key, encode};
use crate::{
    FORMAT_ID, Fiche, FicheId, MAX_BENEFICIARIES, OwnerVault, Passphrase, PersonName, Version,
};

/// Name of the key derivation function, as written in the file.
const KDF_ALG: &str = "argon2id";

/// An encrypted vault, as stored in the HTML file.
///
/// Nothing in it is readable without a passphrase, except the version, the number of people, the
/// number of fiches and their approximate size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vault {
    pub(crate) version: Version,
    pub(crate) kdf: Kdf,
    pub(crate) slots: Vec<SealedSlot>,
    pub(crate) fiches: BTreeMap<FicheId, SealedBody>,
    /// Order of the fiches in the file. Shuffled at each save.
    pub(crate) order: Vec<FicheId>,
}

/// What a passphrase opened.
#[derive(Debug)]
pub enum Unlocked {
    /// The owner, who sees and edits everything.
    Owner(OwnerVault),
    /// A beneficiary, who reads the fiches opened to them.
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

    /// Opens the vault with the passphrase of any person. Slow on purpose.
    ///
    /// # Errors
    ///
    /// Fails when the passphrase opens nothing, see
    /// [`Error::is_wrong_passphrase`](crate::Error::is_wrong_passphrase). The owner also gets an
    /// error when a fiche is damaged, because saving would lose it for good. A beneficiary still
    /// reads the other fiches, see [`BeneficiaryView::damaged_count`].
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
                let fiches = self.open_fiches(&keys);
                if fiches.len() != keys.len() || fiches.len() != self.fiches.len() {
                    return Err(Kind::InvalidVault("a fiche is missing or damaged").into());
                }
                let name = PersonName::new(&first_name, &last_name)?;
                OwnerVault::restore(self.kdf, person.public(), name, fiches)
                    .with_people(beneficiaries, visibility)
                    .map(Unlocked::Owner)
            }
            SlotBody::Beneficiary {
                first_name,
                last_name,
                keys,
            } => {
                let fiches = self.open_fiches(&keys);
                Ok(Unlocked::Beneficiary(BeneficiaryView {
                    name: PersonName::new(&first_name, &last_name)?,
                    damaged: keys.len() - fiches.len(),
                    fiches,
                }))
            }
        }
    }

    /// Decrypts the fiches of a key ring, sorted by title. Skips the missing and damaged ones.
    fn open_fiches(&self, keys: &KeyRing) -> Vec<(FicheId, Fiche)> {
        let mut fiches: Vec<_> = keys
            .iter()
            .filter_map(|(id, key)| Some((id.clone(), self.open_fiche(id, key)?)))
            .collect();
        fiches.sort_by_cached_key(|(_, fiche)| fiche.sort_key());
        fiches
    }

    fn open_fiche(&self, id: &FicheId, key: &str) -> Option<Fiche> {
        let key = decode_key(key).ok()?;
        let body = self.fiches.get(id)?;
        let plaintext = body.open(&key, self.version.as_str(), id.as_str())?;
        serde_json::from_slice(&plaintext).ok()
    }
}

/// The fiches one beneficiary may read.
pub struct BeneficiaryView {
    name: PersonName,
    fiches: Vec<(FicheId, Fiche)>,
    damaged: usize,
}

impl BeneficiaryView {
    /// Returns the name of the beneficiary.
    #[must_use]
    pub fn name(&self) -> &PersonName {
        &self.name
    }

    /// Returns how many fiches opened to this person are missing from the file or damaged.
    ///
    /// When it is not zero, the person must be warned and told to try another copy of the vault.
    /// The titles are encrypted with the fiches, so nothing can tell which ones are affected.
    #[must_use]
    pub fn damaged_count(&self) -> usize {
        self.damaged
    }

    /// Returns the readable fiches opened to this person, sorted by title. May be empty.
    pub fn fiches(&self) -> impl ExactSizeIterator<Item = (&FicheId, &Fiche)> {
        self.fiches.iter().map(|(id, fiche)| (id, fiche))
    }
}

impl Debug for BeneficiaryView {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("BeneficiaryView")
            .field("fiches", &self.fiches.len())
            .field("damaged", &self.damaged)
            .finish_non_exhaustive()
    }
}

/// Layout of the JSON block. See `docs/FORMAT-v1.md`.
#[derive(Serialize, Deserialize)]
struct VaultJson {
    format: String,
    version: Version,
    kdf: KdfJson,
    slots: Vec<SlotJson>,
    fiches: Vec<FicheJson>,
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
struct FicheJson {
    id: String,
    iv: String,
    ct: String,
}

impl From<&Vault> for VaultJson {
    fn from(vault: &Vault) -> Self {
        let fiche = |id: &FicheId| {
            let body = &vault.fiches[id];
            FicheJson {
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
            version: vault.version.clone(),
            kdf: KdfJson {
                alg: KDF_ALG.to_owned(),
                salt: encode(&vault.kdf.salt),
                mem_kib: vault.kdf.mem_kib,
                iterations: vault.kdf.iterations,
                parallelism: vault.kdf.parallelism,
            },
            slots: vault.slots.iter().map(slot).collect(),
            fiches: vault.order.iter().map(fiche).collect(),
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
        // everyone else still reads their fiches.
        let slots = json
            .slots
            .iter()
            .map(|slot| SealedSlot {
                enc: decode_array(&slot.enc).unwrap_or_default(),
                ct: decode(&slot.ct).unwrap_or_default(),
            })
            .collect();
        let mut fiches = BTreeMap::new();
        let mut order = Vec::with_capacity(json.fiches.len());
        for fiche in json.fiches {
            let Ok(id) = fiche.id.parse::<FicheId>() else {
                continue;
            };
            let body = SealedBody {
                iv: decode_array(&fiche.iv).unwrap_or_default(),
                ct: decode(&fiche.ct).unwrap_or_default(),
            };
            order.push(id.clone());
            if fiches.insert(id, body).is_some() {
                return Err(Kind::InvalidVault("two fiches share an identifier").into());
            }
        }
        Ok(Self {
            version: json.version,
            kdf,
            slots,
            fiches,
            order,
        })
    }
}
