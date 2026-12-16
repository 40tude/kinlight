// Rust guideline compliant 2026-11-30
//! Writes the sample vault of `test-vectors/v1`. FAKE DATA ONLY.
//!
//! Keys and salt are random, so each run replaces both files. Run it again only when the format
//! changes: the committed files prove that today's code still reads yesterday's vaults.
//!
//! ```powershell
//! cargo run -p kinlight-core --example make_test_vectors -- test-vectors/v1
//! ```

use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

use kinlight_core::{Fiche, OwnerVault, Passphrase, PersonName};
use serde_json::{Value, json};

const OWNER: &str = "CERISE-MONTAGNE-LAMPE-ORAGE-VIOLON";
/// Lowercase, as a person may type it.
const PIERRE: &str = "velo-nuage-tartine-phare-girafe";
/// The accent checks Unicode handling in other decoders.
const PAUL: &str = "SABLE-HIBOU-GUITARE-NEIGE-FOR\u{ca}T";

fn main() -> Result<(), Box<dyn Error>> {
    let folder: PathBuf = env::args_os()
        .nth(1)
        .ok_or("usage: make_test_vectors <folder>")?
        .into();

    let mut owner = OwnerVault::create(
        PersonName::new("Titulaire", "Exemple")?,
        &Passphrase::new(OWNER),
    )?;
    let empty = owner.save("20261216_100000".parse()?)?;

    let mut invite = |first: &str, passphrase: &str| -> kinlight_core::Result<_> {
        let invitation = empty.invite(&Passphrase::new(passphrase))?;
        let id = owner.add_beneficiary(PersonName::new(first, "Durand")?, invitation.code())?;
        let shown = json!({
            "code": invitation.code().to_string(),
            "controlWords": invitation.control_words().as_slice(),
        });
        Ok((id, shown))
    };
    let (pierre, pierre_invitation) = invite("Pierre", PIERRE)?;
    let (paul, paul_invitation) = invite("Paul", PAUL)?;

    let shared = Fiche {
        title: "Compte Microsoft (EXEMPLE)".into(),
        url: "https://account.example".into(),
        login: "titulaire.exemple@outlook.example".into(),
        password: "Faux-Soleil-Biscuit-42".into(),
        procedure: "Se connecter avec l'identifiant ci-dessus\nV\u{e9}rifier l'abonnement".into(),
        notes: "Fiche commune : Pierre ET Paul doivent la voir.".into(),
    };
    let mut bank = Fiche::new("Banque Exemple (PIERRE SEUL)");
    bank.password = "Faux-Nuage-Train-77".into();
    bank.notes = "Mot rep\u{e8}re : ZEBRE-PIERRE.".into();
    let mut wallet = Fiche::new("Wallet Ledger (PAUL SEUL)");
    // Longer than one padding block.
    wallet.procedure = "Ouvrir le tiroir du bureau (EXEMPLE)\n".repeat(60);

    let contents = [&shared, &bank, &wallet].map(|fiche| json!(fiche));
    for (fiche, people) in [
        (shared, vec![&pierre, &paul]),
        (bank, vec![&pierre]),
        (wallet, vec![&paul]),
    ] {
        let id = owner.add_fiche(fiche)?;
        for person in people {
            owner.set_visible(&id, person, true)?;
        }
    }
    let vault = owner.save("20261216_112543".parse()?)?;

    let [shared, bank, wallet] = contents;
    let expected: Value = json!({
        "_warning": "FAKE DATA ONLY. These passphrases are public test values, never reuse them.",
        "version": vault.version().as_str(),
        "people": [
            {
                "passphrase": OWNER, "kind": "owner",
                "firstName": "Titulaire", "lastName": "Exemple",
                "fiches": [bank, shared, wallet],
            },
            {
                "passphrase": PIERRE, "kind": "beneficiary",
                "firstName": "Pierre", "lastName": "Durand",
                "fiches": [bank, shared],
                "invitation": pierre_invitation,
            },
            {
                "passphrase": PAUL, "kind": "beneficiary",
                "firstName": "Paul", "lastName": "Durand",
                "fiches": [shared, wallet],
                "invitation": paul_invitation,
            },
        ],
        "wrongPassphrases": [
            "",
            "VELO-NUAGE-TARTINE-PHARE-GIRAFE ",
            "VELO NUAGE TARTINE PHARE GIRAFE",
            "SABLE-HIBOU-GUITARE-NEIGE-FORET",
        ],
    });

    fs::write(folder.join("family.vault.json"), vault.to_json() + "\n")?;
    fs::write(
        folder.join("family.expected.json"),
        serde_json::to_string_pretty(&expected)? + "\n",
    )?;
    Ok(())
}
