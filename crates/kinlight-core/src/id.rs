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

/// Identifies an entry. Random, meaningless and stable across saves.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct EntryId(String);

impl EntryId {
    const PREFIX: &str = "e_";

    pub(crate) fn generate() -> Result<Self> {
        generate(Self::PREFIX).map(Self)
    }

    /// Returns the identifier as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for EntryId {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        parse(Self::PREFIX, text).map(Self)
    }
}

impl TryFrom<String> for EntryId {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        text.parse()
    }
}

impl From<EntryId> for String {
    fn from(id: EntryId) -> Self {
        id.0
    }
}

impl Display for EntryId {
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
/// The crate does not read the clock: the caller provides the value at each save, and
/// [`OwnerVault::save`](crate::OwnerVault::save) moves it forward when the clock is behind.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Version(String);

/// Seconds in a day. Leap seconds are ignored: a version only has to grow.
const DAY: u32 = 24 * 60 * 60;

impl Version {
    /// Returns the version as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the version some seconds later, always higher. `seconds` is at most one day.
    ///
    /// # Errors
    ///
    /// Fails after the year 9999, which the format cannot write.
    pub(crate) fn plus_seconds(&self, seconds: u32) -> Result<Self> {
        let number = |from: usize, to: usize| {
            let digits = &self.0[from..to];
            digits.parse::<u32>().expect("a version only holds digits")
        };
        let (mut year, mut month, mut day) = (number(0, 4), number(4, 6), number(6, 8));
        let time = number(9, 11) * 3600 + number(11, 13) * 60 + number(13, 15) + seconds;
        if time >= DAY {
            day += 1;
            if day > days_in_month(year, month) {
                (month, day) = (month + 1, 1);
            }
            if month > 12 {
                (year, month) = (year + 1, 1);
            }
        }
        let time = time % DAY;
        let (hour, minute, second) = (time / 3600, time / 60 % 60, time % 60);
        format!("{year:04}{month:02}{day:02}_{hour:02}{minute:02}{second:02}").parse()
    }
}

fn days_in_month(year: u32, month: u32) -> u32 {
    let leap = year.is_multiple_of(4) && !year.is_multiple_of(100) || year.is_multiple_of(400);
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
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
        let id = EntryId::generate().unwrap();
        assert_eq!(id.as_str().parse::<EntryId>().unwrap(), id);
        assert_ne!(id, EntryId::generate().unwrap());
        assert!(id.as_str().parse::<BeneficiaryId>().is_err());
    }

    #[test]
    fn ids_that_could_break_out_of_the_page_are_rejected() {
        for bad in [
            "",
            "e_",
            "e_</script>",
            "e_0123456789ABCDEF0123456789ABCDEF",
        ] {
            assert!(bad.parse::<EntryId>().is_err(), "{bad}");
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

    #[test]
    fn a_later_version_is_a_real_date() {
        for (from, seconds, to) in [
            ("20261216_112543", 1, "20261216_112544"),
            ("20261216_112559", 1, "20261216_112600"),
            ("20261216_115959", 1, "20261216_120000"),
            ("20261216_235930", 60, "20261217_000030"),
            ("20260430_235959", 1, "20260501_000000"),
            ("20270228_235959", 1, "20270301_000000"),
            ("20280228_235959", 1, "20280229_000000"),
            ("21000228_235959", 1, "21000301_000000"),
            ("20261231_235959", 1, "20270101_000000"),
            // Accepted when reading, although they do not exist or are leap seconds.
            ("20260231_235959", 1, "20260301_000000"),
            ("20261231_235960", 1, "20270101_000001"),
        ] {
            let from: Version = from.parse().unwrap();
            let later = from.plus_seconds(seconds).unwrap();
            assert_eq!(later.as_str(), to);
            assert!(later > from);
        }
        let last: Version = "99991231_235959".parse().unwrap();
        assert!(last.plus_seconds(1).is_err());
    }
}
