// Rust guideline compliant 2026-11-30
//! Life of a vault through the bindings, natively. FAKE DATA ONLY.

use kinlight_wasm::{Fiche, OwnerVault, Vault, generate_passphrase};

fn owner() -> (OwnerVault, String) {
    let passphrase = generate_passphrase().unwrap();
    let owner = OwnerVault::create("Titulaire", "Exemple", passphrase.clone()).unwrap();
    (owner, passphrase)
}

fn titles(fiches: &[Fiche]) -> Vec<String> {
    fiches.iter().map(Fiche::title).collect()
}

#[test]
fn an_invited_person_sees_only_what_the_owner_opened() {
    let (mut owner, owner_passphrase) = owner();
    let mut bank = Fiche::new("Banque (EXEMPLE)".into());
    bank.set_password("Faux-Secret-42".into());
    let bank = owner.add_fiche(&bank).unwrap();
    let first = owner.save("20261216_112543").unwrap();

    // The beneficiary only holds the file, and the owner only receives the code.
    let passphrase = generate_passphrase().unwrap();
    let invitation = first.invite(passphrase.clone()).unwrap();
    let code = invitation.code();
    assert_eq!(
        owner.control_words(&code).unwrap(),
        invitation.control_words()
    );
    let pierre = owner.add_beneficiary("Pierre", "Durand", &code).unwrap();
    owner.set_visible(&bank, &pierre, true).unwrap();
    let hidden = owner.add_fiche(&Fiche::new("Surprise".into())).unwrap();

    // A fiche that nobody sees blocks the save, and the page learns which one.
    let refused = owner.save("20261216_112544").unwrap_err();
    assert_eq!(refused.code(), "orphan_fiches");
    assert_eq!(refused.fiche_ids(), [hidden.as_str()]);

    let paul_passphrase = generate_passphrase().unwrap();
    let code = first.invite(paul_passphrase).unwrap().code();
    let paul = owner.add_beneficiary("Paul", "Durand", &code).unwrap();
    owner.set_visible(&hidden, &paul, true).unwrap();
    assert_eq!(
        titles(&owner.view_as(&pierre).unwrap()),
        ["Banque (EXEMPLE)"]
    );

    let json = owner.save("20261216_112545").unwrap().to_json();
    let saved = Vault::new(&json).unwrap();
    let view = saved.unlock(passphrase).unwrap();
    assert!(!view.is_owner());
    assert_eq!(view.name(), "Pierre DURAND");
    let fiches = view.fiches();
    assert_eq!(titles(&fiches), ["Banque (EXEMPLE)"]);
    assert!(fiches[0].password() == "Faux-Secret-42");
    assert!(view.into_owner().is_none());

    let reopened = saved.unlock(owner_passphrase).unwrap().into_owner();
    assert_eq!(reopened.unwrap().beneficiaries().len(), 2);
}

#[test]
fn edits_are_kept_by_a_save() {
    let (mut owner, _) = owner();
    let kept = owner.add_fiche(&Fiche::new("Avant".into())).unwrap();
    let removed = owner.add_fiche(&Fiche::new("Supprimée".into())).unwrap();
    let mut edited = Fiche::new("Après".into());
    edited.set_url("https://account.example".into());
    edited.set_login("faux.login@example".into());
    edited.set_procedure("Étape une\nÉtape deux".into());
    edited.set_notes("Notes fausses".into());
    owner.update_fiche(&kept, &edited).unwrap();
    owner.remove_fiche(&removed).unwrap();

    let passphrase = generate_passphrase().unwrap();
    owner.change_passphrase(passphrase.clone()).unwrap();
    let saved = owner.save("20261216_112543").unwrap();
    let fiches = saved.unlock(passphrase).unwrap().fiches();
    assert_eq!(fiches.len(), 1);
    assert_eq!(fiches[0].id(), Some(kept));
    assert_eq!(fiches[0].title(), "Après");
    assert_eq!(fiches[0].url(), "https://account.example");
    assert_eq!(fiches[0].login(), "faux.login@example");
    assert_eq!(fiches[0].procedure(), "Étape une\nÉtape deux");
    assert_eq!(fiches[0].notes(), "Notes fausses");
}

#[test]
fn a_blank_name_is_refused_and_keeps_the_code_usable() {
    for (first, last) in [("", "Durand"), ("Pierre", ""), ("", ""), (" ", "\t")] {
        let passphrase = generate_passphrase().unwrap();
        let refused = OwnerVault::create(first, last, passphrase).err();
        assert_eq!(refused.unwrap().code(), "invalid_name");
    }

    let (mut owner, _) = owner();
    let vault = owner.save("20261216_112543").unwrap();
    let code = vault.invite(generate_passphrase().unwrap()).unwrap().code();
    for (first, last) in [("", "Durand"), ("Pierre", ""), ("", ""), (" ", "\t")] {
        let refused = owner.add_beneficiary(first, last, &code);
        assert_eq!(refused.unwrap_err().code(), "invalid_name");
    }
    // Nothing was added, so the same code still works with a real name.
    assert!(owner.beneficiaries().is_empty());
    owner.add_beneficiary("Pierre", "Durand", &code).unwrap();
    assert_eq!(owner.beneficiaries().len(), 1);
}

#[test]
fn polish_and_russian_names_survive_a_save() {
    let passphrase = generate_passphrase().unwrap();
    let mut owner = OwnerVault::create("Иван", "Петров", passphrase.clone()).unwrap();
    assert_eq!(owner.name(), "Иван ПЕТРОВ");
    let vault = owner.save("20261216_112543").unwrap();

    let lukasz_passphrase = generate_passphrase().unwrap();
    let code = vault.invite(lukasz_passphrase.clone()).unwrap().code();
    owner
        .add_beneficiary("Łukasz", "Wiśniewski", &code)
        .unwrap();
    let twin_code = vault.invite(generate_passphrase().unwrap()).unwrap().code();
    let twin = owner.add_beneficiary("łukasz", "WIŚNIEWSKI", &twin_code);
    assert_eq!(twin.unwrap_err().code(), "duplicate_name");

    let json = owner.save("20261216_112544").unwrap().to_json();
    let saved = Vault::new(&json).unwrap();
    assert_eq!(
        saved.unlock(lukasz_passphrase).unwrap().name(),
        "Łukasz WIŚNIEWSKI"
    );
    assert_eq!(saved.unlock(passphrase).unwrap().name(), "Иван ПЕТРОВ");
}

#[test]
fn each_refusal_has_its_code() {
    let (mut owner, owner_passphrase) = owner();
    let vault = owner.save("20261216_112543").unwrap();
    let code = vault.invite(generate_passphrase().unwrap()).unwrap().code();
    let pierre = owner.add_beneficiary("Pierre", "Durand", &code).unwrap();

    let again = owner.add_beneficiary("Paul", "Durand", &code);
    assert_eq!(again.unwrap_err().code(), "passphrase_in_use");
    let other_code = vault.invite(generate_passphrase().unwrap()).unwrap().code();
    let twin = owner.add_beneficiary("pierre", "durand", &other_code);
    assert_eq!(twin.unwrap_err().code(), "duplicate_name");
    let nameless = owner.rename_beneficiary(&pierre, "Pierre", " ");
    assert_eq!(nameless.unwrap_err().code(), "invalid_name");

    let typo = owner.control_words(&code[..20]);
    assert_eq!(typo.unwrap_err().code(), "invalid_code");
    let (stranger, _) = self::owner();
    let foreign = stranger.control_words(&code);
    assert_eq!(foreign.unwrap_err().code(), "foreign_code");

    let invented = vault.invite("JE-VOUS-AIME".into());
    assert_eq!(invented.unwrap_err().code(), "unusable_passphrase");
    let untitled = owner.add_fiche(&Fiche::new(" ".into()));
    assert_eq!(untitled.unwrap_err().code(), "missing_title");

    owner
        .rename_beneficiary(&pierre, "Pierre", "Dupont")
        .unwrap();
    owner.replace_code(&pierre, &other_code).unwrap();
    assert_eq!(owner.beneficiaries()[0].last_name(), "Dupont");
    owner.remove_beneficiary(&pierre).unwrap();
    let gone = owner.view_as(&pierre);
    assert_eq!(gone.unwrap_err().code(), "not_found");
    assert!(vault.unlock(owner_passphrase).is_ok());
}

#[test]
fn the_page_learns_the_version_and_that_the_clock_is_behind() {
    let (mut owner, _) = owner();
    owner.save("20261216_112543").unwrap();
    assert!(owner.is_clock_behind("20240303_091500").unwrap());
    assert!(!owner.is_clock_behind("20261216_112543").unwrap());
    let saved = owner.save("20240303_091500").unwrap();
    assert_eq!(saved.version(), "20261216_112544");
    let garbage = owner.is_clock_behind("today");
    assert_eq!(garbage.unwrap_err().code(), "unexpected");
}

#[test]
fn losing_damaged_fiches_needs_an_agreement() {
    let (mut owner, passphrase) = owner();
    owner
        .add_fiche(&Fiche::new("Banque (EXEMPLE)".into()))
        .unwrap();
    let json = owner.save("20261216_112543").unwrap().to_json();
    let mut damaged: serde_json::Value = serde_json::from_str(&json).unwrap();
    damaged["fiches"][0]["ct"] = "AAAA".into();

    let view = Vault::new(&damaged.to_string())
        .unwrap()
        .unlock(passphrase)
        .unwrap();
    assert_eq!(view.damaged_count(), 1);
    let mut owner = view.into_owner().unwrap();
    let refused = owner.save("20261216_112544").unwrap_err();
    assert_eq!(refused.code(), "damaged_fiches");
    owner.accept_loss();
    assert!(owner.save("20261216_112544").is_ok());
}
