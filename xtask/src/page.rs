// Rust guideline compliant 2026-11-30
//! Puts every part of the page into one HTML text.

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail, ensure};
use base64ct::{Base64, Encoding};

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

/// Every visible text, by key.
pub struct Strings(BTreeMap<String, String>);

impl Strings {
    pub fn parse(json: &str) -> Result<Self> {
        let texts = serde_json::from_str(json).context("the strings file is malformed")?;
        Ok(Self(texts))
    }

    fn get(&self, key: &str) -> Result<&str> {
        let text = self.0.get(key).map(String::as_str);
        text.with_context(|| format!("the strings file has no key {key}"))
    }

    /// Checks that the page finds every text it asks for, and that no text is left over.
    fn check(&self, template: &str, app: &str) -> Result<()> {
        for (source, start) in [
            (template, "data-text=\""),
            (template, "data-placeholder=\""),
            (app, "text(\""),
        ] {
            for (at, _) in source.match_indices(start) {
                let rest = &source[at + start.len()..];
                self.get(rest.split('"').next().unwrap_or_default())?;
            }
        }
        for key in self.0.keys() {
            let used = app.contains(&format!("\"{key}\""))
                || template.contains(&format!("\"{key}\""))
                || template.contains(&format!("{{{{text:{key}}}}}"));
            ensure!(used, "no page uses the text {key}");
        }
        Ok(())
    }

    /// Writes the texts as JSON that cannot close the `<script>` element around it.
    fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(&self.0)?.replace('<', "\\u003c"))
    }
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
            "vault" => parts.vault.as_deref().unwrap_or(NO_VAULT).to_owned(),
            // `xtask` has the version of the workspace, the same as the crates in the page.
            "version" => env!("CARGO_PKG_VERSION").to_owned(),
            _ => match mark.strip_prefix("text:") {
                Some(key) => escape(parts.strings.get(key)?),
                None => bail!("unknown mark {{{{{mark}}}}} in the template"),
            },
        })
    })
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
    use super::*;

    fn parts(template: &str, app: &str) -> Parts {
        Parts {
            template: template.into(),
            style: String::new(),
            app: app.into(),
            engine: String::new(),
            wasm: vec![1, 2, 3],
            strings: Strings::parse(r#"{"a.b": "Tom & <Jerry>"}"#).unwrap(),
            vault: Some("{}".into()),
        }
    }

    fn failure(template: &str, app: &str) -> String {
        assemble(&parts(template, app)).unwrap_err().to_string()
    }

    #[test]
    fn marks_are_replaced_once() {
        let app = r#"text("a.b"); "{{vault}}""#;
        let page = assemble(&parts("<{{text:a.b}}|{{app}}|{{wasm}}>", app)).unwrap();
        assert_eq!(
            page,
            format!("<Tom &amp; &lt;Jerry&gt;|{app}|AQID>"),
            "a mark inside an inserted source must stay as it is"
        );
    }

    #[test]
    fn a_page_without_vault_says_so() {
        let blank = Parts {
            vault: None,
            ..parts("<{{vault}}>", r#"text("a.b")"#)
        };
        assert_eq!(assemble(&blank).unwrap(), "<null>");
    }

    #[test]
    fn texts_cannot_close_their_element() {
        let page = assemble(&parts("{{strings}}", r#"text("a.b")"#)).unwrap();
        assert!(!page.contains('<'));
        let back: BTreeMap<String, String> = serde_json::from_str(&page).unwrap();
        assert_eq!(back["a.b"], "Tom & <Jerry>");
    }

    #[test]
    fn missing_and_unused_texts_stop_the_build() {
        assert!(failure("", r#"text("a.b"); text("a.c")"#).contains("a.c"));
        assert!(failure(r#"<p data-text="x.y">"#, "").contains("x.y"));
        assert!(failure(r#"<input data-placeholder="x.z">"#, "").contains("x.z"));
        assert!(failure("", "").contains("a.b"));
    }

    #[test]
    fn unsafe_sources_and_unknown_marks_stop_the_build() {
        assert!(failure("{{app}}", r#"text("a.b"); "</SCRIPT>""#).contains("</script"));
        assert!(failure("{{other}}", r#"text("a.b")"#).contains("other"));
    }
}
