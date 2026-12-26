// Rust guideline compliant 2026-11-30
//! Every limit on the content of a vault: change a value here, and only here.
//!
//! The page asks the engine for these values and never writes them again. A limit applies when
//! something is written, not when a vault is read: it can change later, and a content above a
//! lowered limit stays readable and must be shortened the next time it is changed.
//! [`MAX_BENEFICIARIES`] is the exception: a reader also checks it, see `docs/FORMAT-v1.md`.
//! Decided on 2026-12-24, see `docs/STATUS.md` and spec F-50.
//!
//! Sizes are counted in characters (Unicode scalar values), a line break counting as one. Fields
//! that happen to share a value keep their own constant, so that each one can change alone.

use crate::error::{Kind, Result};

/// Most entries a vault can have.
///
/// Room for the several hundred passwords of a browser export, and no more than was measured.
pub const MAX_ENTRIES: usize = 999;

/// Most beneficiaries a vault can have.
///
/// Also used to refuse absurd files: opening a vault tries every slot in turn. So lowering it would
/// close the vaults that hold more people.
pub const MAX_BENEFICIARIES: usize = 999;

/// Largest CSV file that is read, in bytes.
///
/// Several hundred passwords weigh far less than 1 MB: a file above this is a mistake, and reading
/// it would freeze a phone. The page must check it before reading the file.
pub const MAX_CSV_BYTES: usize = 10_000_000;

/// Longest title of an entry: a few lines on a phone.
pub const MAX_TITLE_CHARS: usize = 200;

/// Longest web address: some sign-in addresses are very long.
pub const MAX_URL_CHARS: usize = 2_000;

/// Longest login: an e-mail address fits easily.
pub const MAX_LOGIN_CHARS: usize = 200;

/// Longest password of an entry: room for a recovery phrase.
pub const MAX_PASSWORD_CHARS: usize = 1_000;

/// Longest procedure. A much longer text makes the page slow on a phone.
pub const MAX_PROCEDURE_CHARS: usize = 10_000;

/// Longest notes. A much longer text makes the page slow on a phone.
pub const MAX_NOTES_CHARS: usize = 10_000;

/// Longest first name, of the owner or of a beneficiary.
pub const MAX_FIRST_NAME_CHARS: usize = 100;

/// Longest last name, of the owner or of a beneficiary.
pub const MAX_LAST_NAME_CHARS: usize = 100;

/// Refuses a text longer than `max` characters. It is never cut.
pub(crate) fn check_length(text: &str, max: usize) -> Result<()> {
    if text.chars().count() > max {
        return Err(Kind::TooLong.into());
    }
    Ok(())
}
