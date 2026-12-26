// Rust guideline compliant 2026-11-30
//! The single error type of the crate.

use std::backtrace::{Backtrace, BacktraceStatus};
use std::fmt::{self, Display, Formatter};

use crate::EntryId;

/// Result alias used across the crate.
pub type Result<T> = std::result::Result<T, Error>;

/// What went wrong while reading, editing or writing a vault.
///
/// Messages never contain a passphrase, a name or decrypted content. Use the `is_*` methods to
/// choose the text shown to the user.
#[derive(Debug)]
pub struct Error {
    kind: Kind,
    backtrace: Backtrace,
}

#[derive(Debug)]
pub(crate) enum Kind {
    WrongPassphrase,
    UnusablePassphrase,
    PassphraseInUse,
    UnsupportedFormat,
    InvalidVault(&'static str),
    InvalidVersion,
    InvalidId,
    InvalidName,
    DuplicateName,
    TooManyBeneficiaries,
    TooManyEntries,
    TooLong,
    MissingTitle,
    UnknownEntry,
    UnknownBeneficiary,
    OrphanEntries(Vec<EntryId>),
    DamagedEntries,
    InvalidCode,
    ForeignCode,
    CsvTooLarge,
    CsvNotUtf8,
    CsvNotText,
    CsvUnclosedQuote(usize),
    CsvNoLine,
    Randomness,
    Encryption,
}

impl Error {
    /// The passphrase opens nothing in this vault; no further detail exists by design.
    #[must_use]
    pub fn is_wrong_passphrase(&self) -> bool {
        matches!(self.kind, Kind::WrongPassphrase)
    }

    /// The passphrase given to a person is not six words of the list.
    #[must_use]
    pub fn is_unusable_passphrase(&self) -> bool {
        matches!(self.kind, Kind::UnusablePassphrase)
    }

    /// Another person of this vault already uses the same passphrase.
    #[must_use]
    pub fn is_passphrase_in_use(&self) -> bool {
        matches!(self.kind, Kind::PassphraseInUse)
    }

    /// The document is readable but is not a `kinlight-v1` vault.
    #[must_use]
    pub fn is_unsupported_format(&self) -> bool {
        matches!(self.kind, Kind::UnsupportedFormat)
    }

    /// The vault is damaged, truncated or was tampered with.
    #[must_use]
    pub fn is_invalid_vault(&self) -> bool {
        matches!(self.kind, Kind::InvalidVault(_))
    }

    /// A person is missing a first name or a last name.
    #[must_use]
    pub fn is_invalid_name(&self) -> bool {
        matches!(self.kind, Kind::InvalidName)
    }

    /// A beneficiary with the same first and last name already exists.
    #[must_use]
    pub fn is_duplicate_name(&self) -> bool {
        matches!(self.kind, Kind::DuplicateName)
    }

    /// The vault already holds [`MAX_BENEFICIARIES`](crate::MAX_BENEFICIARIES) beneficiaries.
    #[must_use]
    pub fn is_too_many_beneficiaries(&self) -> bool {
        matches!(self.kind, Kind::TooManyBeneficiaries)
    }

    /// The vault already holds [`MAX_ENTRIES`](crate::MAX_ENTRIES) entries.
    #[must_use]
    pub fn is_too_many_entries(&self) -> bool {
        matches!(self.kind, Kind::TooManyEntries)
    }

    /// A text of an entry or a name is longer than its limit, such as
    /// [`MAX_NOTES_CHARS`](crate::MAX_NOTES_CHARS).
    #[must_use]
    pub fn is_too_long(&self) -> bool {
        matches!(self.kind, Kind::TooLong)
    }

    /// An entry has no title.
    #[must_use]
    pub fn is_missing_title(&self) -> bool {
        matches!(self.kind, Kind::MissingTitle)
    }

    /// The entry or the beneficiary does not exist (any more) in this vault.
    #[must_use]
    pub fn is_not_found(&self) -> bool {
        matches!(self.kind, Kind::UnknownEntry | Kind::UnknownBeneficiary)
    }

    /// The invitation code is mistyped or incomplete.
    #[must_use]
    pub fn is_invalid_code(&self) -> bool {
        matches!(self.kind, Kind::InvalidCode)
    }

    /// The invitation code is well formed but was computed with another vault.
    #[must_use]
    pub fn is_foreign_code(&self) -> bool {
        matches!(self.kind, Kind::ForeignCode)
    }

    /// Saving would erase damaged entries, and the owner has not accepted this loss.
    #[must_use]
    pub fn is_damaged_entries(&self) -> bool {
        matches!(self.kind, Kind::DamagedEntries)
    }

    /// The CSV file is above [`MAX_CSV_BYTES`](crate::MAX_CSV_BYTES).
    #[must_use]
    pub fn is_csv_too_large(&self) -> bool {
        matches!(self.kind, Kind::CsvTooLarge)
    }

    /// The CSV file is not in UTF-8.
    #[must_use]
    pub fn is_csv_not_utf8(&self) -> bool {
        matches!(self.kind, Kind::CsvNotUtf8)
    }

    /// The CSV file holds bytes that no text holds.
    #[must_use]
    pub fn is_csv_not_text(&self) -> bool {
        matches!(self.kind, Kind::CsvNotText)
    }

    /// The CSV file opens a quote and never closes it, see [`csv_line`](Self::csv_line).
    #[must_use]
    pub fn is_csv_unclosed_quote(&self) -> bool {
        matches!(self.kind, Kind::CsvUnclosedQuote(_))
    }

    /// The CSV file has no line with a value.
    #[must_use]
    pub fn is_csv_no_line(&self) -> bool {
        matches!(self.kind, Kind::CsvNoLine)
    }

    /// The line of the CSV file where the problem starts, counted from 1.
    #[must_use]
    pub fn csv_line(&self) -> Option<usize> {
        match self.kind {
            Kind::CsvUnclosedQuote(line) => Some(line),
            _ => None,
        }
    }

    /// Entries that no beneficiary can see, when they are the reason a save was refused.
    #[must_use]
    pub fn orphan_entries(&self) -> &[EntryId] {
        match &self.kind {
            Kind::OrphanEntries(ids) => ids,
            _ => &[],
        }
    }
}

impl From<Kind> for Error {
    fn from(kind: Kind) -> Self {
        Self {
            kind,
            backtrace: Backtrace::capture(),
        }
    }
}

impl From<serde_json::Error> for Error {
    /// Drops the upstream message, which may quote decrypted content.
    fn from(_: serde_json::Error) -> Self {
        Kind::InvalidVault("malformed JSON").into()
    }
}

impl From<getrandom::Error> for Error {
    fn from(_: getrandom::Error) -> Self {
        Kind::Randomness.into()
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match &self.kind {
            Kind::WrongPassphrase => f.write_str("wrong passphrase"),
            Kind::UnusablePassphrase => f.write_str("the passphrase is not six words of the list"),
            Kind::PassphraseInUse => f.write_str("another person already uses this passphrase"),
            Kind::UnsupportedFormat => f.write_str("not a kinlight-v1 vault"),
            Kind::InvalidVault(reason) => write!(f, "invalid vault: {reason}"),
            Kind::InvalidVersion => f.write_str("the version is not a YYYYMMDD_HHMMSS timestamp"),
            Kind::InvalidId => f.write_str("malformed identifier"),
            Kind::InvalidName => f.write_str("first name and last name are both required"),
            Kind::DuplicateName => f.write_str("a beneficiary with this name already exists"),
            Kind::TooManyBeneficiaries => f.write_str("the vault has too many beneficiaries"),
            Kind::TooManyEntries => f.write_str("the vault has too many entries"),
            Kind::TooLong => f.write_str("a text is longer than its limit"),
            Kind::MissingTitle => f.write_str("an entry needs a title"),
            Kind::UnknownEntry => f.write_str("no such entry in this vault"),
            Kind::UnknownBeneficiary => f.write_str("no such beneficiary in this vault"),
            Kind::OrphanEntries(ids) => {
                write!(f, "{} entries are visible to no beneficiary", ids.len())
            }
            Kind::DamagedEntries => f.write_str("saving would erase damaged entries"),
            Kind::InvalidCode => f.write_str("the invitation code is mistyped or incomplete"),
            Kind::ForeignCode => f.write_str("the invitation code belongs to another vault"),
            Kind::CsvTooLarge => f.write_str("the CSV file is too large"),
            Kind::CsvNotUtf8 => f.write_str("the CSV file is not in UTF-8"),
            Kind::CsvNotText => f.write_str("the CSV file is not text"),
            Kind::CsvUnclosedQuote(line) => write!(f, "a quote opened line {line} is not closed"),
            Kind::CsvNoLine => f.write_str("the CSV file has no line to import"),
            Kind::Randomness => f.write_str("the system random number generator failed"),
            Kind::Encryption => f.write_str("encryption failed"),
        }?;
        if self.backtrace.status() == BacktraceStatus::Captured {
            write!(f, "\n{}", self.backtrace)?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}
