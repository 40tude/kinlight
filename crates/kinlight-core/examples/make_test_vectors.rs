// Rust guideline compliant 2026-11-30
//! Writes the sample vault of `test-vectors/v1`. FAKE DATA ONLY.
//!
//! The same files are written in the folder itself, for the tests of Kinlight, and in the folder of
//! each independent decoder (`js`, `rust`), which must run on its own.
//!
//! Keys and salt are random, so each run replaces every file. Run it again only when the format
//! changes: the committed files prove that today's code still reads yesterday's vaults.
//!
//! ```powershell
//! cargo run -p kinlight-core --example make_test_vectors -- test-vectors/v1
//! ```

use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

use kinlight_core::{Entry, OwnerVault, Passphrase, PersonName};
use serde_json::{Value, json};

/// The word list of the format, the same file as the one built into the core.
const WORDS: &str = include_str!("../src/bip39_english.txt");

const OWNER: &str = "CHERRY-MOUNTAIN-LAMP-VIOLIN-OCEAN-TIGER";
/// Lowercase, as a person may type it.
const BOB: &str = "bicycle-cloud-toast-castle-giraffe-river";
const HAN: &str = "SAND-GUITAR-SNOW-FOREST-BANANA-WINDOW";

fn main() -> Result<(), Box<dyn Error>> {
    let folder: PathBuf = env::args_os()
        .nth(1)
        .ok_or("usage: make_test_vectors <folder>")?
        .into();

    let mut owner =
        OwnerVault::create(PersonName::new("Mary", "Poppins")?, &Passphrase::new(OWNER))?;
    let empty = owner.save("20261216_100000".parse()?)?;

    let mut invite = |first: &str, last: &str, passphrase: &str| -> kinlight_core::Result<_> {
        let invitation = empty.invite(&Passphrase::new(passphrase))?;
        let id = owner.add_beneficiary(PersonName::new(first, last)?, invitation.code())?;
        let shown = json!({
            "code": invitation.code().to_string(),
            "controlWords": invitation.control_words().as_slice(),
        });
        Ok((id, shown))
    };
    let (bob, bob_invitation) = invite("Bob", "Razowski", BOB)?;
    let (han, han_invitation) = invite("Han", "Solo", HAN)?;

    let shared = Entry {
        title: "Microsoft account (SAMPLE)".into(),
        url: "https://account.example".into(),
        login: "mary.poppins@outlook.example".into(),
        password: "Fake-Sun-Cookie-42".into(),
        procedure: "Sign in with the login above\nCheck the subscription".into(),
        notes: "Shared entry: Bob AND Han must see it.".into(),
    };
    let mut bank = Entry::new("Sample bank (BOB ONLY)");
    bank.password = "Fake-Cloud-Train-77".into();
    bank.notes = "Marker word: ZEBRA-BOB.".into();
    let mut wallet = Entry::new("Ledger wallet (HAN ONLY)");
    // Longer than one padding block.
    wallet.procedure = "Open the desk drawer (SAMPLE)\n".repeat(60);

    let contents = [&shared, &bank, &wallet].map(|entry| json!(entry));
    for (entry, people) in [
        (shared, vec![&bob, &han]),
        (bank, vec![&bob]),
        (wallet, vec![&han]),
    ] {
        let id = owner.add_entry(entry)?;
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
                "firstName": "Mary", "lastName": "Poppins",
                "entries": [wallet, shared, bank],
            },
            {
                "passphrase": BOB, "kind": "beneficiary",
                "firstName": "Bob", "lastName": "Razowski",
                "entries": [shared, bank],
                "invitation": bob_invitation,
            },
            {
                "passphrase": HAN, "kind": "beneficiary",
                "firstName": "Han", "lastName": "Solo",
                "entries": [wallet, shared],
                "invitation": han_invitation,
            },
        ],
        "wrongPassphrases": [
            "",
            "BICYCLE-CLOUD-TOAST-CASTLE-GIRAFFE-RIVER ",
            "BICYCLE CLOUD TOAST CASTLE GIRAFFE RIVER",
            "SAND-GUITAR-SNOW-FOREST-BANANA",
        ],
    });

    let vault = vault.to_json() + "\n";
    let expected = serde_json::to_string_pretty(&expected)? + "\n";
    // `None` is the folder itself. Each decoder also needs the word list, for the control words.
    for decoder in [None, Some("js"), Some("rust")] {
        let target = decoder.map_or_else(|| folder.clone(), |name| folder.join(name));
        fs::create_dir_all(&target)?;
        fs::write(target.join("family.vault.json"), &vault)?;
        fs::write(target.join("family.expected.json"), &expected)?;
        if decoder.is_some() {
            fs::write(target.join("bip39_english.txt"), WORDS)?;
        }
    }
    Ok(())
}
