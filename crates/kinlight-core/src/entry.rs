// Rust guideline compliant 2026-11-30
//! Decrypted content: entries and the names of people.

use std::fmt::{self, Debug, Display, Formatter};

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::error::{Kind, Result};
use crate::limits::{
    MAX_FIRST_NAME_CHARS, MAX_LAST_NAME_CHARS, MAX_LOGIN_CHARS, MAX_NOTES_CHARS,
    MAX_PASSWORD_CHARS, MAX_PROCEDURE_CHARS, MAX_TITLE_CHARS, MAX_URL_CHARS, check_length,
};

/// One element of the vault: an account, a device, a contract and its procedure.
///
/// Only the title is required. `Debug` shows no content, and memory is wiped on drop.
#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct Entry {
    /// Name shown in the list of entries.
    pub title: String,
    /// Web address of the service.
    #[serde(default)]
    pub url: String,
    /// Account name on the service.
    #[serde(default)]
    pub login: String,
    /// Secret that opens the account; never opens the vault.
    #[serde(default)]
    pub password: String,
    /// Checklist, one step per line.
    #[serde(default)]
    pub procedure: String,
    /// Free text.
    #[serde(default)]
    pub notes: String,
}

impl Entry {
    /// Creates an entry with a title and empty fields.
    ///
    /// # Examples
    ///
    /// ```
    /// use kinlight_core::Entry;
    ///
    /// let mut entry = Entry::new("Bank (SAMPLE)");
    /// entry.procedure = "Appeler la banque\nDemander le service successions".into();
    /// ```
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            url: String::new(),
            login: String::new(),
            password: String::new(),
            procedure: String::new(),
            notes: String::new(),
        }
    }

    pub(crate) fn check(&self) -> Result<()> {
        if self.title.trim().is_empty() {
            return Err(Kind::MissingTitle.into());
        }
        check_length(&self.title, MAX_TITLE_CHARS)?;
        check_length(&self.url, MAX_URL_CHARS)?;
        check_length(&self.login, MAX_LOGIN_CHARS)?;
        check_length(&self.password, MAX_PASSWORD_CHARS)?;
        check_length(&self.procedure, MAX_PROCEDURE_CHARS)?;
        check_length(&self.notes, MAX_NOTES_CHARS)
    }

    /// Key giving entries a stable order, because the file stores them shuffled.
    pub(crate) fn sort_key(&self) -> String {
        self.title.to_lowercase()
    }
}

impl Debug for Entry {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry").finish_non_exhaustive()
    }
}

/// First and last name of a person, both required.
///
/// Displayed as `Bob RAZOWSKI`. `Debug` does not show the name.
#[derive(Clone, PartialEq, Eq)]
pub struct PersonName {
    first: String,
    last: String,
}

impl PersonName {
    /// Creates a name, ignoring spaces around each part.
    ///
    /// # Errors
    ///
    /// Fails when the first or the last name is empty.
    pub fn new(first: impl AsRef<str>, last: impl AsRef<str>) -> Result<Self> {
        let clean = |part: &str| part.trim().nfc().collect::<String>();
        let (first, last) = (clean(first.as_ref()), clean(last.as_ref()));
        if first.is_empty() || last.is_empty() {
            return Err(Kind::InvalidName.into());
        }
        Ok(Self { first, last })
    }

    /// Refuses a name too long to be written. A name read from a vault is not checked.
    pub(crate) fn check(&self) -> Result<()> {
        check_length(&self.first, MAX_FIRST_NAME_CHARS)?;
        check_length(&self.last, MAX_LAST_NAME_CHARS)
    }

    /// Returns the first name.
    #[must_use]
    pub fn first(&self) -> &str {
        &self.first
    }

    /// Returns the last name as it was typed.
    #[must_use]
    pub fn last(&self) -> &str {
        &self.last
    }

    /// Key used to sort people by last name and to spot homonyms, ignoring case.
    pub(crate) fn sort_key(&self) -> (String, String) {
        (self.last.to_lowercase(), self.first.to_lowercase())
    }
}

impl Display for PersonName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.first, self.last.to_uppercase())
    }
}

impl Debug for PersonName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("PersonName(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_hides_the_content() {
        let mut entry = Entry::new("Faux titre");
        entry.password = "Fake-Secret".into();
        let shown = format!("{entry:?} {:?}", PersonName::new("Bob", "Razowski"));
        assert!(shown.contains("Entry"));
        for hidden in ["Faux", "Bob", "Razowski"] {
            assert!(!shown.contains(hidden));
        }
    }

    #[test]
    fn both_names_are_required() {
        assert!(PersonName::new("Bob", " ").unwrap_err().is_invalid_name());
        assert!(PersonName::new("", "Solo").unwrap_err().is_invalid_name());
        let name = PersonName::new(" Bob ", "Razowski").unwrap();
        assert_eq!(name.to_string(), "Bob RAZOWSKI");
    }

    #[test]
    fn both_names_empty_are_refused() {
        for (first, last) in [("", ""), ("  ", "\t"), ("", " ")] {
            assert!(PersonName::new(first, last).unwrap_err().is_invalid_name());
        }
    }

    #[test]
    fn polish_and_russian_names_are_kept_and_shown() {
        let polish = PersonName::new("Łukasz", "Wiśniewski").unwrap();
        assert_eq!(polish.to_string(), "Łukasz WIŚNIEWSKI");
        let russian = PersonName::new("Иван", "Петров").unwrap();
        assert_eq!(russian.first(), "Иван");
        assert_eq!(russian.last(), "Петров");
        assert_eq!(russian.to_string(), "Иван ПЕТРОВ");
    }

    #[test]
    fn homonyms_are_spotted_whatever_the_alphabet_or_the_case() {
        let typed = PersonName::new("иван", "ПЕТРОВ").unwrap();
        let other = PersonName::new("Иван", "Петров").unwrap();
        assert_eq!(typed.sort_key(), other.sort_key());
        let polish = PersonName::new("ŁUKASZ", "wiśniewski").unwrap();
        let again = PersonName::new("Łukasz", "Wiśniewski").unwrap();
        assert_eq!(polish.sort_key(), again.sort_key());
        assert_ne!(typed.sort_key(), polish.sort_key());
    }

    #[test]
    fn a_letter_and_its_accent_typed_apart_are_the_same_name() {
        // "ś" as one character, then as "s" followed by a combining accent (some keyboards).
        let whole = PersonName::new("Łukasz", "Wi\u{15b}niewski").unwrap();
        let apart = PersonName::new("Łukasz", "Wis\u{301}niewski").unwrap();
        assert!(whole == apart);
        assert_eq!(apart.last(), "Wi\u{15b}niewski");
    }
}
