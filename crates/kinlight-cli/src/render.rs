// Rust guideline compliant 2026-11-30
//! Prints the decrypted content as plain text.

use std::collections::BTreeMap;
use std::fmt::{self, Display, Formatter, Write as _};
use std::io::{self, Write};

use kinlight_core::{Entry, EntryId, OwnerVault, PersonName, Unlocked, Version};

/// Prints everything that the person who opened the vault may read.
pub fn print(out: &mut impl Write, version: &Version, unlocked: &Unlocked) -> io::Result<()> {
    writeln!(out, "Vault version: {} (UTC)", version.as_str())?;
    match unlocked {
        Unlocked::Owner(owner) => {
            print_person(out, owner.name(), "owner")?;
            let readers = readers(owner);
            writeln!(
                out,
                "Beneficiaries: {}",
                names(owner.beneficiaries().iter().map(|b| b.name()))
            )?;
            print_count(out, owner.entries().len())?;
            for (index, (id, entry)) in owner.entries().enumerate() {
                print_entry(out, index + 1, entry)?;
                let people = readers.get(id).into_iter().flatten().copied();
                writeln!(out, "Visible to: {}", names(people))?;
            }
        }
        Unlocked::Beneficiary(view) => {
            print_person(out, view.name(), "beneficiary")?;
            print_count(out, view.entries().len())?;
            for (index, (_, entry)) in view.entries().enumerate() {
                print_entry(out, index + 1, entry)?;
            }
        }
    }
    out.flush()
}

/// Lists the beneficiaries who see each entry.
fn readers(owner: &OwnerVault) -> BTreeMap<&EntryId, Vec<&PersonName>> {
    let mut readers: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for person in owner.beneficiaries() {
        for (id, _) in owner.view_as(person.id()).into_iter().flatten() {
            readers.entry(id).or_default().push(person.name());
        }
    }
    readers
}

fn names<'a>(people: impl Iterator<Item = &'a PersonName>) -> String {
    let names: Vec<_> = people
        .map(|name| Safe(&name.to_string()).to_string())
        .collect();
    if names.is_empty() {
        "nobody".to_owned()
    } else {
        names.join(", ")
    }
}

fn print_person(out: &mut impl Write, name: &PersonName, role: &str) -> io::Result<()> {
    writeln!(out, "Opened as: {} ({role})", Safe(&name.to_string()))
}

fn print_count(out: &mut impl Write, count: usize) -> io::Result<()> {
    writeln!(out, "Entries: {count}")
}

fn print_entry(out: &mut impl Write, number: usize, entry: &Entry) -> io::Result<()> {
    writeln!(out, "\n--- {number}. {} ---", Safe(&entry.title))?;
    for (label, value) in [
        ("URL", &entry.url),
        ("Login", &entry.login),
        ("Password", &entry.password),
    ] {
        if !value.is_empty() {
            writeln!(out, "{label}: {}", Safe(value))?;
        }
    }
    let steps = entry
        .procedure
        .lines()
        .filter(|step| !step.trim().is_empty());
    for (index, step) in steps.enumerate() {
        if index == 0 {
            writeln!(out, "Procedure:")?;
        }
        writeln!(out, "  {}. {}", index + 1, Safe(step))?;
    }
    if !entry.notes.is_empty() {
        writeln!(out, "Notes:")?;
        for line in entry.notes.lines() {
            writeln!(out, "  {}", Safe(line))?;
        }
    }
    Ok(())
}

/// Text of the vault, made safe for a terminal.
///
/// Anyone can forge a vault, and a terminal obeys some invisible characters: they could hide or
/// rewrite what is on screen. These characters are shown as `\u{1b}` instead.
struct Safe<'a>(&'a str);

impl Display for Safe<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for c in self.0.chars() {
            // The two ranges reorder the text around them (Unicode bidirectional controls).
            let reorders = matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
            if reorders || (c.is_control() && c != '\t') {
                write!(f, "{}", c.escape_unicode())?;
            } else {
                f.write_char(c)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_entry_cannot_send_commands_to_the_terminal() {
        let mut entry = Entry::new("Fake\u{1b}[2J\rtitle\u{202e}");
        entry.password = "Fake\n--- 9. Forged ---".into();
        entry.procedure = "One\u{7}\n\n  \nTwo".into();
        entry.notes = "Caf\u{e9}\tnoir\u{9b}2J".into();
        let mut out = Vec::new();
        print_entry(&mut out, 1, &entry).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert_eq!(
            text,
            "\n--- 1. Fake\\u{1b}[2J\\u{d}title\\u{202e} ---\n\
             Password: Fake\\u{a}--- 9. Forged ---\n\
             Procedure:\n  1. One\\u{7}\n  2. Two\n\
             Notes:\n  Caf\u{e9}\tnoir\\u{9b}2J\n"
        );
    }
}
