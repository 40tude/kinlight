// Rust guideline compliant 2026-11-30
//! Random identifiers and the vault version.

use std::fmt::{self, Display, Formatter, Write};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::crypto::random;
use crate::error::{Error, Kind, Result};

/// Random bytes in an identifier: 128 bits never collide in practice.
const ID_BYTES: usize = 16;

fn generate(prefix: &str) -> Result<String> {
    let mut text = prefix.to_owned();
    for byte in random::<ID_BYTES>()? {
        write!(text, "{byte:02x}").expect("writing to a String cannot fail");
    }
    Ok(text)
}

/// Accepts exactly what [`generate`] produces, so an id is always safe inside an HTML page.
fn parse(prefix: &str, text: &str) -> Result<String> {
    let hex = |c: u8| c.is_ascii_digit() || (b'a'..=b'f').contains(&c);
    match text.strip_prefix(prefix) {
        Some(rest) if rest.len() == 2 * ID_BYTES && rest.bytes().all(hex) => Ok(text.to_owned()),
        _ => Err(Kind::InvalidId.into()),
    }
}

/// Identifies a fiche. Random, meaningless and stable across saves.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct FicheId(String);

impl FicheId {
    const PREFIX: &str = "f_";

    pub(crate) fn generate() -> Result<Self> {
        generate(Self::PREFIX).map(Self)
    }

    /// Returns the identifier as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for FicheId {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        parse(Self::PREFIX, text).map(Self)
    }
}

impl TryFrom<String> for FicheId {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        text.parse()
    }
}

impl From<FicheId> for String {
    fn from(id: FicheId) -> Self {
        id.0
    }
}

impl Display for FicheId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Identifies a beneficiary. Random, only present in the encrypted part of the owner.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct BeneficiaryId(String);

impl BeneficiaryId {
    const PREFIX: &str = "b_";

    pub(crate) fn generate() -> Result<Self> {
        generate(Self::PREFIX).map(Self)
    }

    /// Returns the identifier as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for BeneficiaryId {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        parse(Self::PREFIX, text).map(Self)
    }
}

impl TryFrom<String> for BeneficiaryId {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        text.parse()
    }
}

impl From<BeneficiaryId> for String {
    fn from(id: BeneficiaryId) -> Self {
        id.0
    }
}

impl Display for BeneficiaryId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// UTC save time of a vault, written `YYYYMMDD_HHMMSS`. A higher value is a newer file.
///
/// The crate does not read the clock: the caller provides the value at each save.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Version(String);

impl Version {
    /// Returns the version as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Version {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        let bytes = text.as_bytes();
        let shaped = bytes.len() == 15
            && bytes.iter().enumerate().all(|(i, c)| match i {
                8 => *c == b'_',
                _ => c.is_ascii_digit(),
            });
        if !shaped {
            return Err(Kind::InvalidVersion.into());
        }
        let field = |at: usize| (bytes[at] - b'0') * 10 + (bytes[at + 1] - b'0');
        // Catches swapped fields and garbage; the exact length of each month does not matter here.
        // Second 60 exists on days with a leap second.
        let plausible = (1..=12).contains(&field(4))
            && (1..=31).contains(&field(6))
            && field(9) < 24
            && field(11) < 60
            && field(13) <= 60;
        if plausible {
            Ok(Self(text.to_owned()))
        } else {
            Err(Kind::InvalidVersion.into())
        }
    }
}

impl TryFrom<String> for Version {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        text.parse()
    }
}

impl From<Version> for String {
    fn from(version: Version) -> Self {
        version.0
    }
}

impl Display for Version {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_ids_parse_back_and_differ() {
        let id = FicheId::generate().unwrap();
        assert_eq!(id.as_str().parse::<FicheId>().unwrap(), id);
        assert_ne!(id, FicheId::generate().unwrap());
        assert!(id.as_str().parse::<BeneficiaryId>().is_err());
    }

    #[test]
    fn ids_that_could_break_out_of_the_page_are_rejected() {
        for bad in [
            "",
            "f_",
            "f_</script>",
            "f_0123456789ABCDEF0123456789ABCDEF",
        ] {
            assert!(bad.parse::<FicheId>().is_err(), "{bad}");
        }
    }

    #[test]
    fn versions_are_validated_and_ordered() {
        let parse = |text: &str| text.parse::<Version>();
        assert!(parse("20261216_112543").unwrap() < parse("20261216_112544").unwrap());
        for bad in [
            "",
            "20261216-112543",
            "2026121_1125433",
            "20261316_112543",
            "20261200_112543",
            "20261216_242543",
            "2026121\u{e9}_11254",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
