// Rust guideline compliant 2026-11-30
//! `kinlight`: opens a vault file and prints what one person may read.

mod render;
mod source;

use std::ffi::OsString;
use std::io::{self, BufRead, IsTerminal};
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use anyhow::{Context, Result, anyhow};
use kinlight_core::{Passphrase, Unlocked};
use zeroize::Zeroizing;

const USAGE: &str = "\
Opens a Kinlight vault and prints everything that your passphrase gives access to,
PASSWORDS INCLUDED. Nothing is written to disk.

Usage: kinlight <FILE>

  <FILE>  the vault, either the HTML file or its JSON block

The passphrase is asked on the terminal and is not shown while you type. When the
input is redirected, its first line is the passphrase.";

/// Warns that nothing moves on screen, which otherwise looks like a frozen program.
///
/// Pasting is up to the terminal: some send the pasted text to the program, others do not.
const PROMPT: &str = "\
Type your passphrase, then press Enter. Nothing appears and the cursor does not move.
Pasting may not work, depending on your terminal.
Passphrase: ";

/// Exit code for a wrong command line, as most command-line tools do.
const EXIT_USAGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let [arg] = args.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(EXIT_USAGE);
    };
    if arg == "--help" || arg == "-h" {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match open(Path::new(arg)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn open(path: &Path) -> Result<()> {
    let bytes = fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    // A few bytes damaged elsewhere in the page must not prevent from reading the vault.
    let vault = source::parse(&String::from_utf8_lossy(&bytes))?;
    let passphrase = ask_passphrase().context("cannot read the passphrase")?;
    let unlocked = vault.unlock(&passphrase).map_err(|error| {
        if error.is_wrong_passphrase() {
            anyhow!("wrong passphrase")
        } else {
            source::explain(&error)
        }
    })?;

    render::print(&mut io::stdout().lock(), vault.version(), &unlocked)
        .context("cannot print the vault")?;
    let damaged = match &unlocked {
        Unlocked::Owner(owner) => owner.damaged_count(),
        Unlocked::Beneficiary(view) => view.damaged_count(),
    };
    if damaged > 0 {
        eprintln!(
            "\nWARNING: {} damaged and cannot be shown. Try another copy of this vault.",
            if damaged == 1 {
                "1 entry is".to_owned()
            } else {
                format!("{damaged} entries are")
            }
        );
    }
    Ok(())
}

/// Reads the passphrase without showing it, or from the first line of a redirected input.
fn ask_passphrase() -> io::Result<Passphrase> {
    let stdin = io::stdin();
    if stdin.is_terminal() {
        let typed = Zeroizing::new(rpassword::prompt_password(PROMPT)?);
        return Ok(Passphrase::new(typed.as_str()));
    }
    let mut line = Zeroizing::new(String::new());
    stdin.lock().read_line(&mut line)?;
    // Only the line ending goes away: the format says that spaces count.
    let text = line.strip_suffix('\n').unwrap_or(&line);
    Ok(Passphrase::new(text.strip_suffix('\r').unwrap_or(text)))
}
