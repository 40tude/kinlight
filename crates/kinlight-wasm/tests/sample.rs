// Rust guideline compliant 2026-11-30
//! Reads the sample vault of `test-vectors/v1` through the bindings, natively.
//!
//! Failure messages never include decrypted content.

use kinlight_wasm::{Entry, Vault};
use serde_json::Value;

const VAULT: &str = include_str!("../../../test-vectors/v1/family.vault.json");
const EXPECTED: &str = include_str!("../../../test-vectors/v1/family.expected.json");

fn matches(entry: &Entry, expected: &Value) -> bool {
    [
        ("title", entry.title()),
        ("url", entry.url()),
        ("login", entry.login()),
        ("password", entry.password()),
        ("procedure", entry.procedure()),
        ("notes", entry.notes()),
    ]
    .iter()
    .all(|(field, value)| expected[field] == value.as_str())
}

#[test]
fn each_person_sees_their_entries() {
    let vault = Vault::new(VAULT).unwrap();
    let expected: Value = serde_json::from_str(EXPECTED).unwrap();
    let people = expected["people"].as_array().unwrap();
    assert!(!people.is_empty());
    let mut owners = 0;
    for person in people {
        let passphrase = person["passphrase"].as_str().unwrap();
        let view = vault.unlock(passphrase.to_lowercase()).unwrap();
        owners += usize::from(view.is_owner());
        assert_eq!(view.damaged_count(), 0);

        let wanted = person["entries"].as_array().unwrap();
        let entries = view.entries();
        assert_eq!(entries.len(), wanted.len());
        for entry in wanted {
            assert!(
                entries.iter().any(|f| matches(f, entry)),
                "an entry differs"
            );
        }
    }
    assert_eq!(owners, 1);
}

#[test]
fn failures_have_a_code_for_the_page() {
    let vault = Vault::new(VAULT).unwrap();
    let wrong = vault.unlock("NOT-A-PASSPHRASE".into()).unwrap_err();
    assert_eq!(wrong.code(), "wrong_passphrase");

    let other = Vault::new(r#"{"format":"kinlight-v0"}"#).unwrap_err();
    assert_eq!(other.code(), "unsupported_format");

    let half = &VAULT[..VAULT.len() / 2];
    assert_eq!(Vault::new(half).unwrap_err().code(), "invalid_vault");
}
