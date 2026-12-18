// Rust guideline compliant 2026-11-30
//! The editable vault of the owner.

use std::fmt::{self, Debug, Formatter};

use kinlight_core::{CodeHolder, InvitationCode, PersonName};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::entry::copy_all;
use crate::invitation::{read_passphrase, to_list};
use crate::{Entry, Error, Vault};

/// Value of `holder` for the code of the owner. Not an identifier: the page compares with it.
const OWNER_HOLDER: &str = "owner";

/// What the page needs to know about a received code before using it.
#[wasm_bindgen]
#[derive(Debug)]
pub struct CodeCheck {
    code: String,
    holder: Option<String>,
}

#[wasm_bindgen]
impl CodeCheck {
    /// Returns the code in its normal form, `KL1-XXXX-XXXX-...`.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn code(&self) -> String {
        self.code.clone()
    }

    /// Returns `owner`, the identifier of a beneficiary, or nothing when nobody has this code.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn holder(&self) -> Option<String> {
        self.holder.clone()
    }
}

/// A vault opened by its owner, who can read and change everything.
///
/// Changes stay in memory until `save` produces a new encrypted vault. Methods that take an
/// identifier fail with `not_found` when it does not exist in this vault.
#[wasm_bindgen]
pub struct OwnerVault(pub(crate) kinlight_core::OwnerVault);

#[wasm_bindgen]
impl OwnerVault {
    /// Creates an empty vault. There is no recovery if this passphrase is lost.
    ///
    /// # Errors
    ///
    /// Fails with `invalid_name` when a name is blank, or `unusable_passphrase` when the passphrase
    /// does not come from `generatePassphrase`.
    pub fn create(first_name: &str, last_name: &str, passphrase: String) -> Result<Self, Error> {
        let passphrase = read_passphrase(passphrase);
        let name = PersonName::new(first_name, last_name)?;
        Ok(Self(kinlight_core::OwnerVault::create(name, &passphrase)?))
    }

    /// Returns the name of the owner, such as `Bob RAZOWSKI`.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn name(&self) -> String {
        self.0.name().to_string()
    }

    /// Returns how many entries of the opened file are missing or damaged.
    ///
    /// When it is not zero, the page must warn the owner and suggest another copy of the vault.
    #[wasm_bindgen(getter, js_name = damagedCount)]
    #[must_use]
    pub fn damaged_count(&self) -> usize {
        self.0.damaged_count()
    }

    /// Gives up the damaged entries, only after the owner explicitly agreed.
    #[wasm_bindgen(js_name = acceptLoss)]
    pub fn accept_loss(&mut self) {
        self.0.accept_loss();
    }

    /// Returns copies of every readable entry.
    #[must_use]
    pub fn entries(&self) -> Vec<Entry> {
        copy_all(self.0.entries())
    }

    /// Adds an entry that no beneficiary can see yet, and returns its identifier.
    ///
    /// # Errors
    ///
    /// Fails with `missing_title`.
    #[wasm_bindgen(js_name = addEntry)]
    pub fn add_entry(&mut self, entry: &Entry) -> Result<String, Error> {
        Ok(self.0.add_entry(entry.content.clone())?.to_string())
    }

    /// Replaces the content of an entry. The people who see it do not change.
    ///
    /// # Errors
    ///
    /// Fails with `missing_title` or `not_found`.
    #[wasm_bindgen(js_name = updateEntry)]
    pub fn update_entry(&mut self, id: &str, entry: &Entry) -> Result<(), Error> {
        Ok(self.0.update_entry(&id.parse()?, entry.content.clone())?)
    }

    /// Deletes an entry.
    ///
    /// # Errors
    ///
    /// Fails with `not_found`.
    #[wasm_bindgen(js_name = removeEntry)]
    pub fn remove_entry(&mut self, id: &str) -> Result<(), Error> {
        Ok(self.0.remove_entry(&id.parse()?)?)
    }

    /// Returns the beneficiaries, sorted by last name then first name.
    #[must_use]
    pub fn beneficiaries(&self) -> Vec<Beneficiary> {
        let people = self.0.beneficiaries().iter();
        people.cloned().map(Beneficiary).collect()
    }

    /// Reads a received code and tells whether somebody of the vault already has it. Fast.
    ///
    /// # Errors
    ///
    /// Fails with `invalid_code` or `foreign_code`.
    #[wasm_bindgen(js_name = checkCode)]
    pub fn check_code(&self, code: &str) -> Result<CodeCheck, Error> {
        let code: InvitationCode = code.parse()?;
        let holder = self.0.code_holder(&code)?.map(|holder| match holder {
            CodeHolder::Owner => OWNER_HOLDER.to_owned(),
            CodeHolder::Beneficiary(id) => id.to_string(),
        });
        Ok(CodeCheck {
            code: code.to_string(),
            holder,
        })
    }

    /// Computes the control words of a received code, in order. Slow on purpose.
    ///
    /// The owner compares them by phone with the ones the beneficiary reads, before adding them.
    ///
    /// # Errors
    ///
    /// Fails with `invalid_code` or `foreign_code`.
    #[wasm_bindgen(js_name = controlWords)]
    pub fn control_words(&self, code: &str) -> Result<Vec<String>, Error> {
        let code: InvitationCode = code.parse()?;
        Ok(to_list(&self.0.control_words(&code)?))
    }

    /// Adds a beneficiary, who sees nothing yet, and returns their identifier.
    ///
    /// # Errors
    ///
    /// Fails with `invalid_name`, `duplicate_name`, `invalid_code`, `foreign_code`,
    /// `passphrase_in_use` or `too_many_beneficiaries`.
    #[wasm_bindgen(js_name = addBeneficiary)]
    pub fn add_beneficiary(
        &mut self,
        first_name: &str,
        last_name: &str,
        code: &str,
    ) -> Result<String, Error> {
        let name = PersonName::new(first_name, last_name)?;
        Ok(self.0.add_beneficiary(name, &code.parse()?)?.to_string())
    }

    /// Changes the name of a beneficiary.
    ///
    /// # Errors
    ///
    /// Fails with `invalid_name`, `duplicate_name` or `not_found`.
    #[wasm_bindgen(js_name = renameBeneficiary)]
    pub fn rename_beneficiary(
        &mut self,
        id: &str,
        first_name: &str,
        last_name: &str,
    ) -> Result<(), Error> {
        let name = PersonName::new(first_name, last_name)?;
        Ok(self.0.rename_beneficiary(&id.parse()?, name)?)
    }

    /// Gives a beneficiary a new passphrase, from a new code. What they see does not change.
    ///
    /// # Errors
    ///
    /// Fails with `invalid_code`, `foreign_code`, `passphrase_in_use` or `not_found`.
    #[wasm_bindgen(js_name = replaceCode)]
    pub fn replace_code(&mut self, id: &str, code: &str) -> Result<(), Error> {
        Ok(self.0.replace_code(&id.parse()?, &code.parse()?)?)
    }

    /// Removes a beneficiary from the next saved files. Files already sent still open for them.
    ///
    /// # Errors
    ///
    /// Fails with `not_found`.
    #[wasm_bindgen(js_name = removeBeneficiary)]
    pub fn remove_beneficiary(&mut self, id: &str) -> Result<(), Error> {
        Ok(self.0.remove_beneficiary(&id.parse()?)?)
    }

    /// Opens or closes an entry to a beneficiary.
    ///
    /// # Errors
    ///
    /// Fails with `not_found`.
    #[wasm_bindgen(js_name = setVisible)]
    pub fn set_visible(
        &mut self,
        entry: &str,
        beneficiary: &str,
        visible: bool,
    ) -> Result<(), Error> {
        let (entry, beneficiary) = (entry.parse()?, beneficiary.parse()?);
        Ok(self.0.set_visible(&entry, &beneficiary, visible)?)
    }

    /// Returns copies of the entries a beneficiary sees.
    ///
    /// # Errors
    ///
    /// Fails with `not_found`.
    #[wasm_bindgen(js_name = viewAs)]
    pub fn view_as(&self, beneficiary: &str) -> Result<Vec<Entry>, Error> {
        Ok(copy_all(self.0.view_as(&beneficiary.parse()?)?))
    }

    /// Changes the passphrase of the owner, effective in the next saved file. Slow on purpose.
    ///
    /// # Errors
    ///
    /// Fails with `unusable_passphrase` or `passphrase_in_use`.
    #[wasm_bindgen(js_name = changePassphrase)]
    pub fn change_passphrase(&mut self, passphrase: String) -> Result<(), Error> {
        Ok(self.0.change_passphrase(&read_passphrase(passphrase))?)
    }

    /// Encrypts everything into a new vault. `now` is the UTC time, as `YYYYMMDD_HHMMSS`.
    ///
    /// Read `version` on the result: it is later than `now` when the clock is behind the opened or
    /// last saved file, so that a higher version always means a newer file.
    ///
    /// # Errors
    ///
    /// Fails with `damaged_entries` until `acceptLoss` is called. Fails with `orphan_entries` when
    /// there are beneficiaries and none of them sees an entry: the `entryIds` property of the error
    /// lists these entries.
    pub fn save(&mut self, now: &str) -> Result<Vault, Error> {
        Ok(Vault(self.0.save(now.parse()?)?))
    }

    /// Tells whether `now` is clearly earlier than the opened or last saved file.
    ///
    /// The page must then tell the owner to check the date of the device. Ask before `save`.
    ///
    /// # Errors
    ///
    /// Fails with `unexpected` when `now` is not written as `YYYYMMDD_HHMMSS`.
    #[wasm_bindgen(js_name = isClockBehind)]
    pub fn is_clock_behind(&self, now: &str) -> Result<bool, Error> {
        Ok(self.0.is_clock_behind(&now.parse()?))
    }
}

impl Debug for OwnerVault {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("OwnerVault").finish_non_exhaustive()
    }
}

/// A person who may read part of the vault.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Beneficiary(kinlight_core::Beneficiary);

#[wasm_bindgen]
impl Beneficiary {
    /// Returns the identifier, stable across saves.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn id(&self) -> String {
        self.0.id().to_string()
    }

    /// Returns the full name, such as `Bob RAZOWSKI`.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn name(&self) -> String {
        self.0.name().to_string()
    }

    /// Returns the first name, to fill the form that changes it.
    #[wasm_bindgen(getter, js_name = firstName)]
    #[must_use]
    pub fn first_name(&self) -> String {
        self.0.name().first().to_owned()
    }

    /// Returns the last name as it was typed, to fill the form that changes it.
    #[wasm_bindgen(getter, js_name = lastName)]
    #[must_use]
    pub fn last_name(&self) -> String {
        self.0.name().last().to_owned()
    }
}
