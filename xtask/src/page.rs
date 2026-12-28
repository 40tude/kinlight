// Rust guideline compliant 2026-11-30
//! Puts every part of the page into one HTML text.

use anyhow::{Context, Result, bail, ensure};
use base64ct::{Base64, Encoding};

use crate::strings::{NO_SCRIPT_KEY, Strings};

/// Content of the vault element in a blank page, see section 1 of `docs/FORMAT-v1.md`.
///
/// `web/app.js` offers to create a vault only when it finds exactly this value. An empty element is
/// a damaged vault.
const NO_VAULT: &str = "null";

/// Everything that ends up in the file.
pub struct Parts {
    /// HTML with `{{name}}` and `{{text:key}}` marks.
    pub template: String,
    pub style: String,
    pub app: String,
    pub engine: String,
    pub wasm: Vec<u8>,
    pub strings: Strings,
    /// JSON block written by the core, which never contains `<`. `None` builds a blank page.
    pub vault: Option<String>,
}

/// Builds the complete HTML file.
pub fn assemble(parts: &Parts) -> Result<String> {
    parts.strings.check(&parts.template, &parts.app)?;
    fill(&parts.template, |mark| {
        Ok(match mark {
            "style" => inline(&parts.style, "</style")?.to_owned(),
            "app" => inline(&parts.app, "</script")?.to_owned(),
            "engine" => inline(&parts.engine, "</script")?.to_owned(),
            "wasm" => Base64::encode_string(&parts.wasm),
            "strings" => parts.strings.to_json()?,
            "no_script" => no_script(&parts.strings)?,
            "vault" => parts.vault.as_deref().unwrap_or(NO_VAULT).to_owned(),
            // `xtask` has the version of the workspace, the same as the crates in the page.
            "version" => env!("CARGO_PKG_VERSION").to_owned(),
            _ => match mark.strip_prefix("text:") {
                Some(key) => escape(parts.strings.english(key)?),
                None => bail!("unknown mark {{{{{mark}}}}} in the template"),
            },
        })
    })
}

/// The message for where scripts do not run, one paragraph of it per language.
fn no_script(strings: &Strings) -> Result<String> {
    let lines: Vec<String> = strings
        .in_every_language(NO_SCRIPT_KEY)?
        .into_iter()
        .map(|(code, sentence)| {
            let sentence = escape(sentence);
            format!(
                "<span lang=\"{}\"><b>Kinlight</b>: {sentence}</span>",
                escape(code)
            )
        })
        .collect();
    Ok(lines.join("<br><br>"))
}

/// Replaces each `{{mark}}` of the template. The inserted texts are not searched for marks.
fn fill(template: &str, value: impl Fn(&str) -> Result<String>) -> Result<String> {
    let mut page = String::new();
    let mut rest = template;
    while let Some((before, after)) = rest.split_once("{{") {
        let (mark, next) = after.split_once("}}").context("a mark is not closed")?;
        page.push_str(before);
        page.push_str(&value(mark)?);
        rest = next;
    }
    page.push_str(rest);
    Ok(page)
}

/// Refuses a source that would end its HTML element too early.
fn inline<'a>(source: &'a str, end_tag: &str) -> Result<&'a str> {
    let lower = source.to_ascii_lowercase();
    // After "<!--", browsers read the end of a script differently.
    ensure!(
        !lower.contains(end_tag) && !lower.contains("<!--"),
        "a source contains {end_tag} or <!--, which breaks the page"
    );
    Ok(source.trim_end())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// A script that uses every text of `parts`.
    const APP: &str = r#"text("a.b"); "language.name""#;

    fn parts(template: &str, app: &str) -> Parts {
        Parts {
            template: template.into(),
            style: String::new(),
            app: app.into(),
            engine: String::new(),
            wasm: vec![1, 2, 3],
            strings: Strings::parse(r#"{"a.b": "Tom & <Jerry>", "language.name": "E"}"#).unwrap(),
            vault: Some("{}".into()),
        }
    }

    fn failure(template: &str, app: &str) -> String {
        assemble(&parts(template, app)).unwrap_err().to_string()
    }

    #[test]
    fn marks_are_replaced_once() {
        let app = r#"text("a.b"); "language.name"; "{{vault}}""#;
        let page = assemble(&parts("<{{text:a.b}}|{{app}}|{{wasm}}>", app)).unwrap();
        assert_eq!(
            page,
            format!("<Tom &amp; &lt;Jerry&gt;|{app}|AQID>"),
            "a mark inside an inserted source must stay as it is"
        );
    }

    #[test]
    fn the_message_without_scripts_is_in_every_language() {
        let english = r#"{"app.no_script": "No <script>", "language.name": "English"}"#;
        let french = r#"{
            "app.no_script": {"en": "No <script>", "text": "Pas de <script>"},
            "language.name": {"en": "English", "text": "Français"}
        }"#;
        let mut strings = Strings::parse(english).unwrap();
        strings.translate("fr-FR", french).unwrap();
        let page = assemble(&Parts {
            strings,
            ..parts("{{no_script}}", r#""language.name""#)
        });
        assert_eq!(
            page.unwrap(),
            "<span lang=\"en-US\"><b>Kinlight</b>: No &lt;script&gt;</span><br><br>\
             <span lang=\"fr-FR\"><b>Kinlight</b>: Pas de &lt;script&gt;</span>"
        );
    }

    #[test]
    fn a_page_without_vault_says_so() {
        let blank = Parts {
            vault: None,
            ..parts("<{{vault}}>", APP)
        };
        assert_eq!(assemble(&blank).unwrap(), "<null>");
    }

    #[test]
    fn texts_cannot_close_their_element() {
        let page = assemble(&parts("{{strings}}", APP)).unwrap();
        assert!(!page.contains('<'));
        let back: BTreeMap<String, BTreeMap<String, String>> = serde_json::from_str(&page).unwrap();
        assert_eq!(back["en-US"]["a.b"], "Tom & <Jerry>");
    }

    #[test]
    fn missing_and_unused_texts_stop_the_build() {
        assert!(failure("", r#"text("a.b"); "language.name"; text("a.c")"#).contains("a.c"));
        assert!(failure(r#"<p data-text="x.y">"#, "").contains("x.y"));
        assert!(failure(r#"<input data-placeholder="x.z">"#, "").contains("x.z"));
        assert!(failure("", "").contains("a.b"));
    }

    #[test]
    fn unsafe_sources_and_unknown_marks_stop_the_build() {
        let closing = r#"text("a.b"); "language.name"; "</SCRIPT>""#;
        assert!(failure("{{app}}", closing).contains("</script"));
        assert!(failure("{{other}}", APP).contains("other"));
    }
}
