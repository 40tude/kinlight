// Rust guideline compliant 2026-11-30
//! The word list shared by passphrases and control words.

/// English word list of BIP-39 (MIT license): 2048 words, unique by their first four letters.
///
/// Part of the format: changing a word would make existing passphrases and codes unusable.
const WORDS: &str = include_str!("bip39_english.txt");

/// Bits of information per word: the list has `2^11` words.
pub(crate) const WORD_BITS: usize = 11;

/// Returns the word at an index, of which only the 11 lowest bits are used.
pub(crate) fn word(index: u16) -> &'static str {
    WORDS
        .lines()
        .nth(usize::from(index) % (1 << WORD_BITS))
        .expect("the list has 2048 words")
}

/// Tells whether a text is a word of the list, whatever its case.
pub(crate) fn contains(text: &str) -> bool {
    WORDS.lines().any(|word| word.eq_ignore_ascii_case(text))
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    use super::*;

    /// The published SHA-256 of `english.txt` in the BIP-39 repository.
    #[test]
    fn word_list_is_the_official_one() {
        let mut text = WORDS.lines().collect::<Vec<_>>().join("\n");
        text.push('\n');
        let digest: String = Sha256::digest(text)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            digest,
            "2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda"
        );
    }
}
