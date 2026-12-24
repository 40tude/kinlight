// Rust guideline compliant 2026-11-30
//! Each limit on the content of a vault, at its value and one above it. FAKE DATA ONLY.

use kinlight_core::{
    Entry, MAX_ENTRIES, MAX_FIRST_NAME_CHARS, MAX_LAST_NAME_CHARS, MAX_LOGIN_CHARS,
    MAX_NOTES_CHARS, MAX_PASSWORD_CHARS, MAX_PROCEDURE_CHARS, MAX_TITLE_CHARS, MAX_URL_CHARS,
    OwnerVault, Passphrase, PersonName,
};

const OWNER: &str = "CHERRY-MOUNTAIN-LAMP-VIOLIN-OCEAN-TIGER";
const BOB: &str = "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER";

fn owner() -> OwnerVault {
    let name = PersonName::new("Fake", "Person").unwrap();
    OwnerVault::create(name, &Passphrase::new(OWNER)).unwrap()
}

/// Two bytes each: a limit counts characters, not bytes.
fn text(length: usize) -> String {
    "é".repeat(length)
}

/// A name, one character too long in its first or its last part.
fn long_names() -> [PersonName; 2] {
    [
        PersonName::new(text(MAX_FIRST_NAME_CHARS + 1), "Person").unwrap(),
        PersonName::new("Fake", text(MAX_LAST_NAME_CHARS + 1)).unwrap(),
    ]
}

fn longest_name() -> PersonName {
    PersonName::new(text(MAX_FIRST_NAME_CHARS), text(MAX_LAST_NAME_CHARS)).unwrap()
}

#[test]
fn each_field_of_an_entry_has_its_limit() {
    type Field = fn(&mut Entry) -> &mut String;
    let fields: [(Field, usize); 6] = [
        (|e| &mut e.title, MAX_TITLE_CHARS),
        (|e| &mut e.url, MAX_URL_CHARS),
        (|e| &mut e.login, MAX_LOGIN_CHARS),
        (|e| &mut e.password, MAX_PASSWORD_CHARS),
        (|e| &mut e.procedure, MAX_PROCEDURE_CHARS),
        (|e| &mut e.notes, MAX_NOTES_CHARS),
    ];
    let mut owner = owner();
    let id = owner.add_entry(Entry::new("Fake")).unwrap();
    for (field, max) in fields {
        let mut entry = Entry::new("Fake");
        *field(&mut entry) = text(max);
        owner.update_entry(&id, entry.clone()).unwrap();
        owner.add_entry(entry.clone()).unwrap();

        field(&mut entry).push('é');
        assert!(
            owner
                .update_entry(&id, entry.clone())
                .unwrap_err()
                .is_too_long()
        );
        assert!(owner.add_entry(entry).unwrap_err().is_too_long());
    }
    // A refused entry changes nothing.
    assert_eq!(owner.entries().len(), 7);
}

#[test]
fn a_vault_takes_no_more_entries_than_its_limit() {
    let mut owner = owner();
    for _ in 0..MAX_ENTRIES {
        owner.add_entry(Entry::new("Fake")).unwrap();
    }
    let refused = owner.add_entry(Entry::new("Fake")).unwrap_err();
    assert!(refused.is_too_many_entries());
    assert_eq!(owner.entries().len(), MAX_ENTRIES);
}

#[test]
fn the_names_of_the_owner_and_of_a_beneficiary_have_their_limits() {
    let passphrase = Passphrase::new(OWNER);
    for name in long_names() {
        assert!(
            OwnerVault::create(name, &passphrase)
                .unwrap_err()
                .is_too_long()
        );
    }
    OwnerVault::create(longest_name(), &passphrase).unwrap();

    let mut owner = owner();
    let vault = owner.save("20261224_100000".parse().unwrap()).unwrap();
    let invitation = vault.invite(&Passphrase::new(BOB)).unwrap();
    for name in long_names() {
        let refused = owner.add_beneficiary(name, invitation.code()).unwrap_err();
        assert!(refused.is_too_long());
    }
    let id = owner
        .add_beneficiary(longest_name(), invitation.code())
        .unwrap();
    for name in long_names() {
        assert!(
            owner
                .rename_beneficiary(&id, name)
                .unwrap_err()
                .is_too_long()
        );
    }
}
