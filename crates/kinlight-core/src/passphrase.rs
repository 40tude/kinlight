// Rust guideline compliant 2026-11-30
//! The personal secret that opens a vault.

use std::fmt::{self, Debug, Formatter};

use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

use crate::error::{Kind, Result};

/// The personal secret that opens a vault, such as `VELO-NUAGE-TARTINE-PHARE-GIRAFE`.
///
/// Letter case does not matter: the text is converted to uppercase, so a phone that capitalizes
/// the first letter gives the same result as a keyboard that does not. Everything else counts:
/// hyphens, accents and spaces. Memory is wiped on drop.
///
/// Any text is accepted here, so that a mistyped passphrase is simply a wrong one and there is no
/// hint to leak. The rules on the choice of a passphrase apply when a person picks it.
pub struct Passphrase(Zeroizing<String>);

impl Passphrase {
    /// Reads a passphrase as typed by a person.
    #[must_use]
    pub fn new(text: impl AsRef<str>) -> Self {
        // Uppercasing can break NFC (for some rare letters), hence the second normalization.
        let composed = Zeroizing::new(text.as_ref().nfc().collect::<String>());
        let upper = Zeroizing::new(composed.to_uppercase());
        Self(Zeroizing::new(upper.nfc().collect()))
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }

    /// Checks the rules that apply when a person picks a new passphrase.
    pub(crate) fn check_usable(&self) -> Result<()> {
        let blank = |c: char| c.is_whitespace() || c.is_control();
        if self.0.is_empty() || self.0.contains(blank) {
            return Err(Kind::UnusablePassphrase.into());
        }
        Ok(())
    }
}

impl Debug for Passphrase {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("Passphrase(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(a: &str, b: &str) -> bool {
        Passphrase::new(a).as_bytes() == Passphrase::new(b).as_bytes()
    }

    #[test]
    fn case_and_unicode_form_do_not_matter() {
        assert!(same("Velo-nuage", "VELO-NUAGE"));
        // "é" typed as one code point or as "e" + combining accent.
        assert!(same("v\u{e9}lo", "ve\u{301}lo"));
    }

    #[test]
    fn spaces_hyphens_and_accents_matter() {
        assert!(!same("VELO-NUAGE", "VELO NUAGE"));
        assert!(!same("VELO-NUAGE", "VELO-NUAGE "));
        assert!(!same("VELO-NUAGE", "VELONUAGE"));
        assert!(!same("VELO", "V\u{c9}LO"));
    }

    #[test]
    fn a_passphrase_with_a_space_cannot_be_chosen() {
        assert!(Passphrase::new("VELO-NUAGE").check_usable().is_ok());
        for bad in [
            "",
            " ",
            "VELO NUAGE",
            "VELO-NUAGE ",
            "VELO-\u{a0}NUAGE",
            "VELO\tNUAGE",
        ] {
            let err = Passphrase::new(bad).check_usable().unwrap_err();
            assert!(err.is_unusable_passphrase());
        }
    }

    #[test]
    fn debug_hides_the_secret() {
        let shown = format!("{:?}", Passphrase::new("VELO-NUAGE"));
        assert!(shown.contains("Passphrase"));
        assert!(!shown.contains("VELO"));
    }
}
