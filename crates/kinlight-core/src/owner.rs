// Rust guideline compliant 2026-11-30
//! The editable vault of the owner.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Debug, Formatter};

use zeroize::Zeroizing;

use crate::crypto::{Identity, Kdf, PublicKey, SealedBody, pad, random};
use crate::error::{Kind, Result};
use crate::limits::{MAX_BENEFICIARIES, MAX_ENTRIES};
use crate::slot::{BeneficiaryRecord, KeyRing, SlotBody, decode_array, encode, encode_key};
use crate::{
    BeneficiaryId, CodeHolder, Entry, EntryId, FORMAT_REVISION, Passphrase, PersonName, Vault,
    Version,
};

/// How many seconds a clock may be behind before the owner is told.
///
/// Two devices on time commonly differ by a few seconds, and quick saves move the version a little
/// ahead of the clock: neither deserves a warning. Agreed with the product owner on 2026-12-16.
const CLOCK_TOLERANCE: u32 = 60;

/// A vault opened by its owner, who can read and change everything.
///
/// Changes stay in memory until [`save`](Self::save) produces a new encrypted [`Vault`].
///
/// # Examples
///
/// ```
/// use kinlight_core::{Entry, OwnerVault, Passphrase, PersonName, Unlocked, Vault};
///
/// # fn main() -> kinlight_core::Result<()> {
/// let passphrase = Passphrase::new("CHERRY-MOUNTAIN-LAMP-VIOLIN-OCEAN-TIGER");
/// let mut owner = OwnerVault::create(PersonName::new("Mary", "Poppins")?, &passphrase)?;
/// owner.add_entry(Entry::new("Bank (SAMPLE)"))?;
/// let json = owner.save("20261216_112543".parse()?)?.to_json();
///
/// let Unlocked::Owner(reopened) = Vault::from_json(&json)?.unlock(&passphrase)? else {
///     panic!("this is the passphrase of the owner");
/// };
/// assert_eq!(reopened.entries().len(), 1);
/// # Ok(())
/// # }
/// ```
pub struct OwnerVault {
    /// Version of the opened file, then of the last save. The next one must be higher.
    latest: Option<Version>,
    kdf: Kdf,
    key: PublicKey,
    name: PersonName,
    entries: Vec<Record>,
    beneficiaries: Vec<Beneficiary>,
    /// Entries of the opened file that could not be read and that a save would erase.
    damaged: usize,
}

struct Record {
    id: EntryId,
    entry: Entry,
    visible_to: BTreeSet<BeneficiaryId>,
}

/// A person who may read part of the vault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beneficiary {
    id: BeneficiaryId,
    name: PersonName,
    key: PublicKey,
}

impl Beneficiary {
    /// Returns the identifier, stable across saves.
    #[must_use]
    pub fn id(&self) -> &BeneficiaryId {
        &self.id
    }

    /// Returns the name of the person.
    #[must_use]
    pub fn name(&self) -> &PersonName {
        &self.name
    }
}

impl OwnerVault {
    /// Creates an empty vault. There is no recovery if this passphrase is lost.
    ///
    /// # Errors
    ///
    /// Fails when the passphrase does not come from [`Passphrase::generate`], or a name is too long.
    pub fn create(name: PersonName, passphrase: &Passphrase) -> Result<Self> {
        name.check()?;
        passphrase.check_drawn()?;
        let kdf = Kdf::generate()?;
        Ok(Self {
            latest: None,
            kdf,
            key: derive_public(&kdf, passphrase),
            name,
            entries: Vec::new(),
            beneficiaries: Vec::new(),
            damaged: 0,
        })
    }

    /// Rebuilds a vault that nobody else can read yet, from the content of the owner slot.
    pub(crate) fn restore(
        version: Version,
        kdf: Kdf,
        key: PublicKey,
        name: PersonName,
        entries: Vec<(EntryId, Entry)>,
    ) -> Self {
        let record = |(id, entry)| Record {
            id,
            entry,
            visible_to: BTreeSet::new(),
        };
        Self {
            latest: Some(version),
            kdf,
            key,
            name,
            entries: entries.into_iter().map(record).collect(),
            beneficiaries: Vec::new(),
            damaged: 0,
        }
    }

    /// Completes [`restore`](Self::restore) with the number of entries that could not be read.
    pub(crate) fn with_damaged(mut self, count: usize) -> Self {
        self.damaged = count;
        self
    }

    /// Completes [`restore`](Self::restore) with the beneficiaries and what each one sees.
    pub(crate) fn with_people(
        mut self,
        records: Vec<BeneficiaryRecord>,
        mut visibility: BTreeMap<EntryId, Vec<BeneficiaryId>>,
    ) -> Result<Self> {
        for record in records {
            self.beneficiaries.push(Beneficiary {
                id: record.id,
                name: PersonName::new(&record.first_name, &record.last_name)?,
                key: PublicKey(decode_array(&record.public_key)?),
            });
        }
        sort_by_name(&mut self.beneficiaries);

        let known: BTreeSet<_> = self.beneficiaries.iter().map(|b| b.id.clone()).collect();
        for record in &mut self.entries {
            record.visible_to = visibility
                .remove(&record.id)
                .into_iter()
                .flatten()
                .collect();
            if !record.visible_to.is_subset(&known) {
                return Err(Kind::InvalidVault("an entry is shared with nobody known").into());
            }
        }
        Ok(self)
    }

    pub(crate) fn kdf(&self) -> &Kdf {
        &self.kdf
    }

    /// Returns the name of the owner.
    #[must_use]
    pub fn name(&self) -> &PersonName {
        &self.name
    }

    /// Returns how many entries of the opened file are missing or damaged.
    ///
    /// When it is not zero, the owner must be warned and told to try another copy of the vault:
    /// [`save`](Self::save) fails until [`accept_loss`](Self::accept_loss) is called. The titles
    /// are encrypted with the entries, so nothing can tell which ones are affected.
    #[must_use]
    pub fn damaged_count(&self) -> usize {
        self.damaged
    }

    /// Gives up the damaged entries, which the next saved files will not contain.
    ///
    /// Call it only after the owner explicitly agreed: there is no way back from this file.
    pub fn accept_loss(&mut self) {
        self.damaged = 0;
    }

    /// Returns every readable entry. Sorted by title when the vault is opened, new ones last.
    pub fn entries(&self) -> impl ExactSizeIterator<Item = (&EntryId, &Entry)> {
        self.entries
            .iter()
            .map(|record| (&record.id, &record.entry))
    }

    /// Adds an entry that no beneficiary can see yet.
    ///
    /// # Errors
    ///
    /// Fails when the title is blank, a text is too long, or the vault has
    /// [`MAX_ENTRIES`](crate::MAX_ENTRIES).
    pub fn add_entry(&mut self, entry: Entry) -> Result<EntryId> {
        if self.entries.len() >= MAX_ENTRIES {
            return Err(Kind::TooManyEntries.into());
        }
        entry.check()?;
        let id = EntryId::generate()?;
        self.entries.push(Record {
            id: id.clone(),
            entry,
            visible_to: BTreeSet::new(),
        });
        Ok(id)
    }

    /// Replaces the content of an entry. The people who see it do not change.
    ///
    /// # Errors
    ///
    /// Fails when the title is blank, a text is too long, or the entry does not exist.
    pub fn update_entry(&mut self, id: &EntryId, entry: Entry) -> Result<()> {
        entry.check()?;
        self.record_mut(id)?.entry = entry;
        Ok(())
    }

    /// Deletes an entry.
    ///
    /// # Errors
    ///
    /// Fails when the entry does not exist.
    pub fn remove_entry(&mut self, id: &EntryId) -> Result<()> {
        let at = self.entries.iter().position(|record| record.id == *id);
        self.entries.remove(at.ok_or(Kind::UnknownEntry)?);
        Ok(())
    }

    /// Returns the beneficiaries, sorted by last name then first name.
    #[must_use]
    pub fn beneficiaries(&self) -> &[Beneficiary] {
        &self.beneficiaries
    }

    /// Adds a person from their public key. They see nothing until the owner decides so.
    pub(crate) fn add_key(&mut self, name: PersonName, key: PublicKey) -> Result<BeneficiaryId> {
        if self.beneficiaries.len() >= MAX_BENEFICIARIES {
            return Err(Kind::TooManyBeneficiaries.into());
        }
        name.check()?;
        self.check_name_free(&name, None)?;
        self.check_key_free(key, None)?;
        let id = BeneficiaryId::generate()?;
        self.beneficiaries.push(Beneficiary {
            id: id.clone(),
            name,
            key,
        });
        sort_by_name(&mut self.beneficiaries);
        Ok(id)
    }

    /// Replaces the public key of a person who chose a new passphrase.
    pub(crate) fn replace_key(&mut self, id: &BeneficiaryId, key: PublicKey) -> Result<()> {
        self.check_key_free(key, Some(id))?;
        self.beneficiary_mut(id)?.key = key;
        Ok(())
    }

    /// Changes the name of a beneficiary.
    ///
    /// # Errors
    ///
    /// Fails when the name is too long, another beneficiary has it, or the person does not exist.
    pub fn rename_beneficiary(&mut self, id: &BeneficiaryId, name: PersonName) -> Result<()> {
        name.check()?;
        self.check_name_free(&name, Some(id))?;
        self.beneficiary_mut(id)?.name = name;
        sort_by_name(&mut self.beneficiaries);
        Ok(())
    }

    /// Removes a beneficiary from the next saved files.
    ///
    /// Files already distributed cannot be revoked: the person keeps what they showed.
    ///
    /// # Errors
    ///
    /// Fails when the person does not exist.
    pub fn remove_beneficiary(&mut self, id: &BeneficiaryId) -> Result<()> {
        let at = self.beneficiaries.iter().position(|b| b.id == *id);
        self.beneficiaries
            .remove(at.ok_or(Kind::UnknownBeneficiary)?);
        for record in &mut self.entries {
            record.visible_to.remove(id);
        }
        Ok(())
    }

    /// Opens or closes an entry to a beneficiary.
    ///
    /// # Errors
    ///
    /// Fails when the entry or the person does not exist.
    pub fn set_visible(
        &mut self,
        entry: &EntryId,
        beneficiary: &BeneficiaryId,
        visible: bool,
    ) -> Result<()> {
        self.beneficiary_mut(beneficiary)?;
        let record = self.record_mut(entry)?;
        if visible {
            record.visible_to.insert(beneficiary.clone());
        } else {
            record.visible_to.remove(beneficiary);
        }
        Ok(())
    }

    /// Returns the entries a beneficiary sees, to preview the vault as this person.
    ///
    /// # Errors
    ///
    /// Fails when the person does not exist.
    pub fn view_as<'a>(
        &'a self,
        id: &'a BeneficiaryId,
    ) -> Result<impl Iterator<Item = (&'a EntryId, &'a Entry)>> {
        if !self.beneficiaries.iter().any(|b| b.id == *id) {
            return Err(Kind::UnknownBeneficiary.into());
        }
        Ok(self
            .entries
            .iter()
            .filter(move |record| record.visible_to.contains(id))
            .map(|record| (&record.id, &record.entry)))
    }

    /// Changes the passphrase of the owner, effective in the next saved file.
    ///
    /// Older files still open with the old passphrase.
    ///
    /// # Errors
    ///
    /// Fails when the passphrase does not come from [`Passphrase::generate`] or is the one of a
    /// beneficiary.
    pub fn change_passphrase(&mut self, passphrase: &Passphrase) -> Result<()> {
        passphrase.check_drawn()?;
        let key = derive_public(&self.kdf, passphrase);
        if self.beneficiaries.iter().any(|b| b.key == key) {
            return Err(Kind::PassphraseInUse.into());
        }
        self.key = key;
        Ok(())
    }

    /// Encrypts everything into a new vault, with new entry keys and a new order.
    ///
    /// `now` is the current UTC time. It becomes the version of the new vault, unless the opened or
    /// last saved file already has this version or a higher one. The new version is then one second
    /// after that file, because a higher version must always mean a newer file: people keep the
    /// highest one. Read the result with [`Vault::version`].
    ///
    /// For example, a file saved on 2026-12-16 and changed on an old phone that believes it is 2024
    /// would otherwise look older than the file it replaces. Two saves in the same second follow
    /// the same rule. See [`is_clock_behind`](Self::is_clock_behind) to warn the owner.
    ///
    /// # Errors
    ///
    /// Fails when the vault has beneficiaries and an entry is visible to none of them, see
    /// [`Error::orphan_entries`](crate::Error::orphan_entries). Also fails when saving would erase
    /// damaged entries and the owner has not called [`accept_loss`](Self::accept_loss).
    pub fn save(&mut self, now: Version) -> Result<Vault> {
        if self.damaged > 0 {
            return Err(Kind::DamagedEntries.into());
        }
        self.check_no_orphan()?;
        let version = match &self.latest {
            Some(latest) if now <= *latest => latest.plus_seconds(1)?,
            _ => now,
        };

        let mut keys = KeyRing::new();
        let mut entries = BTreeMap::new();
        for record in &self.entries {
            let mut json = Zeroizing::new(serde_json::to_vec(&record.entry)?);
            pad(&mut json);
            let (key, body) = SealedBody::seal(version.as_str(), record.id.as_str(), &json)?;
            keys.insert(record.id.clone(), encode_key(&key));
            entries.insert(record.id.clone(), body);
        }

        let mut slots = Vec::with_capacity(self.beneficiaries.len() + 1);
        for person in &self.beneficiaries {
            let visible = self
                .entries
                .iter()
                .filter(|record| record.visible_to.contains(&person.id))
                .map(|record| (record.id.clone(), keys[&record.id].clone()))
                .collect();
            slots.push(SlotBody::beneficiary(&person.name, visible).seal(person.key, &version)?);
        }
        slots.push(self.owner_slot(keys).seal(self.key, &version)?);

        let vault = Vault {
            version,
            revision: FORMAT_REVISION,
            kdf: self.kdf,
            slots: shuffle(slots)?,
            order: shuffle(entries.keys().cloned().collect())?,
            entries,
        };
        self.latest = Some(vault.version.clone());
        Ok(vault)
    }

    /// Tells whether `now` is clearly earlier than the opened or last saved file.
    ///
    /// The clock of this device, or of the one that wrote the file, is then wrong.
    /// [`save`](Self::save) still works, but the version it writes is not the real time: the owner
    /// should be told to check the date of the device. Ask before saving.
    #[must_use]
    pub fn is_clock_behind(&self, now: &Version) -> bool {
        let limit = now.plus_seconds(CLOCK_TOLERANCE);
        self.latest
            .as_ref()
            .is_some_and(|latest| limit.is_ok_and(|limit| limit < *latest))
    }

    fn owner_slot(&self, keys: KeyRing) -> SlotBody {
        SlotBody::Owner {
            first_name: self.name.first().to_owned(),
            last_name: self.name.last().to_owned(),
            keys,
            beneficiaries: self
                .beneficiaries
                .iter()
                .map(|person| BeneficiaryRecord {
                    id: person.id.clone(),
                    first_name: person.name.first().to_owned(),
                    last_name: person.name.last().to_owned(),
                    public_key: encode(&person.key.0),
                })
                .collect(),
            visibility: self
                .entries
                .iter()
                .map(|record| {
                    let people = record.visible_to.iter().cloned().collect();
                    (record.id.clone(), people)
                })
                .collect(),
        }
    }

    /// As soon as there is a beneficiary, an entry that nobody sees would be lost with the owner.
    fn check_no_orphan(&self) -> Result<()> {
        if self.beneficiaries.is_empty() {
            return Ok(());
        }
        let orphans: Vec<_> = self
            .entries
            .iter()
            .filter(|record| record.visible_to.is_empty())
            .map(|record| record.id.clone())
            .collect();
        if orphans.is_empty() {
            Ok(())
        } else {
            Err(Kind::OrphanEntries(orphans).into())
        }
    }

    fn check_name_free(&self, name: &PersonName, except: Option<&BeneficiaryId>) -> Result<()> {
        let key = name.sort_key();
        let mut others = self.others(except);
        if others.any(|b| b.name.sort_key() == key) {
            return Err(Kind::DuplicateName.into());
        }
        Ok(())
    }

    /// Two people with the same passphrase would open the same slot and see the wrong view.
    /// Returns the person who opens the vault with the passphrase behind `key`.
    pub(crate) fn holder_of(&self, key: PublicKey) -> Option<CodeHolder> {
        if self.key == key {
            return Some(CodeHolder::Owner);
        }
        let person = self.beneficiaries.iter().find(|b| b.key == key)?;
        Some(CodeHolder::Beneficiary(person.id.clone()))
    }

    fn check_key_free(&self, key: PublicKey, except: Option<&BeneficiaryId>) -> Result<()> {
        if self.key == key || self.others(except).any(|b| b.key == key) {
            return Err(Kind::PassphraseInUse.into());
        }
        Ok(())
    }

    fn others<'a>(
        &'a self,
        except: Option<&'a BeneficiaryId>,
    ) -> impl Iterator<Item = &'a Beneficiary> {
        self.beneficiaries
            .iter()
            .filter(move |b| Some(&b.id) != except)
    }

    fn record_mut(&mut self, id: &EntryId) -> Result<&mut Record> {
        let record = self.entries.iter_mut().find(|record| record.id == *id);
        Ok(record.ok_or(Kind::UnknownEntry)?)
    }

    fn beneficiary_mut(&mut self, id: &BeneficiaryId) -> Result<&mut Beneficiary> {
        let person = self.beneficiaries.iter_mut().find(|b| b.id == *id);
        Ok(person.ok_or(Kind::UnknownBeneficiary)?)
    }
}

impl Debug for OwnerVault {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("OwnerVault")
            .field("entries", &self.entries.len())
            .field("beneficiaries", &self.beneficiaries.len())
            .field("damaged", &self.damaged)
            .finish_non_exhaustive()
    }
}

pub(crate) fn derive_public(kdf: &Kdf, passphrase: &Passphrase) -> PublicKey {
    Identity::from_seed(&kdf.derive(passphrase.as_bytes())).public()
}

fn sort_by_name(people: &mut [Beneficiary]) {
    people.sort_by_cached_key(|b| b.name.sort_key());
}

/// Returns the items in a random order, so that a position in the file says nothing.
fn shuffle<T>(items: Vec<T>) -> Result<Vec<T>> {
    let mut drawn = items
        .into_iter()
        .map(|item| Ok((random::<8>()?, item)))
        .collect::<Result<Vec<_>>>()?;
    drawn.sort_by_key(|(rank, _)| *rank);
    Ok(drawn.into_iter().map(|(_, item)| item).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MAX_NOTES_CHARS, Unlocked};

    /// A limit lowered later must not close an older vault: only writing checks it.
    #[test]
    fn a_text_above_its_limit_is_still_saved_and_read() {
        let passphrase = Passphrase::new("CHERRY-MOUNTAIN-LAMP-VIOLIN-OCEAN-TIGER");
        let name = PersonName::new("Fake", "Person").unwrap();
        let mut owner = OwnerVault::create(name, &passphrase).unwrap();
        let id = owner.add_entry(Entry::new("Fake")).unwrap();
        let long = "n".repeat(MAX_NOTES_CHARS + 1);
        owner.record_mut(&id).unwrap().entry.notes.clone_from(&long);
        let vault = owner.save("20261224_100000".parse().unwrap()).unwrap();

        let Unlocked::Owner(reopened) = vault.unlock(&passphrase).unwrap() else {
            panic!("this is the passphrase of the owner");
        };
        let (_, entry) = reopened.entries().next().unwrap();
        assert!(entry.notes == long);
    }
}
