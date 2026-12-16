// Rust guideline compliant 2026-11-30
//! The personal secret that opens a vault.

use std::fmt::{self, Debug, Formatter};

use zeroize::Zeroizing;

use crate::crypto::random;
use crate::error::{Kind, Result};
use crate::words;

/// Words in a passphrase: 66 bits of chance, out of reach even for someone who holds the file,
/// because each attempt costs one run of Argon2id.
const WORD_COUNT: usize = 6;

/// The personal secret that opens a vault, such as `BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER`.
///
/// Nobody picks their passphrase: [`generate`](Self::generate) draws six words at random, for the
/// owner as well as for the beneficiaries. Anything else is refused when a person is given access.
///
/// Letter case does not matter when typing. Everything else counts, hyphens and spaces included.
/// Memory is wiped on drop.
#[derive(Clone, PartialEq, Eq)]
pub struct Passphrase(Zeroizing<String>);

impl Passphrase {
    /// Draws a new passphrase: six random words of the English BIP-39 list.
    ///
    /// # Errors
    ///
    /// Fails when the system cannot provide random numbers.
    ///
    /// # Examples
    ///
    /// ```
    /// use kinlight_core::Passphrase;
    ///
    /// # fn main() -> kinlight_core::Result<()> {
    /// let drawn = Passphrase::generate()?;
    /// // Show `drawn.expose()`, let the person write it down, then check their copy.
    /// let typed = Passphrase::new(drawn.expose().to_lowercase());
    /// assert!(typed == drawn);
    /// # Ok(())
    /// # }
    /// ```
    pub fn generate() -> Result<Self> {
        let mut text = Zeroizing::new(String::new());
        for i in 0..WORD_COUNT {
            if i > 0 {
                text.push('-');
            }
            // 65536 is a multiple of 2048, so every word has the same chance.
            text.push_str(words::word(u16::from_be_bytes(random()?)));
        }
        Ok(Self::new(text.as_str()))
    }

    /// Reads a passphrase as typed by a person.
    ///
    /// Any text is accepted, so that a mistyped passphrase is simply a wrong one and there is no
    /// hint to leak.
    #[must_use]
    pub fn new(text: impl AsRef<str>) -> Self {
        Self(Zeroizing::new(text.as_ref().to_ascii_uppercase()))
    }

    /// Returns the passphrase in clear, to show it once to the person who must write it down.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }

    /// Refuses a passphrase that [`generate`](Self::generate) cannot have drawn.
    pub(crate) fn check_drawn(&self) -> Result<()> {
        let count = self.0.split('-').count();
        if count == WORD_COUNT && self.0.split('-').all(words::contains) {
            Ok(())
        } else {
            Err(Kind::UnusablePassphrase.into())
        }
    }
}

impl Debug for Passphrase {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("Passphrase(..)")
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    const FAKE: &str = "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER";

    #[test]
    fn drawn_passphrases_are_accepted_and_differ() {
        let drawn: Vec<_> = (0..200).map(|_| Passphrase::generate().unwrap()).collect();
        let distinct: BTreeSet<_> = drawn.iter().map(Passphrase::expose).collect();
        assert_eq!(distinct.len(), drawn.len());
        for passphrase in &drawn {
            assert!(passphrase.check_drawn().is_ok());
            let allowed = |c: char| c.is_ascii_uppercase() || c == '-';
            assert!(passphrase.expose().chars().all(allowed));
        }
        // 1200 draws reach both halves of the list, at every position.
        for position in 0..WORD_COUNT {
            let word = |p: &Passphrase| p.expose().split('-').nth(position).unwrap().to_owned();
            assert!(drawn.iter().any(|p| word(p).as_str() < "L"));
            assert!(drawn.iter().any(|p| word(p).as_str() > "L"));
        }
    }

    #[test]
    fn a_passphrase_invented_by_a_person_is_refused() {
        assert!(Passphrase::new(FAKE).check_drawn().is_ok());
        assert!(Passphrase::new(FAKE.to_lowercase()).check_drawn().is_ok());
        for bad in [
            "",
            "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE",
            "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER-OCEAN",
            "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER-",
            "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-",
            "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER ",
            "BICYCLE CLOUD TOAST CASTLE GIRAFFE RIVER",
            "JE-VOUS-AIME-TOUS-MES-ENFANTS",
        ] {
            let err = Passphrase::new(bad).check_drawn().unwrap_err();
            assert!(err.is_unusable_passphrase(), "{bad}");
        }
    }

    #[test]
    fn debug_hides_the_secret() {
        let shown = format!("{:?}", Passphrase::new(FAKE));
        assert!(shown.contains("Passphrase"));
        assert!(!shown.contains("BICYCLE"));
    }
}
