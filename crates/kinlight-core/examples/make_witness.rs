// Rust guideline compliant 2026-11-30
//! Writes the vault of a new witness, in `test-vectors/witness`. FAKE DATA ONLY.
//!
//! A witness is never changed once committed, so this refuses a folder that exists. The vault then
//! goes into an HTML file with `xtask dist`: see "The witness vaults" in `docs/DEVELOPERS.md`.
//!
//! The vault holds each case that can break once. When a field is added to the format, fill it here.
//!
//! ```powershell
//! cargo run -p kinlight-core --example make_witness -- test-vectors/witness/0.1.0
//! ```

use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

use kinlight_core::{Entry, OwnerVault, Passphrase, PersonName};
use serde_json::{Value, json};

const OWNER: &str = "ANCHOR-BRIDGE-CAMERA-DESERT-ENGINE-FOREST";
const BOB: &str = "GARDEN-HAMMER-ISLAND-JUNGLE-KITCHEN-LEMON";
const HAN: &str = "MARBLE-NEPHEW-ORANGE-PENCIL-RABBIT-SADDLE";
const ZOE: &str = "TABLE-UMBRELLA-VELVET-WAGON-YELLOW-ZEBRA";

/// Lines of the long procedure: enough to fill several padding blocks of the format.
const LONG_PROCEDURE_STEPS: usize = 120;

/// The entries, in the order in which a person sees them: by title.
fn entries() -> [Entry; 4] {
    let full = Entry {
        title: "1 Every field (SAMPLE)".into(),
        url: "https://account.example/sign-in?user=mary&lang=en#top".into(),
        login: "mary.poppins@outlook.example".into(),
        password: "Fake-Moon-Basket-31 \"&'<>\\".into(),
        procedure: "Sign in with the login above\nCheck the subscription".into(),
        notes: "Every field of this entry is filled.".into(),
    };
    // Written with escapes, to keep this file in ASCII: French, Polish and Japanese letters, a key
    // emoji, quotation marks and a tag that must stay text.
    let mut letters = Entry::new("2 Lettres \u{e9}\u{e0}\u{e7}\u{153} (SAMPLE)");
    letters.notes = "\u{ab} Cl\u{e9} \u{bb} \u{17c}\u{f3}\u{142}\u{107} \u{9375} \u{1f511} \
                     \"quoted\" <b>not bold</b> </script>"
        .into();
    let mut long = Entry::new("3 Long procedure (SAMPLE)");
    long.procedure = "Open the desk drawer (SAMPLE)\n".repeat(LONG_PROCEDURE_STEPS);
    let title_only = Entry::new("4 Title only (SAMPLE)");
    [full, letters, long, title_only]
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder: PathBuf = env::args_os()
        .nth(1)
        .ok_or("usage: make_witness <folder>")?
        .into();
    if folder.exists() {
        return Err("this witness exists: a witness is never changed".into());
    }

    let mut owner =
        OwnerVault::create(PersonName::new("Mary", "Poppins")?, &Passphrase::new(OWNER))?;
    let empty = owner.save("20261228_100000".parse()?)?;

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
    // Zoe sees nothing, and her name has a letter that is not ASCII.
    let (_, zoe_invitation) = invite("Zo\u{eb}", "M\u{fc}ller", ZOE)?;

    let [full, letters, long, title_only] = entries();
    let shown = entries().map(|entry| json!(entry));
    for (entry, people) in [
        (full, vec![&bob, &han]),
        (letters, vec![&bob]),
        (long, vec![&han]),
        (title_only, vec![&han]),
    ] {
        let id = owner.add_entry(entry)?;
        for person in people {
            owner.set_visible(&id, person, true)?;
        }
    }
    let vault = owner.save("20261228_120000".parse()?)?;

    let [full, letters, long, title_only] = shown;
    let person = |passphrase: &str, first: &str, last: &str, entries: Value, invitation: Value| {
        json!({
            "passphrase": passphrase, "kind": "beneficiary",
            "firstName": first, "lastName": last,
            "entries": entries, "invitation": invitation,
        })
    };
    let expected = json!({
        "_warning": "FAKE DATA ONLY. These passphrases are public test values, never reuse them.",
        "version": vault.version().as_str(),
        "people": [
            {
                "passphrase": OWNER, "kind": "owner",
                "firstName": "Mary", "lastName": "Poppins",
                "entries": [&full, &letters, &long, &title_only],
            },
            person(BOB, "Bob", "Razowski", json!([&full, &letters]), bob_invitation),
            person(HAN, "Han", "Solo", json!([&full, &long, &title_only]), han_invitation),
            person(ZOE, "Zo\u{eb}", "M\u{fc}ller", json!([]), zoe_invitation),
        ],
    });

    fs::create_dir_all(&folder)?;
    fs::write(folder.join("witness.vault.json"), vault.to_json() + "\n")?;
    fs::write(
        folder.join("witness.expected.json"),
        serde_json::to_string_pretty(&expected)? + "\n",
    )?;
    Ok(())
}
