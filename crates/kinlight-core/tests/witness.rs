// Rust guideline compliant 2026-11-30
//! Opens and saves the files made by earlier versions of Kinlight, in `test-vectors/witness`.
//!
//! A failure means that today's code is wrong: a witness is never changed. See "The witness vaults"
//! in `docs/DEVELOPERS.md`.

use std::fs;
use std::path::Path;

use kinlight_core::{Passphrase, Unlocked, Vault};
use serde_json::{Value, json};

/// Later than the version of every witness, so that a save takes it as it is.
const SAVE_TIME: &str = "21000101_000000";

/// One folder of `test-vectors/witness`.
struct Witness {
    name: String,
    vault: Vault,
    expected: Value,
}

/// Takes the vault out of an HTML file. The scripts of the page may quote the same tag, so every
/// element that looks like the vault is tried.
fn vault_of(html: &str) -> Option<Vault> {
    html.match_indices("<script").find_map(|(start, _)| {
        let (tag, rest) = html[start..].split_once('>')?;
        if !tag.contains(r#"id="kinlight-vault""#) {
            return None;
        }
        Vault::from_json(rest.split_once("</script")?.0).ok()
    })
}

fn witnesses() -> Vec<Witness> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-vectors/witness");
    let found: Vec<_> = fs::read_dir(root)
        .unwrap()
        .map(|folder| folder.unwrap())
        .filter(|folder| folder.path().is_dir())
        .map(|folder| {
            let name = folder.file_name().to_string_lossy().into_owned();
            let html = fs::read_to_string(folder.path().join("witness.html")).unwrap();
            let expected = fs::read_to_string(folder.path().join("witness.expected.json")).unwrap();
            let vault = vault_of(&html).unwrap_or_else(|| panic!("{name}: no vault in the file"));
            let expected = serde_json::from_str(&expected).unwrap();
            Witness {
                name,
                vault,
                expected,
            }
        })
        .collect();
    assert!(!found.is_empty(), "no witness found");
    found
}

/// Checks what each person sees. Only the fields that the witness knew are compared, because a
/// field added since is empty in an old vault. No message quotes a passphrase or a content.
fn check_views(vault: &Vault, expected: &Value, name: &str) {
    let people = expected["people"].as_array().unwrap();
    assert!(!people.is_empty(), "{name}: nobody to check");
    for person in people {
        let first = person["firstName"].as_str().unwrap();
        let who = format!("{name}, {first}");
        let passphrase = Passphrase::new(person["passphrase"].as_str().unwrap());
        let (kind, full_name, entries, damaged) = match vault.unlock(&passphrase).unwrap() {
            Unlocked::Owner(owner) => (
                "owner",
                owner.name().clone(),
                owner.entries().map(|(_, e)| json!(e)).collect::<Vec<_>>(),
                owner.damaged_count(),
            ),
            Unlocked::Beneficiary(view) => (
                "beneficiary",
                view.name().clone(),
                view.entries().map(|(_, e)| json!(e)).collect(),
                view.damaged_count(),
            ),
        };
        assert_eq!(damaged, 0, "{who}: damaged entries");
        assert!(person["kind"] == kind, "{who}: wrong kind");
        assert!(
            person["firstName"] == full_name.first(),
            "{who}: first name"
        );
        assert!(person["lastName"] == full_name.last(), "{who}: last name");

        let known = person["entries"].as_array().unwrap();
        assert_eq!(entries.len(), known.len(), "{who}: number of entries");
        for (index, (entry, known)) in entries.iter().zip(known).enumerate() {
            for (field, value) in known.as_object().unwrap() {
                assert!(entry[field] == *value, "{who}: entry {index}, {field}");
            }
        }

        if let Some(invited) = person.get("invitation") {
            let invitation = vault.invite(&passphrase).unwrap();
            assert!(
                invited["code"] == invitation.code().to_string(),
                "{who}: invitation code"
            );
            assert!(
                invited["controlWords"] == json!(invitation.control_words().as_slice()),
                "{who}: control words"
            );
        }
    }
}

#[test]
fn witness_vaults_still_open_for_everyone() {
    for witness in witnesses() {
        assert!(!witness.vault.is_newer(), "{}: seen as newer", witness.name);
        check_views(&witness.vault, &witness.expected, &witness.name);
    }
}

#[test]
fn witness_vaults_lose_nothing_when_saved_again() {
    for witness in witnesses() {
        let people = witness.expected["people"].as_array().unwrap();
        let owner = people.iter().find(|p| p["kind"] == "owner").unwrap();
        let passphrase = Passphrase::new(owner["passphrase"].as_str().unwrap());
        let Unlocked::Owner(mut owner) = witness.vault.unlock(&passphrase).unwrap() else {
            panic!("{}: not the owner", witness.name);
        };

        let saved = owner.save(SAVE_TIME.parse().unwrap()).unwrap();
        // Through the text of the file, as a later opening does.
        let saved = Vault::from_json(saved.to_json()).unwrap();

        check_views(&saved, &witness.expected, &witness.name);
    }
}
