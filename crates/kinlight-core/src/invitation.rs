// Rust guideline compliant 2026-11-30
//! Invitation codes and control words.
//!
//! The page draws a passphrase for a future beneficiary and turns it into an invitation code, which is
//! not a secret and travels in clear. Both sides then compare four control words by voice, which
//! proves that nobody replaced the code on the way.

use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use base32ct::{Base32UpperUnpadded, Encoding};
use sha2::{Digest, Sha256};

use crate::crypto::{KEY_LEN, Kdf, PublicKey, SealedSlot};
use crate::error::{Error, Kind, Result};
use crate::owner::derive_public;
use crate::words::{WORD_BITS, word};
use crate::{BeneficiaryId, OwnerVault, Passphrase, PersonName, Vault};

/// Start of every code; the digit is the version of the code layout.
const PREFIX: &str = "KL1";
/// Characters per group, short enough to compare or dictate.
const GROUP: usize = 4;
/// Size of the vault tag and of the checksum. 32 bits make an undetected mistake very unlikely.
const TAG_LEN: usize = 4;
const CODE_LEN: usize = TAG_LEN + KEY_LEN + TAG_LEN;

/// Four words are quick to read aloud and carry 44 bits.
const WORD_COUNT: usize = 4;

/// What the page shows to a future beneficiary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invitation {
    code: InvitationCode,
    words: ControlWords,
}

impl Invitation {
    /// Returns the code to send to the owner.
    #[must_use]
    pub fn code(&self) -> &InvitationCode {
        &self.code
    }

    /// Returns the words to read aloud to the owner.
    #[must_use]
    pub fn control_words(&self) -> &ControlWords {
        &self.words
    }
}

/// Code that lets the owner add a person without knowing their passphrase. Not a secret.
///
/// Written `KL1-XXXX-XXXX-...`. Reading ignores case, spaces, line breaks and hyphens, and detects
/// typing mistakes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvitationCode {
    vault_tag: [u8; TAG_LEN],
    key: PublicKey,
}

impl InvitationCode {
    fn new(kdf: &Kdf, key: PublicKey) -> Self {
        Self {
            vault_tag: vault_tag(kdf),
            key,
        }
    }

    fn checksum(&self) -> [u8; TAG_LEN] {
        short_hash(&[b"kinlight-v1/code-checksum", &self.vault_tag, &self.key.0])
    }
}

impl Display for InvitationCode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let bytes = [&self.vault_tag[..], &self.key.0, &self.checksum()].concat();
        f.write_str(PREFIX)?;
        for (i, c) in Base32UpperUnpadded::encode_string(&bytes)
            .chars()
            .enumerate()
        {
            if i % GROUP == 0 {
                f.write_str("-")?;
            }
            write!(f, "{c}")?;
        }
        Ok(())
    }
}

impl FromStr for InvitationCode {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        // Mail programs wrap lines and replace hyphens, so only letters and digits count.
        let compact: String = text
            .chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_uppercase)
            .collect();
        let bytes: [u8; CODE_LEN] = compact
            .strip_prefix(PREFIX)
            .and_then(|body| Base32UpperUnpadded::decode_vec(body).ok())
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or(Kind::InvalidCode)?;
        let mut code = Self {
            vault_tag: [0; TAG_LEN],
            key: PublicKey([0; KEY_LEN]),
        };
        let (tag, rest) = bytes.split_at(TAG_LEN);
        let (key, checksum) = rest.split_at(KEY_LEN);
        code.vault_tag.copy_from_slice(tag);
        code.key.0.copy_from_slice(key);
        if code.checksum() != checksum {
            return Err(Kind::InvalidCode.into());
        }
        Ok(code)
    }
}

/// Person of a vault whose passphrase is behind an invitation code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeHolder {
    /// The owner of the vault.
    Owner,
    /// A beneficiary of the vault.
    Beneficiary(BeneficiaryId),
}

/// Four words that both sides compare by voice, such as `ocean-ladder-crisp-tiger`.
///
/// They are not a secret and open nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlWords([&'static str; WORD_COUNT]);

impl ControlWords {
    /// Computes the words of a public key. Slow on purpose.
    ///
    /// The words carry 44 bits. With a fast hash, an attacker could generate key pairs until one
    /// gives the same words. Argon2id, salted by the vault, makes each attempt expensive.
    fn new(kdf: &Kdf, key: PublicKey) -> Self {
        // Lowercase letters keep this input distinct from any passphrase, always uppercase.
        let digest = kdf.derive(&[&b"kinlight-v1/control-words"[..], &key.0].concat());
        let mut first = [0; 8];
        first.copy_from_slice(&digest[..8]);
        let bits = u64::from_be_bytes(first);
        Self(std::array::from_fn(|i| {
            // 11 bits per word, from the most significant ones.
            let shifted = bits >> (64 - WORD_BITS * (i + 1));
            word(u16::try_from(shifted & 0x7ff).expect("11 bits fit in 16"))
        }))
    }

    /// Returns the words in the order to read them.
    #[must_use]
    pub fn as_slice(&self) -> &[&'static str] {
        &self.0
    }
}

impl Display for ControlWords {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.join("-"))
    }
}

impl Vault {
    /// Turns the passphrase drawn for a future beneficiary into an invitation. Slow on purpose.
    ///
    /// The vault does not change: the owner adds the person from the code. The same steps apply in
    /// person, without sending the code.
    ///
    /// # Examples
    ///
    /// ```
    /// use kinlight_core::{InvitationCode, OwnerVault, Passphrase, PersonName};
    ///
    /// # fn main() -> kinlight_core::Result<()> {
    /// # let passphrase = Passphrase::new("CHERRY-MOUNTAIN-LAMP-VIOLIN-OCEAN-TIGER");
    /// # let mut owner = OwnerVault::create(PersonName::new("Titulaire", "Exemple")?, &passphrase)?;
    /// # let vault = owner.save("20261216_112543".parse()?)?;
    /// // On the device of the beneficiary, who received the vault.
    /// let invitation = vault.invite(&Passphrase::new("BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER"))?;
    /// let sent = invitation.code().to_string();
    ///
    /// // On the device of the owner.
    /// let code: InvitationCode = sent.parse()?;
    /// assert_eq!(owner.control_words(&code)?, *invitation.control_words());
    /// owner.add_beneficiary(PersonName::new("Bob", "Razowski")?, &code)?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Fails when the passphrase does not come from [`Passphrase::generate`].
    pub fn invite(&self, passphrase: &Passphrase) -> Result<Invitation> {
        passphrase.check_drawn()?;
        let key = derive_public(&self.kdf, passphrase);
        Ok(Invitation {
            code: InvitationCode::new(&self.kdf, key),
            words: ControlWords::new(&self.kdf, key),
        })
    }
}

impl OwnerVault {
    /// Computes the control words of a received code. Slow on purpose.
    ///
    /// The owner compares them by voice with the ones the beneficiary reads.
    ///
    /// # Errors
    ///
    /// Fails when the code was computed with another vault.
    pub fn control_words(&self, code: &InvitationCode) -> Result<ControlWords> {
        let key = self.accept(code)?;
        Ok(ControlWords::new(self.kdf(), key))
    }

    /// Tells who of the vault already uses the passphrase of a code, if anybody.
    ///
    /// Fast, to check a code as soon as it is pasted. Only the same code is recognized: a person who
    /// draws a new passphrase gets a new code.
    ///
    /// # Errors
    ///
    /// Fails when the code was computed with another vault.
    pub fn code_holder(&self, code: &InvitationCode) -> Result<Option<CodeHolder>> {
        Ok(self.holder_of(self.accept(code)?))
    }

    /// Adds a beneficiary, who sees nothing until [`set_visible`](Self::set_visible) is called.
    ///
    /// # Errors
    ///
    /// Fails when the code was computed with another vault, when another person has the same name
    /// or passphrase, or when the vault has [`MAX_BENEFICIARIES`](crate::MAX_BENEFICIARIES).
    pub fn add_beneficiary(
        &mut self,
        name: PersonName,
        code: &InvitationCode,
    ) -> Result<BeneficiaryId> {
        let key = self.accept(code)?;
        self.add_key(name, key)
    }

    /// Gives a beneficiary a new passphrase, from a new code. What they see does not change.
    ///
    /// # Errors
    ///
    /// Fails when the code was computed with another vault, when another person has the same
    /// passphrase, or when the person does not exist.
    pub fn replace_code(&mut self, id: &BeneficiaryId, code: &InvitationCode) -> Result<()> {
        let key = self.accept(code)?;
        self.replace_key(id, key)
    }

    /// Returns the key of a code after checking that a slot can be encrypted to it.
    fn accept(&self, code: &InvitationCode) -> Result<PublicKey> {
        if code.vault_tag != vault_tag(self.kdf()) {
            return Err(Kind::ForeignCode.into());
        }
        // A forged code can hold a degenerate key, which would make every later save fail.
        if SealedSlot::seal(code.key, "", &[]).is_err() {
            return Err(Kind::InvalidCode.into());
        }
        Ok(code.key)
    }
}

/// Short fingerprint of a vault, constant over its whole life because the salt never changes.
fn vault_tag(kdf: &Kdf) -> [u8; TAG_LEN] {
    short_hash(&[b"kinlight-v1/vault-tag", &kdf.salt])
}

fn short_hash(parts: &[&[u8]]) -> [u8; TAG_LEN] {
    let digest = Sha256::digest(parts.concat());
    std::array::from_fn(|i| digest[i])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kdf() -> Kdf {
        Kdf {
            salt: [7; 16],
            ..Kdf::generate().unwrap()
        }
    }

    #[test]
    fn code_survives_mail_and_phone_formatting() {
        let code = InvitationCode::new(&kdf(), PublicKey([9; KEY_LEN]));
        let text = code.to_string();
        assert_eq!(text.len(), 3 + 16 * 5);
        let mangled = [
            text.to_lowercase(),
            text.replace('-', " "),
            text.replace('-', "\u{2013}"),
            format!("\r\n  {}\r\n{} ", &text[..40], &text[40..]),
        ];
        for received in mangled {
            assert_eq!(received.parse::<InvitationCode>().unwrap(), code);
        }
    }

    #[test]
    fn any_single_typo_is_detected() {
        let text = InvitationCode::new(&kdf(), PublicKey([9; KEY_LEN])).to_string();
        for (i, c) in text.char_indices().filter(|(_, c)| *c != '-') {
            let mut typo = text.clone();
            typo.replace_range(i..=i, if c == 'A' { "B" } else { "A" });
            assert!(
                typo.parse::<InvitationCode>()
                    .unwrap_err()
                    .is_invalid_code()
            );
        }
        for bad in ["", "KL1", "KL2", &text[..text.len() - 1]] {
            assert!(bad.parse::<InvitationCode>().is_err());
        }
    }

    #[test]
    fn control_words_depend_on_key_and_vault() {
        let here = kdf();
        let elsewhere = Kdf {
            salt: [8; 16],
            ..here
        };
        let words = ControlWords::new(&here, PublicKey([9; KEY_LEN]));
        assert_eq!(words, ControlWords::new(&here, PublicKey([9; KEY_LEN])));
        assert_ne!(words, ControlWords::new(&here, PublicKey([10; KEY_LEN])));
        assert_ne!(
            words,
            ControlWords::new(&elsewhere, PublicKey([9; KEY_LEN]))
        );
    }

    #[test]
    fn forged_code_with_a_degenerate_key_is_refused() {
        let name = || PersonName::new("Fake", "Person").unwrap();
        let mut owner = OwnerVault::create(
            name(),
            &Passphrase::new("CHERRY-MOUNTAIN-LAMP-VIOLIN-OCEAN-TIGER"),
        )
        .unwrap();
        let forged = InvitationCode::new(owner.kdf(), PublicKey([0; KEY_LEN]));
        let err = owner.add_beneficiary(name(), &forged).unwrap_err();
        assert!(err.is_invalid_code());
    }
}
