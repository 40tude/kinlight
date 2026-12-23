// Rust guideline compliant 2026-11-30
//! Whole-life scenarios of a vault, through the public API only. FAKE DATA ONLY.

use kinlight_core::{
    BeneficiaryId, BeneficiaryView, Entry, EntryId, InvitationCode, OwnerVault, Passphrase,
    PersonName, Unlocked, Vault, Version,
};
use serde_json::{Value, json};

const OWNER: &str = "CHERRY-MOUNTAIN-LAMP-VIOLIN-OCEAN-TIGER";
const BOB: &str = "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER";
const HAN: &str = "SAND-GUITAR-SNOW-FOREST-BANANA-WINDOW";
const NEWCOMER: &str = "ROCKET-PENCIL-MAPLE-ISLAND-COPPER-VELVET";
const SECOND: &str = "WINTER-CANDY-PLANET-RABBIT-SILVER-TRUMPET";
const NEW_OWNER: &str = "ARROW-BASKET-CAMERA-DOLPHIN-ENGINE-FABRIC";
const ATTACKER: &str = "GALAXY-HAMMER-BRIDGE-AUTUMN-BEACH-LEMON";
const OTHER: &str = "GARDEN-WINTER-OCEAN-SNOW-LAMP-CLOUD";

fn pass(text: &str) -> Passphrase {
    Passphrase::new(text)
}

fn name(first: &str, last: &str) -> PersonName {
    PersonName::new(first, last).unwrap()
}

fn version(text: &str) -> Version {
    text.parse().unwrap()
}

fn entry(title: &str) -> Entry {
    let mut entry = Entry::new(title);
    entry.login = "faux.login@example".into();
    entry.password = "Fake-Secret-42".into();
    entry.procedure = "Step one at the café\nStep two".into();
    entry
}

fn open_owner(vault: &Vault, text: &str) -> OwnerVault {
    match vault.unlock(&pass(text)).unwrap() {
        Unlocked::Owner(owner) => owner,
        Unlocked::Beneficiary(_) => panic!("expected the owner"),
    }
}

fn open_beneficiary(vault: &Vault, text: &str) -> BeneficiaryView {
    match vault.unlock(&pass(text)).unwrap() {
        Unlocked::Beneficiary(view) => view,
        Unlocked::Owner(_) => panic!("expected a beneficiary"),
    }
}

fn titles<'a>(entries: impl Iterator<Item = (&'a EntryId, &'a Entry)>) -> Vec<&'a str> {
    entries.map(|(_, entry)| entry.title.as_str()).collect()
}

struct Family {
    owner: OwnerVault,
    vault: Vault,
    bob: BeneficiaryId,
    han: BeneficiaryId,
    shared: EntryId,
    bank: EntryId,
}

/// Bob sees "Shared" and "Bank", Han sees "Shared" and "Wallet".
fn family() -> Family {
    let mut owner = OwnerVault::create(name("Mary", "Poppins"), &pass(OWNER)).unwrap();
    let empty = owner.save(version("20261216_100000")).unwrap();
    let mut invite = |first: &str, last: &str, secret: &str| {
        let sent = empty.invite(&pass(secret)).unwrap().code().to_string();
        let code: InvitationCode = sent.parse().unwrap();
        owner.add_beneficiary(name(first, last), &code).unwrap()
    };
    let bob = invite("Bob", "Razowski", BOB);
    let han = invite("Han", "Solo", HAN);
    let shared = owner.add_entry(entry("Shared")).unwrap();
    let bank = owner.add_entry(entry("Bank")).unwrap();
    let wallet = owner.add_entry(entry("Wallet")).unwrap();
    for (entry, person) in [
        (&shared, &bob),
        (&shared, &han),
        (&bank, &bob),
        (&wallet, &han),
    ] {
        owner.set_visible(entry, person, true).unwrap();
    }
    let vault = owner.save(version("20261216_112543")).unwrap();
    Family {
        owner,
        vault,
        bob,
        han,
        shared,
        bank,
    }
}

/// Edits the JSON of a vault as an attacker or a bad disk would.
fn tampered(vault: &Vault, edit: impl FnOnce(&mut Value)) -> kinlight_core::Result<Vault> {
    let mut json: Value = serde_json::from_str(&vault.to_json()).unwrap();
    edit(&mut json);
    Vault::from_json(json.to_string())
}

#[test]
fn one_file_gives_each_person_their_own_view() {
    let f = family();
    let vault = Vault::from_json(f.vault.to_json()).unwrap();
    assert_eq!(vault, f.vault);

    let owner = open_owner(&vault, OWNER);
    assert_eq!(titles(owner.entries()), ["Bank", "Shared", "Wallet"]);
    let names: Vec<_> = owner
        .beneficiaries()
        .iter()
        .map(|b| b.name().to_string())
        .collect();
    assert_eq!(names, ["Bob RAZOWSKI", "Han SOLO"]);

    let bob = open_beneficiary(&vault, BOB);
    assert_eq!(bob.name().to_string(), "Bob RAZOWSKI");
    assert_eq!(titles(bob.entries()), ["Bank", "Shared"]);
    let (id, content) = bob.entries().next().unwrap();
    assert_eq!(*id, f.bank);
    assert!(*content == entry("Bank"));

    let han = open_beneficiary(&vault, HAN);
    assert_eq!(titles(han.entries()), ["Shared", "Wallet"]);
}

#[test]
fn preview_matches_what_the_person_sees() {
    let f = family();
    let owner = open_owner(&f.vault, OWNER);
    let preview = titles(owner.view_as(&f.bob).unwrap());
    let view = open_beneficiary(&f.vault, BOB);
    assert_eq!(preview, titles(view.entries()));
}

#[test]
fn passphrase_ignores_case_but_nothing_else() {
    let f = family();
    assert!(f.vault.unlock(&pass(&BOB.to_lowercase())).is_ok());
    for wrong in [
        "",
        "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE",
        "BICYCLE CLOUD TOAST CASTLE GIRAFFE RIVER",
        "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER ",
        "B\u{cd}CYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER",
    ] {
        let err = f.vault.unlock(&pass(wrong)).unwrap_err();
        assert!(err.is_wrong_passphrase());
        assert_eq!(err.to_string().lines().next(), Some("wrong passphrase"));
    }
}

#[test]
fn nothing_readable_leaks_in_the_file() {
    let mut file: Value = serde_json::from_str(&family().vault.to_json()).unwrap();
    // Random Base64 spells a short word such as "Bob" now and then: look at all the rest.
    file["kdf"]["salt"] = Value::Null;
    for (list, fields) in [("slots", ["enc", "ct"]), ("entries", ["iv", "ct"])] {
        for item in file[list].as_array_mut().unwrap() {
            for field in fields {
                item[field] = Value::Null;
            }
        }
    }
    let json = file.to_string();
    for secret in [
        "Bob",
        "Solo",
        "SOLO",
        "Razowski",
        "RAZOWSKI",
        "Mary",
        "Poppins",
        "Shared",
        "Bank",
        "Fake",
        "owner",
        "beneficiary",
        "b_",
        "<",
    ] {
        assert!(!json.contains(secret), "{secret} is readable");
    }
}

#[test]
fn every_save_renews_all_ciphertexts_but_not_the_salt() {
    let mut f = family();
    let before: Value = serde_json::from_str(&f.vault.to_json()).unwrap();
    let again = f.owner.save(f.vault.version().clone()).unwrap();
    let again: Value = serde_json::from_str(&again.to_json()).unwrap();
    assert_eq!(before["kdf"], again["kdf"]);
    for (list, field) in [
        ("slots", "ct"),
        ("slots", "enc"),
        ("entries", "ct"),
        ("entries", "iv"),
    ] {
        for old in before[list].as_array().unwrap() {
            let mut new = again[list].as_array().unwrap().iter();
            assert!(new.all(|new| new[field] != old[field]));
        }
    }
}

#[test]
fn a_late_clock_never_makes_a_new_file_look_old() {
    let f = family();
    // The file of 2026 is changed on an old phone that believes it is 2024.
    let mut owner = open_owner(&f.vault, OWNER);
    let wrong = version("20240303_091500");
    assert!(owner.is_clock_behind(&wrong));
    let saved = owner.save(wrong.clone()).unwrap();
    assert_eq!(saved.version().as_str(), "20261216_112544");

    // A second save, still on this phone, is newer again.
    let again = owner.save(wrong).unwrap();
    assert_eq!(again.version().as_str(), "20261216_112545");
    assert!(open_beneficiary(&again, BOB).entries().len() > 0);

    // Back on a device on time, the version is the real time again.
    let mut owner = open_owner(&again, OWNER);
    let now = version("20261217_080000");
    assert!(!owner.is_clock_behind(&now));
    assert_eq!(owner.save(now.clone()).unwrap().version(), &now);
}

#[test]
fn quick_saves_are_ordered_without_a_warning() {
    let mut owner = OwnerVault::create(name("Mary", "Poppins"), &pass(OWNER)).unwrap();
    let now = version("20261216_112543");
    assert!(!owner.is_clock_behind(&version("20000101_000000")));
    let first = owner.save(now.clone()).unwrap();
    assert_eq!(first.version(), &now);
    let second = owner.save(now.clone()).unwrap();
    assert!(second.version() > first.version());
    assert!(!owner.is_clock_behind(&now));
    // One minute is tolerated after the last save, at 11:25:44, and no more.
    assert!(!owner.is_clock_behind(&version("20261216_112444")));
    assert!(owner.is_clock_behind(&version("20261216_112443")));
}

#[test]
fn short_entries_have_the_same_size() {
    let mut owner = OwnerVault::create(name("Mary", "Poppins"), &pass(OWNER)).unwrap();
    owner.add_entry(Entry::new("A")).unwrap();
    owner
        .add_entry(entry("Un titre nettement plus long"))
        .unwrap();
    let json = owner.save(version("20261216_112543")).unwrap().to_json();
    let json: Value = serde_json::from_str(&json).unwrap();
    let size = |i: usize| json["entries"][i]["ct"].as_str().unwrap().len();
    assert_eq!(size(0), size(1));
}

#[test]
fn owner_edits_survive_a_round_trip() {
    let f = family();
    let mut owner = open_owner(&f.vault, OWNER);
    owner.update_entry(&f.bank, entry("Bank (close)")).unwrap();
    owner.remove_entry(&f.shared).unwrap();
    owner
        .rename_beneficiary(&f.bob, name("Bobby", "Razowski"))
        .unwrap();
    let vault = owner.save(version("20270101_000000")).unwrap();

    let view = open_beneficiary(&vault, BOB);
    assert_eq!(view.name().to_string(), "Bobby RAZOWSKI");
    assert_eq!(titles(view.entries()), ["Bank (close)"]);
    assert!(owner.remove_entry(&f.shared).unwrap_err().is_not_found());
}

#[test]
fn new_beneficiary_sees_an_empty_vault() {
    let mut f = family();
    let code = *f.vault.invite(&pass(NEWCOMER)).unwrap().code();
    f.owner
        .add_beneficiary(name("Alice", "Martin"), &code)
        .unwrap();
    let vault = f.owner.save(version("20270101_000000")).unwrap();
    assert_eq!(open_beneficiary(&vault, NEWCOMER).entries().len(), 0);
}

#[test]
fn removed_beneficiary_cannot_open_the_next_file() {
    let mut f = family();
    f.owner.remove_beneficiary(&f.han).unwrap();
    // "Wallet" was only for Han: saving is refused until someone else sees it.
    let err = f.owner.save(version("20270101_000000")).unwrap_err();
    let [orphan] = err.orphan_entries() else {
        panic!("expected one orphan entry")
    };
    f.owner.set_visible(&orphan.clone(), &f.bob, true).unwrap();

    let vault = f.owner.save(version("20270101_000000")).unwrap();
    assert!(vault.unlock(&pass(HAN)).unwrap_err().is_wrong_passphrase());
    assert_eq!(open_beneficiary(&vault, BOB).entries().len(), 3);
    // Known limit: the old copy still opens.
    assert!(f.vault.unlock(&pass(HAN)).is_ok());
}

#[test]
fn lost_passphrase_is_fixed_by_a_new_invitation() {
    let mut f = family();
    let code = *f.vault.invite(&pass(SECOND)).unwrap().code();
    f.owner.replace_code(&f.bob, &code).unwrap();
    let vault = f.owner.save(version("20270101_000000")).unwrap();
    assert!(vault.unlock(&pass(BOB)).unwrap_err().is_wrong_passphrase());
    let view = open_beneficiary(&vault, SECOND);
    assert_eq!(titles(view.entries()), ["Bank", "Shared"]);
}

#[test]
fn owner_changes_their_passphrase() {
    let f = family();
    let mut owner = open_owner(&f.vault, OWNER);
    owner.change_passphrase(&pass(NEW_OWNER)).unwrap();
    let vault = owner.save(version("20270101_000000")).unwrap();
    assert!(
        vault
            .unlock(&pass(OWNER))
            .unwrap_err()
            .is_wrong_passphrase()
    );
    assert_eq!(open_owner(&vault, NEW_OWNER).entries().len(), 3);
    assert_eq!(open_beneficiary(&vault, HAN).entries().len(), 2);
}

#[test]
fn two_people_cannot_share_a_passphrase() {
    let mut f = family();
    for taken in [OWNER, BOB] {
        let code = *f.vault.invite(&pass(taken)).unwrap().code();
        let err = f
            .owner
            .add_beneficiary(name("Alice", "Martin"), &code)
            .unwrap_err();
        assert!(err.is_passphrase_in_use());
        let err = f.owner.replace_code(&f.han, &code).unwrap_err();
        assert!(err.is_passphrase_in_use());
    }
    let err = f.owner.change_passphrase(&pass(BOB)).unwrap_err();
    assert!(err.is_passphrase_in_use());
}

#[test]
fn homonyms_are_refused_whatever_the_case() {
    let mut f = family();
    let code = *f.vault.invite(&pass(NEWCOMER)).unwrap().code();
    let err = f
        .owner
        .add_beneficiary(name("BOB", "razowski"), &code)
        .unwrap_err();
    assert!(err.is_duplicate_name());
    let err = f
        .owner
        .rename_beneficiary(&f.han, name("Bob", "Razowski"))
        .unwrap_err();
    assert!(err.is_duplicate_name());
    // Fixing the capitals of one's own name is not a conflict.
    f.owner
        .rename_beneficiary(&f.han, name("HAN", "Solo"))
        .unwrap();
}

#[test]
fn nobody_can_choose_their_passphrase() {
    let f = family();
    let invented = pass("JE-VOUS-AIME-TOUS-MES-ENFANTS");
    assert!(
        f.vault
            .invite(&invented)
            .unwrap_err()
            .is_unusable_passphrase()
    );
    let err = OwnerVault::create(name("A", "B"), &invented).unwrap_err();
    assert!(err.is_unusable_passphrase());
    let mut owner = f.owner;
    assert!(
        owner
            .change_passphrase(&invented)
            .unwrap_err()
            .is_unusable_passphrase()
    );
}

#[test]
fn control_words_match_on_both_sides_and_expose_a_swapped_code() {
    let f = family();
    let honest = f.vault.invite(&pass(NEWCOMER)).unwrap();
    let swapped = f.vault.invite(&pass(ATTACKER)).unwrap();
    assert_eq!(
        f.owner.control_words(honest.code()).unwrap(),
        *honest.control_words()
    );
    assert_ne!(
        f.owner.control_words(swapped.code()).unwrap(),
        *honest.control_words()
    );
}

#[test]
fn code_of_another_vault_is_refused() {
    let f = family();
    let mut other = OwnerVault::create(name("Other", "Sample"), &pass(OTHER)).unwrap();
    let code = *f.vault.invite(&pass(NEWCOMER)).unwrap().code();
    assert!(other.control_words(&code).unwrap_err().is_foreign_code());
    let err = other
        .add_beneficiary(name("Alice", "Martin"), &code)
        .unwrap_err();
    assert!(err.is_foreign_code());
}

#[test]
fn invitation_stays_valid_after_later_saves() {
    let mut f = family();
    let code = *f.vault.invite(&pass(NEWCOMER)).unwrap().code();
    let vault = f.owner.save(version("20270101_000000")).unwrap();
    let mut owner = open_owner(&vault, OWNER);
    owner
        .add_beneficiary(name("Alice", "Martin"), &code)
        .unwrap();
    let vault = owner.save(version("20270102_000000")).unwrap();
    assert!(vault.unlock(&pass(NEWCOMER)).is_ok());
    f.owner.remove_beneficiary(&f.bob).unwrap();
}

#[test]
fn entry_without_title_is_refused() {
    let mut f = family();
    assert!(
        f.owner
            .add_entry(Entry::new(" "))
            .unwrap_err()
            .is_missing_title()
    );
    let err = f.owner.update_entry(&f.bank, Entry::new("")).unwrap_err();
    assert!(err.is_missing_title());
}

#[test]
fn relabeled_version_opens_nothing() {
    let vault = tampered(&family().vault, |json| {
        json["version"] = json!("20991231_235959")
    });
    let err = vault.unwrap().unlock(&pass(BOB)).unwrap_err();
    assert!(err.is_wrong_passphrase());
}

#[test]
fn entries_cannot_be_damaged_removed_or_swapped_silently() {
    let mut f = family();
    let cut = tampered(&f.vault, |json| json["entries"] = json!([])).unwrap();
    assert_eq!(open_beneficiary(&cut, BOB).damaged_count(), 2);
    assert_eq!(open_owner(&cut, OWNER).damaged_count(), 3);

    let swapped = tampered(&f.vault, |json| {
        let first = json["entries"][0]["id"].take();
        json["entries"][0]["id"] = json["entries"][1]["id"].take();
        json["entries"][1]["id"] = first;
    });
    assert_eq!(open_owner(&swapped.unwrap(), OWNER).damaged_count(), 2);

    // Same content, taken from an older copy of the same entries.
    let newer = f.owner.save(version("20270101_000000")).unwrap();
    let old: Value = serde_json::from_str(&f.vault.to_json()).unwrap();
    let mixed = tampered(&newer, |json| json["entries"] = old["entries"].clone());
    assert_eq!(open_owner(&mixed.unwrap(), OWNER).damaged_count(), 3);
}

#[test]
fn beneficiary_reads_the_other_entries_and_is_warned_of_the_damaged_one() {
    let f = family();
    assert_eq!(open_beneficiary(&f.vault, BOB).damaged_count(), 0);

    let damages: [fn(&mut Value); 5] = [
        |entry| entry["ct"] = json!("AAAA"),
        |entry| entry["ct"] = json!("not base64!"),
        |entry| entry["iv"] = json!("AAAA"),
        |entry| entry["id"] = json!("</script>"),
        |entry| {
            let ct = entry["ct"].as_str().unwrap();
            let flipped = if ct.starts_with('A') { "B" } else { "A" };
            entry["ct"] = json!(format!("{flipped}{}", &ct[1..]));
        },
    ];
    for damage in damages {
        let vault = tampered(&f.vault, |json| {
            let mut entries = json["entries"].as_array_mut().unwrap().iter_mut();
            damage(
                entries
                    .find(|entry| entry["id"] == f.bank.as_str())
                    .unwrap(),
            );
        })
        .unwrap();
        let bob = open_beneficiary(&vault, BOB);
        assert_eq!(titles(bob.entries()), ["Shared"]);
        assert_eq!(bob.damaged_count(), 1);
        // Han never had access to this entry: no warning, which would reveal that it exists.
        assert_eq!(open_beneficiary(&vault, HAN).damaged_count(), 0);
        let owner = open_owner(&vault, OWNER);
        assert_eq!(titles(owner.entries()), ["Shared", "Wallet"]);
        assert_eq!(owner.damaged_count(), 1);
        assert!(!vault.to_json().contains('<'));
    }
}

#[test]
fn owner_cannot_lose_a_damaged_entry_by_accident() {
    let f = family();
    let vault = tampered(&f.vault, |json| {
        let mut entries = json["entries"].as_array_mut().unwrap().iter_mut();
        let bank = entries
            .find(|entry| entry["id"] == f.bank.as_str())
            .unwrap();
        bank["ct"] = json!("AAAA");
    })
    .unwrap();
    let mut owner = open_owner(&vault, OWNER);
    let later = version("20270101_000000");
    assert!(owner.save(later.clone()).unwrap_err().is_damaged_entries());

    owner.accept_loss();
    let saved = owner.save(later).unwrap();
    assert_eq!(open_owner(&saved, OWNER).damaged_count(), 0);
    let bob = open_beneficiary(&saved, BOB);
    assert_eq!(titles(bob.entries()), ["Shared"]);
    assert_eq!(bob.damaged_count(), 0);
}

#[test]
fn damaged_slot_only_affects_its_owner() {
    let f = family();
    let vault = tampered(&f.vault, |json| {
        json["slots"][0]["enc"] = json!("not base64!")
    })
    .unwrap();
    let opened = [OWNER, BOB, HAN].map(|text| vault.unlock(&pass(text)).is_ok());
    assert_eq!(opened.iter().filter(|ok| **ok).count(), 2);
}

#[test]
fn malformed_files_are_errors_not_panics() {
    let f = family();
    let text = f.vault.to_json();
    for cut in (0..text.len()).step_by(97) {
        assert!(Vault::from_json(&text[..cut]).is_err());
    }
    assert!(Vault::from_json("[]").unwrap_err().is_invalid_vault());
    let other = tampered(&f.vault, |json| json["format"] = json!("kinlight-v0"));
    assert!(other.unwrap_err().is_unsupported_format());

    let edits: [fn(&mut Value); 10] = [
        |j| j["version"] = json!("yesterday"),
        |j| j["kdf"]["alg"] = json!("pbkdf2"),
        |j| j["kdf"]["salt"] = json!("AAAA"),
        |j| j["kdf"]["memKiB"] = json!(8),
        |j| j["kdf"]["memKiB"] = json!(u32::MAX),
        |j| j["kdf"]["iterations"] = json!(1),
        |j| j["kdf"]["parallelism"] = json!(0),
        |j| j["slots"] = json!([]),
        |j| j["slots"] = json!(vec![j["slots"][0].clone(); 1001]),
        |j| j["entries"][0] = j["entries"][1].clone(),
    ];
    for (i, edit) in edits.into_iter().enumerate() {
        let err = tampered(&f.vault, edit).unwrap_err();
        assert!(err.is_invalid_vault(), "edit {i}: {err}");
    }
}

#[test]
fn only_a_higher_revision_is_newer() {
    let mut owner = OwnerVault::create(name("Mary", "Poppins"), &pass(OWNER)).unwrap();
    let json = owner.save(version("20261222_100000")).unwrap().to_json();
    let mut file: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(file["revision"], kinlight_core::FORMAT_REVISION);
    assert!(!Vault::from_json(&json).unwrap().is_newer());

    file["revision"] = json!(kinlight_core::FORMAT_REVISION + 1);
    assert!(Vault::from_json(file.to_string()).unwrap().is_newer());

    // A file saved before the field existed.
    file.as_object_mut().unwrap().remove("revision");
    assert!(!Vault::from_json(file.to_string()).unwrap().is_newer());
}

#[test]
fn unknown_fields_are_ignored() {
    let vault = tampered(&family().vault, |json| {
        json["comment"] = json!("later version")
    });
    assert_eq!(open_beneficiary(&vault.unwrap(), BOB).entries().len(), 2);
}

#[test]
fn debug_output_shows_no_content() {
    let f = family();
    let shown = format!(
        "{:?} {:?} {:?} {:?}",
        f.owner,
        f.owner.beneficiaries(),
        f.vault.unlock(&pass(BOB)),
        f.vault.unlock(&pass("FAKE-WRONG")),
    );
    for secret in [
        "Bob", "Razowski", "Solo", "Bank", "Faux", "BICYCLE", "WRONG",
    ] {
        assert!(!shown.contains(secret), "{secret} is shown");
    }
}
