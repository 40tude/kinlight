# Localization

Status: open

## History

* 2026-12-28 : Step 4, French screens written by following the document; to review.
* 2026-12-28 : Step 3, `docs/LOCALIZATION.md` written, not yet followed.
* 2026-12-28 : Step 2 coded in `feat/localization_FR`, not tried by hand.
* 2026-12-28 : Initial document: decisions on languages, plan, points to settle. No code yet.

## Question

How does Kinlight come in several languages, in the application (the vault file) and in the user guide, and how can a
contributor add one?

## Example

Mary is French, her son Tom lives in London. Both get the same vault: Mary reads it in French, Tom in English. Later,
a contributor who speaks Polish adds Polish, and the author of Kinlight cannot read it.

## Decisions

Full text in `docs/STATUS.md`, "Decided on 2026-12-28".

**Application**

- One file holds every language. It follows the language of the browser, English by default, and the first screen lets
  the person change it.
- The 6 words and the control words stay in English. So does the command-line tool.
- English and French are complete, or the build fails. In another language a missing text shows in English.

**User guide**

- English and French. French is translated at the end of the beta. Optional for another language.

**Keeping a translation up to date**

- Application, one text at a time: the translation file keeps the English sentence beside the translated one.
- Guide, one page at a time: the translated page holds the fingerprint of the English page (`translated_from`).
- French behind: the CI fails. Another language behind: the CI lists it, a screen shows the new English text, a guide
  page shows a banner.

**Contributions**

- No language is accepted without a reviewer: a second person who reads it, other than its author.
- Review by pull request: the author opens it; the reviewer, with any GitHub account, comments on lines, suggests
  changes, then approves and says what was read. Several reviewers may share the work. It is merged when every screen
  text is approved, and every guide page offered. A text changed after an approval is approved again.
- Finding a reviewer: the author of the translation proposes one; otherwise an issue "Review wanted: Polish", labeled
  `help wanted`. Without a reviewer, the language waits.
- A language that gets too many complaints can be removed: deleting its files is enough, with no list of languages
  elsewhere. Vaults already sent keep it; a vault updated afterwards shows English.
- One file per language, `web/strings.<code>.json`, found by the build. Each key holds the English sentence (`en`) and
  the translated one (`text`); `language.name` is the name shown on the first screen. A browser set to `fr-CA` gets
  French. `web/strings.en-US.json` stays the reference.
- Plurals: a counted text holds one sentence per form of `Intl.PluralRules` (`one`, `few`, `many`, `other`...), in
  `en` and in `text`; `other` is required and serves when a form is missing. `LOCALIZATION.md` lists the forms of each
  language.
- Safety texts, which the reviewer reads first: those where a wrong translation can make somebody reveal a secret,
  let an intruder in, or lose data. `LOCALIZATION.md` lists their keys.
- One branch per language, `feat/localization_FR`, `feat/localization_PL`..., so that translations can go on side by
  side. The code common to every language is written in the French one.
- The reviewer also follows the walkthroughs of `LOCALIZATION.md`, with two files that the translator sends: a sentence
  read alone does not show whether it is understood in the middle of an action.
- `docs/LOCALIZATION.md` explains all of this, for the application and for the guide.

## Plan

| Step | Content | Where |
|---|---|---|
| 1 | This document | `main` |
| 2 | Code: several languages in the file, choice on the first screen, plurals, numbers, sorting, English sentences watched | branch |
| 3 | Write `docs/LOCALIZATION.md` | branch |
| 4 | Translate the screens into French by following that document to the letter, and fix it where it fails | branch |
| 5 | Tries, merge into `main`, new beta | branch, then `main` |
| 6 | Guide in French and fingerprints, at the end of the beta | another branch |

The branch keeps `main` publishable: a fix of the beta can still be released meanwhile.

Rejected: one branch for everything (the guide would keep it open for weeks); writing `LOCALIZATION.md` before the code
(it would describe something that does not exist).

## To settle

Nothing for now.
