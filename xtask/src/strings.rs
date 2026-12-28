// Rust guideline compliant 2026-11-30
//! The texts of the interface in every language, see `docs/open/localization.md`.
//!
//! `web/strings.en-US.json` holds one sentence per key, or one per plural form. Each other language
//! has its own file, where a key holds the English sentence it was translated from (`en`) and the
//! translation (`text`). A translation that does not match today's English is left out of the page,
//! which then shows the English sentence.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

/// Code of the language that the others are translated from.
pub const REFERENCE: &str = "en-US";

/// Languages whose translation must be complete, or the build fails. Those that the author of
/// Kinlight maintains. A listed language without a file is not an error: removing a language is
/// deleting its file.
const COMPLETE: &[&str] = &["fr-FR"];

/// Key of the name of a language, in that language. The page lists the languages with it.
const NAME_KEY: &str = "language.name";

/// Key of the text shown where scripts do not run. The template asks for it in every language, with
/// the mark `{{no_script}}`.
pub const NO_SCRIPT_KEY: &str = "app.no_script";

/// Plural forms that `Intl.PluralRules` can ask for.
const FORMS: &[&str] = &["zero", "one", "two", "few", "many", "other"];

/// A sentence, or one sentence per plural form of the number that it counts.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(untagged)]
enum Text {
    Plain(String),
    Forms(BTreeMap<String, String>),
}

impl Text {
    fn sentences(&self) -> Vec<&str> {
        match self {
            Self::Plain(sentence) => vec![sentence],
            Self::Forms(forms) => forms.values().map(String::as_str).collect(),
        }
    }

    /// The `{name}` marks of all the sentences. A form such as `one` may leave one out.
    fn marks(&self) -> BTreeSet<&str> {
        let after_braces = |sentence| str::split(sentence, '{').skip(1);
        self.sentences()
            .into_iter()
            .flat_map(after_braces)
            .filter_map(|rest| rest.split_once('}').map(|(mark, _)| mark))
            .collect()
    }

    fn has_bold(&self) -> bool {
        self.sentences()
            .iter()
            .any(|sentence| sentence.contains("**"))
    }

    /// Says what makes this text unusable on its own, if anything.
    fn flaw(&self) -> Option<&'static str> {
        if let Self::Forms(forms) = self {
            if !forms.contains_key("other") {
                return Some("the form \"other\" is missing");
            }
            if forms.keys().any(|form| !FORMS.contains(&form.as_str())) {
                return Some("unknown plural form");
            }
        }
        let odd = |sentence: &&str| !sentence.matches("**").count().is_multiple_of(2);
        if self.sentences().iter().any(odd) {
            return Some("a ** is not closed");
        }
        let blank = |sentence: &&str| sentence.trim().is_empty();
        self.sentences().iter().any(blank).then_some("empty text")
    }
}

/// One key of a translation file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Translation {
    en: Text,
    text: Text,
}

/// Every visible text, by language then by key.
#[derive(Debug)]
pub struct Strings {
    reference: BTreeMap<String, Text>,
    /// Only the translations that the page may show.
    translations: BTreeMap<String, BTreeMap<String, Text>>,
}

impl Strings {
    /// Reads the English texts.
    pub fn parse(json: &str) -> Result<Self> {
        let reference: BTreeMap<String, Text> =
            serde_json::from_str(json).context("the English strings file is malformed")?;
        for (key, text) in &reference {
            if let Some(flaw) = text.flaw() {
                bail!("{REFERENCE}, {key}: {flaw}");
            }
        }
        ensure!(
            reference.contains_key(NAME_KEY),
            "{REFERENCE} has no key {NAME_KEY}"
        );
        Ok(Self {
            reference,
            translations: BTreeMap::new(),
        })
    }

    /// Adds the translation file of the language `code`, and returns what is wrong with it.
    ///
    /// Fails on a file that cannot be read, on a language without a name, and on any problem of a
    /// language that must be complete.
    pub fn translate(&mut self, code: &str, json: &str) -> Result<Vec<String>> {
        let file: BTreeMap<String, Translation> = serde_json::from_str(json)
            .with_context(|| format!("the strings file of {code} is malformed"))?;

        let mut problems: Vec<String> = file
            .keys()
            .filter(|key| !self.reference.contains_key(*key))
            .map(|key| format!("{code}, {key}: no such key in English"))
            .collect();
        let mut texts = BTreeMap::new();
        for (key, english) in &self.reference {
            let found = file.get(key);
            let problem = match found {
                None => Some("not translated"),
                Some(translation) => check_translation(english, translation),
            };
            match (problem, found) {
                (None, Some(translation)) => {
                    texts.insert(key.clone(), &translation.text);
                }
                (problem, _) => {
                    problems.extend(problem.map(|problem| format!("{code}, {key}: {problem}")));
                }
            }
        }

        ensure!(
            texts.contains_key(NAME_KEY),
            "{code} has no usable {NAME_KEY}"
        );
        ensure!(
            problems.is_empty() || !COMPLETE.contains(&code),
            "{code} must be complete:\n{}",
            problems.join("\n")
        );
        let texts = texts
            .into_iter()
            .map(|(key, text): (String, &Text)| (key, text.clone()))
            .collect();
        self.translations.insert(code.to_owned(), texts);
        Ok(problems)
    }

    /// The English sentence of a key that has no plural forms.
    pub fn english(&self, key: &str) -> Result<&str> {
        match self.reference.get(key) {
            Some(Text::Plain(sentence)) => Ok(sentence),
            Some(Text::Forms(_)) => bail!("the text {key} counts something: the template cannot"),
            None => bail!("the strings file has no key {key}"),
        }
    }

    /// The sentence of a key in each language that has it, English first, with the code of each.
    pub fn in_every_language(&self, key: &str) -> Result<Vec<(&str, &str)>> {
        let mut sentences = vec![(REFERENCE, self.english(key)?)];
        for (code, texts) in &self.translations {
            if let Some(Text::Plain(sentence)) = texts.get(key) {
                sentences.push((code, sentence));
            }
        }
        Ok(sentences)
    }

    /// Checks that the page finds every text it asks for, and that no text is left over.
    pub fn check(&self, template: &str, app: &str) -> Result<()> {
        for (source, start) in [
            (template, "data-text=\""),
            (template, "data-placeholder=\""),
            (app, "text(\""),
        ] {
            for (at, _) in source.match_indices(start) {
                let rest = &source[at + start.len()..];
                let key = rest.split('"').next().unwrap_or_default();
                ensure!(
                    self.reference.contains_key(key),
                    "the strings file has no key {key}"
                );
            }
        }
        for key in self.reference.keys() {
            let used = app.contains(&format!("\"{key}\""))
                || template.contains(&format!("\"{key}\""))
                || template.contains(&format!("{{{{text:{key}}}}}"))
                || (key == NO_SCRIPT_KEY && template.contains("{{no_script}}"));
            ensure!(used, "no page uses the text {key}");
        }
        Ok(())
    }

    /// Writes all the languages as JSON that cannot close the `<script>` element around it.
    pub fn to_json(&self) -> Result<String> {
        let mut languages: BTreeMap<&str, &BTreeMap<String, Text>> = self
            .translations
            .iter()
            .map(|(code, texts)| (code.as_str(), texts))
            .collect();
        languages.insert(REFERENCE, &self.reference);
        Ok(serde_json::to_string_pretty(&languages)?.replace('<', "\\u003c"))
    }
}

/// Says why the page must not show this translation of `english`, if it must not.
fn check_translation(english: &Text, translation: &Translation) -> Option<&'static str> {
    let text = &translation.text;
    if translation.en != *english {
        Some("behind the English text")
    } else if let Some(flaw) = text.flaw() {
        Some(flaw)
    } else if matches!(text, Text::Forms(_)) != matches!(english, Text::Forms(_)) {
        Some("plural forms where English has none, or the reverse")
    } else if text.marks() != english.marks() {
        Some("the {marks} are not those of the English text")
    } else if text.has_bold() != english.has_bold() {
        Some("the ** of the English text are not kept")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn english() -> Value {
        json!({
            "language.name": "English",
            "a.hello": "Hello **{name}**",
            "a.files": {"one": "{count} file", "other": "{count} files"},
        })
    }

    fn french() -> Value {
        json!({
            "language.name": {"en": "English", "text": "Français"},
            "a.hello": {"en": "Hello **{name}**", "text": "Bonjour **{name}**"},
            "a.files": {
                "en": {"one": "{count} file", "other": "{count} files"},
                "text": {"one": "{count} fichier", "other": "{count} fichiers"},
            },
        })
    }

    fn translate(code: &str, translation: &Value) -> Result<(Vec<String>, Value)> {
        let mut strings = Strings::parse(&english().to_string())?;
        let problems = strings.translate(code, &translation.to_string())?;
        Ok((problems, serde_json::from_str(&strings.to_json()?)?))
    }

    #[test]
    fn a_complete_translation_is_written_beside_english() {
        let (problems, page) = translate("fr-FR", &french()).unwrap();
        assert!(problems.is_empty());
        assert_eq!(page["en-US"], english());
        assert_eq!(page["fr-FR"]["a.files"]["other"], "{count} fichiers");
    }

    #[test]
    fn a_translation_behind_english_is_left_out() {
        let mut polish = french();
        polish["a.hello"]["en"] = "Hi **{name}**".into();
        let (problems, page) = translate("pl-PL", &polish).unwrap();
        assert_eq!(problems, ["pl-PL, a.hello: behind the English text"]);
        assert_eq!(page["pl-PL"].get("a.hello"), None);
    }

    #[test]
    fn flaws_of_a_translation_are_reported() {
        for text in [
            json!("Bonjour **{nom}**"),
            json!("Bonjour {name}"),
            json!("Bonjour **{name}"),
            json!(""),
            json!({"other": "**{name}**"}),
        ] {
            let mut polish = french();
            polish["a.hello"]["text"] = text.clone();
            let (problems, page) = translate("pl-PL", &polish).unwrap();
            assert_eq!(problems.len(), 1, "{text}");
            assert_eq!(page["pl-PL"].get("a.hello"), None, "{text}");
        }
        let mut polish = french();
        polish["a.files"]["text"] = json!({"one": "{count} plik"});
        assert!(translate("pl-PL", &polish).unwrap().0[0].contains("other"));
    }

    #[test]
    fn a_language_may_have_more_forms_than_english() {
        let mut polish = french();
        polish["a.files"]["text"]["few"] = "{count} pliki".into();
        assert!(translate("pl-PL", &polish).unwrap().0.is_empty());
    }

    #[test]
    fn a_missing_or_unknown_key_stops_french_only() {
        let mut behind = french();
        behind.as_object_mut().unwrap().remove("a.hello");
        behind["a.gone"] = json!({"en": "Gone", "text": "Parti"});

        let error = translate("fr-FR", &behind).unwrap_err().to_string();
        assert!(error.contains("a.hello: not translated"), "{error}");
        assert!(error.contains("a.gone: no such key"), "{error}");
        assert_eq!(translate("pl-PL", &behind).unwrap().0.len(), 2);
    }

    #[test]
    fn a_language_needs_its_name() {
        let mut nameless = french();
        nameless.as_object_mut().unwrap().remove("language.name");
        assert!(translate("pl-PL", &nameless).is_err());
    }
}
