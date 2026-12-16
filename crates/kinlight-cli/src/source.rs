// Rust guideline compliant 2026-11-30
//! Finds the vault in the text of an HTML or JSON file.

use anyhow::{Result, anyhow};
use kinlight_core::{Error, Vault};

/// Attribute of the HTML element that holds the vault, see section 1 of `docs/FORMAT-v1.md`.
const VAULT_ID: &str = r#"id="kinlight-vault""#;

/// Content of the same element in a page where no vault was created yet.
const NO_VAULT: &str = "null";

/// Reads a vault from the JSON block alone or from the whole HTML page.
pub fn parse(text: &str) -> Result<Vault> {
    // Some Windows editors add a byte order mark, which JSON refuses.
    let text = text.trim_start_matches('\u{feff}').trim_start();
    if text.starts_with('{') {
        return Vault::from_json(text).map_err(|error| explain(&error));
    }
    let mut failure: Option<Error> = None;
    for block in blocks(text).filter(|block| block.trim() != NO_VAULT) {
        match Vault::from_json(block) {
            Ok(vault) => return Ok(vault),
            // A quoted tag always fails as malformed, which must not hide the real reason.
            Err(error) if failure.is_none() || error.is_unsupported_format() => {
                failure = Some(error);
            }
            Err(_) => {}
        }
    }
    Err(failure.map_or_else(
        || anyhow!("there is no Kinlight vault in this file"),
        |error| explain(&error),
    ))
}

/// Turns an error of the core into a message for the person who opens the vault.
pub fn explain(error: &Error) -> anyhow::Error {
    if error.is_unsupported_format() {
        anyhow!(
            "this program only reads the {} format",
            kinlight_core::FORMAT_ID
        )
    } else {
        anyhow!("this vault is damaged, try another copy of it")
    }
}

/// Returns the content of every element that looks like the vault.
///
/// The scripts of the page may quote the same tag, so there can be several candidates. No HTML
/// parser is needed: the JSON block never contains `<`.
fn blocks(html: &str) -> impl Iterator<Item = &str> {
    html.match_indices("<script").filter_map(|(start, _)| {
        let (tag, rest) = html[start..].split_once('>')?;
        if !tag.contains(VAULT_ID) {
            return None;
        }
        rest.split_once("</script").map(|(content, _)| content)
    })
}
