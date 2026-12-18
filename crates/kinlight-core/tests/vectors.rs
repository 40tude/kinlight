// Rust guideline compliant 2026-11-30
//! Reads the committed sample vault, so that a change of format cannot go unnoticed.

use kinlight_core::{Passphrase, Unlocked, Vault};
use serde_json::{Value, json};

const VAULT: &str = include_str!("../../../test-vectors/v1/family.vault.json");
const EXPECTED: &str = include_str!("../../../test-vectors/v1/family.expected.json");

#[test]
fn committed_vault_still_opens_for_everyone() {
    let vault = Vault::from_json(VAULT).unwrap();
    let expected: Value = serde_json::from_str(EXPECTED).unwrap();
    assert_eq!(expected["version"], vault.version().as_str());

    for person in expected["people"].as_array().unwrap() {
        let passphrase = Passphrase::new(person["passphrase"].as_str().unwrap());
        let (kind, name, entries) = match vault.unlock(&passphrase).unwrap() {
            Unlocked::Owner(owner) => {
                let entries: Vec<_> = owner.entries().map(|(_, entry)| json!(entry)).collect();
                ("owner", owner.name().clone(), entries)
            }
            Unlocked::Beneficiary(view) => {
                let entries: Vec<_> = view.entries().map(|(_, entry)| json!(entry)).collect();
                ("beneficiary", view.name().clone(), entries)
            }
        };
        assert_eq!(person["kind"], kind);
        assert_eq!(person["firstName"], name.first());
        assert_eq!(person["lastName"], name.last());
        assert_eq!(person["entries"], json!(entries));
    }
    for wrong in expected["wrongPassphrases"].as_array().unwrap() {
        let passphrase = Passphrase::new(wrong.as_str().unwrap());
        assert!(vault.unlock(&passphrase).unwrap_err().is_wrong_passphrase());
    }
}

#[test]
fn committed_invitations_are_still_computed_the_same_way() {
    let vault = Vault::from_json(VAULT).unwrap();
    let expected: Value = serde_json::from_str(EXPECTED).unwrap();
    let mut checked = 0;
    for person in expected["people"].as_array().unwrap() {
        let Some(invited) = person.get("invitation") else {
            continue;
        };
        let passphrase = Passphrase::new(person["passphrase"].as_str().unwrap());
        let invitation = vault.invite(&passphrase).unwrap();
        assert_eq!(invited["code"], invitation.code().to_string());
        assert_eq!(
            invited["controlWords"],
            json!(invitation.control_words().as_slice())
        );
        checked += 1;
    }
    assert_eq!(checked, 2);
}
