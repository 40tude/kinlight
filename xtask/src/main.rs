// Rust guideline compliant 2026-11-30
//! Build helper, run with `cargo run -p xtask -- <task>`.

mod engine;
mod page;
mod strings;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs};

use anyhow::{Context, Result, anyhow};
use kinlight_core::Vault;

use crate::page::Parts;
use crate::strings::{REFERENCE, Strings};

const USAGE: &str = "\
Usage: cargo run -p xtask -- dist [VAULT.json]

Builds kinlight-wasm and combines it with web/ and the encrypted vault into one
self-contained HTML file, in the dist folder of the cargo target directory.
Without a vault, the page is blank and offers to create one.";

/// Exit code for a wrong command line, as most command-line tools do.
const EXIT_USAGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let result = match args.as_slice() {
        [task] if task == "dist" => dist(None),
        [task, vault] if task == "dist" => dist(Some(Path::new(vault))),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    match result {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

/// Builds the HTML file, blank when there is no vault, and returns its path.
fn dist(vault: Option<&Path>) -> Result<PathBuf> {
    let vault = vault.map(read_vault).transpose()?;
    let name = vault.as_ref().map_or_else(
        || "kinlight_creator.html".to_owned(),
        |vault| format!("kinlight_vault_{}.html", vault.version()),
    );
    let root = workspace_root()?;
    let web = |name: &str| read(&root.join("web").join(name));
    let engine = engine::build(&root)?;
    let html = page::assemble(&Parts {
        template: web("index.html")?,
        style: web("style.css")?,
        app: web("app.js")?,
        engine: format!("{}\n{}", engine.glue, web("engine.js")?),
        wasm: engine.wasm,
        strings: read_strings(&root.join("web"))?,
        vault: vault.as_ref().map(Vault::to_json),
    })?;

    let folder = engine.target_dir.join("dist");
    fs::create_dir_all(&folder).with_context(|| format!("cannot create {}", folder.display()))?;
    let path = folder.join(name);
    fs::write(&path, html).with_context(|| format!("cannot write {}", path.display()))?;
    Ok(path)
}

/// Reads the English texts, then every `strings.<code>.json` beside them: adding a language is adding
/// its file. What is wrong with a translation that may stay incomplete is said on the error output.
fn read_strings(web: &Path) -> Result<Strings> {
    let file = |code: &str| web.join(format!("strings.{code}.json"));
    let mut strings = Strings::parse(&read(&file(REFERENCE))?)?;

    let mut codes = Vec::new();
    let entries = fs::read_dir(web).with_context(|| format!("cannot list {}", web.display()))?;
    for entry in entries {
        let name = entry?.file_name();
        let code = name.to_str().and_then(|name| {
            name.strip_prefix("strings.")
                .and_then(|rest| rest.strip_suffix(".json"))
        });
        codes.extend(code.filter(|code| *code != REFERENCE).map(str::to_owned));
    }
    codes.sort_unstable();

    for code in codes {
        for problem in strings.translate(&code, &read(&file(&code))?)? {
            eprintln!("warning: {problem}");
        }
    }
    Ok(strings)
}

fn read_vault(path: &Path) -> Result<Vault> {
    Vault::from_json(read(path)?)
        .map_err(|error| anyhow!("{} is not a usable vault: {error}", path.display()))
}

/// Reads a text file, with the same line ends on every system.
fn read(path: &Path) -> Result<String> {
    let text =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    Ok(text.replace("\r\n", "\n"))
}

fn workspace_root() -> Result<PathBuf> {
    let xtask = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = xtask.parent().context("xtask has no parent folder")?;
    Ok(root.to_path_buf())
}
