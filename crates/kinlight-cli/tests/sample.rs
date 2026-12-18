// Rust guideline compliant 2026-11-30
//! Runs the real program on the sample vault of `test-vectors/v1`.
//!
//! Failure messages never include the output of the program, which holds decrypted content.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::{env, fs, process};

use serde_json::Value;

const VAULT: &str = include_str!("../../../test-vectors/v1/family.vault.json");
const EXPECTED: &str = include_str!("../../../test-vectors/v1/family.expected.json");

/// A file in the system temp folder, deleted at the end of the test.
struct TempFile(PathBuf);

impl TempFile {
    fn new(name: &str, content: impl AsRef<[u8]>) -> Self {
        let path = env::temp_dir().join(format!("kinlight_cli_{}_{name}", process::id()));
        fs::write(&path, content).unwrap();
        Self(path)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        // Nothing useful can be done if the system refuses.
        drop(fs::remove_file(&self.0));
    }
}

fn run(file: &Path, input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kinlight"))
        .arg(file)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The program stops before reading its input when the file is not a vault.
    drop(child.stdin.take().unwrap().write_all(input.as_bytes()));
    child.wait_with_output().unwrap()
}

fn expected() -> Value {
    serde_json::from_str(EXPECTED).unwrap()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

/// Checks that each person sees all of their entries, and nothing of the others.
fn check_everyone(file: &Path, line_ending: &str) {
    let expected = expected();
    let people = expected["people"].as_array().unwrap();
    // The owner comes first in the file and sees every entry.
    let all = people[0]["entries"].as_array().unwrap();
    for (index, person) in people.iter().enumerate() {
        let output = run(
            file,
            &format!("{}{line_ending}", text(&person["passphrase"])),
        );
        assert!(output.status.success(), "person {index} cannot open");
        assert!(output.stderr.is_empty(), "person {index} gets a warning");
        let shown = String::from_utf8(output.stdout).unwrap();
        assert!(shown.contains(text(&person["firstName"])));
        assert!(shown.contains(&format!("({})", text(&person["kind"]))));

        let mine = person["entries"].as_array().unwrap();
        assert!(shown.contains(&format!("Entries: {}\n", mine.len())));
        for (number, entry) in all.iter().enumerate() {
            let visible = mine.contains(entry);
            for (field, value) in entry.as_object().unwrap() {
                for line in text(value).lines() {
                    assert_eq!(
                        shown.contains(line),
                        visible,
                        "person {index}, entry {number}, field {field}"
                    );
                }
            }
        }
    }
}

#[test]
fn everyone_sees_their_own_entries_in_the_json_file() {
    check_everyone(&TempFile::new("plain.json", VAULT).0, "\n");
}

#[test]
fn everyone_sees_their_own_entries_in_the_html_file() {
    // The scripts of the real page will quote the tag of the vault, before and after it.
    let decoy = r#"<script>save('<script id="kinlight-vault" type="application/json">' + json + '<\/script>');</script>"#;
    let mut page = format!(
        "<!DOCTYPE html><html><body>{decoy}\n\
         <script id=\"kinlight-vault\" type=\"application/json\">\n{VAULT}</script>\n\
         {decoy}</body></html>"
    )
    .into_bytes();
    // One byte damaged outside of the vault.
    page.push(0xff);
    check_everyone(&TempFile::new("page.html", page).0, "\r\n");
}

#[test]
fn byte_order_mark_is_ignored() {
    let file = TempFile::new("bom.json", format!("\u{feff}{VAULT}"));
    let output = run(&file.0, text(&expected()["people"][1]["passphrase"]));
    assert!(output.status.success());
}

#[test]
fn owner_sees_who_reads_each_entry() {
    let file = TempFile::new("owner.json", VAULT);
    let output = run(&file.0, text(&expected()["people"][0]["passphrase"]));
    let shown = String::from_utf8(output.stdout).unwrap();
    let visible: Vec<_> = shown
        .lines()
        .filter_map(|line| line.strip_prefix("Visible to: "))
        .collect();
    // Same order as the entries: bank, shared, wallet.
    assert!(visible == ["Bob RAZOWSKI", "Paul DURAND, Bob RAZOWSKI", "Paul DURAND"]);
}

#[test]
fn wrong_passphrases_all_get_the_same_answer() {
    let file = TempFile::new("wrong.json", VAULT);
    for (index, wrong) in expected()["wrongPassphrases"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let output = run(&file.0, &format!("{}\n", text(wrong)));
        assert_eq!(output.status.code(), Some(1), "wrong passphrase {index}");
        assert!(output.stdout.is_empty());
        assert!(output.stderr == b"error: wrong passphrase\n");
    }
}

#[test]
fn damaged_entry_gives_a_warning_and_the_other_ones() {
    let mut vault: Value = serde_json::from_str(VAULT).unwrap();
    vault["entries"][0]["ct"] = "AAAA".into();
    let file = TempFile::new("damaged.json", vault.to_string());
    let output = run(&file.0, text(&expected()["people"][0]["passphrase"]));
    assert!(output.status.success());
    let shown = String::from_utf8(output.stdout).unwrap();
    assert!(shown.contains("Entries: 2\n"));
    let warning = String::from_utf8(output.stderr).unwrap();
    assert!(warning.contains("1 entry is damaged"));
    assert!(warning.contains("another copy"));
}

#[test]
fn unusable_files_are_explained() {
    let cases = [
        ("empty.html", "", "no Kinlight vault"),
        (
            "other.html",
            "<html><script>1</script></html>",
            "no Kinlight vault",
        ),
        (
            "blank.html",
            r#"<script id="kinlight-vault" type="application/json">null</script>"#,
            "no Kinlight vault",
        ),
        (
            "emptied.html",
            r#"<script id="kinlight-vault" type="application/json"></script>"#,
            "damaged",
        ),
        ("v0.json", r#"{"format":"kinlight-v0"}"#, "kinlight-v1"),
        (
            "v0.html",
            include_str!("../../../prototypes/v0/coffre_demo.html"),
            "kinlight-v1",
        ),
        ("cut.json", &VAULT[..VAULT.len() / 2], "damaged"),
    ];
    for (name, content, reason) in cases {
        let file = TempFile::new(name, content);
        let output = run(&file.0, "");
        assert_eq!(output.status.code(), Some(1), "{name}");
        assert!(output.stdout.is_empty(), "{name}");
        let message = String::from_utf8(output.stderr).unwrap();
        assert!(message.contains(reason), "{name}: {message}");
    }
    let output = run(Path::new("does_not_exist.html"), "");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        output
            .stderr
            .starts_with(b"error: cannot read does_not_exist.html")
    );
}

#[test]
fn command_line_needs_exactly_one_file() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_kinlight"))
            .args(args)
            .output()
            .unwrap()
    };
    assert_eq!(run(&[]).status.code(), Some(2));
    assert_eq!(run(&["a.html", "b.html"]).status.code(), Some(2));
    assert_eq!(run(&["--help"]).status.code(), Some(0));
}
