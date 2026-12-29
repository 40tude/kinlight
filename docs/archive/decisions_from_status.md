# Decisions

Status: decided

## History

* 2026-12-23 : Moved out of `docs/STATUS.md`, text unchanged, to keep it short.

## How to read this

The decisions of the project, newest first, with their examples and rejected options. `docs/STATUS.md` lists them one
line each. A later decision can replace an earlier one. "Open decisions", when quoted below, is the list in
`docs/STATUS.md`.

## Decided on 2026-12-29, the French name of a digital legacy vault

"coffre d'héritage numérique", not "coffre numérique à transmettre". The interface keeps « coffre » alone.

## Decided on 2026-12-29, screenshots in the language of the page

Example: Jeanne reads "Appuyez sur Continuer" and saw a button "Continue". The script takes the screenshots in each
language that has screens and a guide, into `guide/<code>/images/auto/`, with the same names; a page shows the English
one when its own is missing. The words typed in them are four lines of `_data/i18n/<code>.yml`. A translator captures
nothing; the author runs `npm run shots`.

Rejected: English pictures everywhere; the captures of all languages in one folder; the language in the file name.

## Decided on 2026-12-29, one folder per language

Example: Ola translates an assistant into Polish. She copies `en/` to `pl/` and translates: no path to correct. The rule
of the whole web site: a thing is a folder, and inside it there is one folder per language, English included
(`guide/en/`, `guide/assistants/<name>/en/`). The published addresses change (`/en/owner.html`) and nothing is kept for
the old ones: the links written in files already sent to testers no longer work. A page that nobody translated shows in
English. This replaces "English stays where it is" (2026-12-28).

Rejected: English at the root with translations in `i18n/<code>/`; small pages that forward the old addresses; one tree
per language for the assistants (one assistant in two places).

## Decided on 2026-12-29, the French words of the web site

Example: the menu of the site said "Propriétaire" and the screens "titulaire": a beneficiary reads two words for one
person. The screens win: "titulaire" everywhere. "courriel" for email, as a screen already says. The whole list is in
`docs/LOCALIZATION.md`, "Prepare before you translate", as a model for other translators. The line "This guide in
French" leaves the page of ideas, in both languages.

Rejected: "propriétaire"; "e-mail".

Decided while reviewing the French pages: the owner page is titled "C'est mon coffre" (rejected: "Ce coffre est à moi",
"Ce coffre est le mien", "Je possède ce coffre"); the menu says "Q&R" where English says "Q&A"; in both languages, the
download link and the link from "write your words on paper" open a new tab, so that the reader keeps their place.

## Decided on 2026-12-29, the user guide is translated into French now

Example: Jeanne reads French only, clicks "How to use Kinlight" in her vault and lands on a test home page. The French
guide is also the way to check that `docs/LOCALIZATION.md` can be followed to the letter. This replaces "the user guide
in French comes last" (2026-12-28). Cost: a later change of an English page is done again in French; meanwhile the page
shows a banner. The assistants are left for later.

Rejected: removing the test home page and waiting; translating the home and beneficiary pages only.

## Decided on 2026-12-29, a password is never printed

Example: Mary shows a password, presses Ctrl+P, and it stays in the printer. The vault must not allow that, and this is
fixed before `0.1.0` (issue #10). How, and whether the 6 words drawn at creation are blocked too, is still open.

## Decided on 2026-12-29, the header of the web site

Example: on a phone in French, the list of languages took the room of the first line of the menu: "Accu...",
"Propriéta...". As in the vault, the logo, "Kinlight" and the list of languages now have their own line, on every
screen, above the menu. The logo and the name are not links ("Home" is just below). The menu keeps its two lines. Only
the header is copied from the vault, not its colors or cards. On paper, the header is hidden like the menu.

Rejected: the list on its own line on a phone only; a logo that leads home; printing the logo and the name (the
beneficiary page could need a second sheet).

## Decided on 2026-12-29, the web site chooses the language as the vault does

Example: Jeanne reads French only and arrives on the English home page. A list at the top right holds every language of
the site; the language of the browser is followed, a choice is remembered on the device, and a page that is not
translated shows in English. It takes a small script. Rejected: a list without script; detection without a list;
"EN | FR".

## Decided on 2026-12-29, images of the assistants

Example: a contributor adds a capture with a real phone number and French text. Images are optional, PNG or WebP,
500 KB at most, with a translated description; diagrams hold numbers rather than words; a translated image is optional
and the English one shows without it; no real data, only one's own drawings and captures. Rejected: SVG (it can run
code), Mermaid (needs a script), images hosted elsewhere, no images.

## Decided on 2026-12-29, who fills `last_modified_date`

Example: a contributor fixes a step on GitHub and forgets the date. The author's `pre-commit` hook fills the date on
their computer; a contributor writes it by hand, and the check of pull requests refuses a changed file whose date did
not change. Rejected: the hook alone; a robot that writes in the pull request; a date computed only at publication.

## Decided on 2026-12-29, template of an assistant

Example: somebody who knows a phone carrier fills `template_assistant.md`. Header and sections are given in
`docs/open/assistants.md`: all sections mandatory, "What to collect" before "Copy into your vault", `date`,
`last_modified_date` (always written in the file, `YYYY-MM-DD HH:MM:SS`) and `checked`, and an entry title that starts
with the prefix of its subject (`Phone -`), so that the owner gives all of them to one person at once. Rejected: a free
article; a form on the site; optional sections; a date computed only at publication; `TEL-` prefixes.

## Decided on 2026-12-29, names of the folders of the assistants

Example: a contributor adds Orange France, another Orange Spain: `phone_orange_fr`, `phone_orange_es`. The rule is
`subject_provider`, lower case, with the country code only when the assistant depends on a country; folders about one
subject sit together. The name is the address of the page and does not change after publication. Rejected: free names;
`provider_subject`; the category in the name; a country code on every name. These names replace `AA_Orange`,
`ZZ_MS_Authenticator` and `CC_Wifi_Maison` in the skeleton.

## Decided on 2026-12-29, order of the list of assistants

Example: with 25 assistants, Mary looks for her phone carrier among banks and accounts. The list has three levels:
family, category, assistant, in the order given in `docs/open/assistants.md` (family "Keys to everything" first). Folders
stay flat, an assistant only names its category, assistants are sorted by title, and empty categories are not shown.
Rejected: one alphabetical list; order by folder name; an order number per assistant; grouping by country.

## Decided on 2026-12-28, translations of the web site

Example: a contributor translates the assistant of a phone carrier into Polish, but not the others. The plan and the
layout are in `docs/open/assistants.md`.

- English stays where it is. Translations go in `i18n/<code>/` next to the English file, with the same name. This
  replaces "under `guide/fr/`" for the user guide.
- No translation: the English page shows. Translation behind English: it shows, with a banner and a link to English.
  A pull request is never refused for a partial translation.
- An assistant must have English only, not even French. The guide and the screens keep their rule.
- The mechanism comes now; the guide is still translated at the end of the beta.

Rejected: `owner.fr.md` next to the English file (hundreds of files in one folder with many languages); one tree per
language (an assistant spread over many folders); empty French pages; machine translation.

## Decided on 2026-12-28, assistants: a guided tour and specialized ones, the architecture first

Example: Mary opens "Assistants", follows the 360° tour to find what she has to write down, then opens the assistant
of her phone carrier. The tour is followed first and again later; the specialized assistants are many.

- First a skeleton with fake content, to test the architecture: the "Assistants" page, the tour, two assistants
  (`AA_Orange`, `ZZ_MS_Authenticator`), then a third one (`CC_Wifi_Maison`) to check that adding one is enough.
- Adding an assistant is dropping one folder at the right place, possibly by pull request: nothing else to edit.

## Decided on 2026-12-28, the assistants are reached from the web site only

Example: Mary does not know what to write about her phone. She opens the web site, where "Assistants" ends the second
line of the menu, next to "Good practices" (as decided on 2026-12-27). The vault gets no link to the assistants.
Rejected: an owner-only link next to "Add an entry" (help at the right moment, but one more text and link in the vault).

## Decided on 2026-12-28, the first witness is made now, from the tag beta.6

Example: during the beta a change breaks the reading of older vaults, and a tester with a `beta.6` file cannot update
it. So `witness/0.1.0-beta.6/` is made now, with the page built from that tag: the one that testers have. `witness/0.1.0/`
is added at the tag, then one at each release that adds a field. Rejected: waiting for `0.1.0` (no safety net until
then); building from `main` (the file would say `beta.6` with another page).

## Decided on 2026-12-28, the witness vault holds the whole file

Example: in `0.5.0`, a change of the page no longer finds the vault inside an old file. Mary cannot update hers. A
witness that is the whole HTML file (fake data, about 1.3 MB) lets a test see it first. Rejected: the encrypted JSON
alone (a few KB, but nothing checks that a newer page can take it out of an older file).

Content, a small vault with each case that can break once: Mary (owner), Bob and Han who see different entries, Zoë
who sees nothing; one entry with every field filled; one with accents, emoji, quotation marks and `<b>`; one with a
long procedure; one with a title only. No entry is hidden from every beneficiary: Kinlight refuses to save that. Rejected: the current sample vault (no accent, nobody
without an entry, no hidden entry); 999 entries (limits are tested elsewhere, and the repository grows).

## Decided on 2026-12-28, the user guide in French comes last

The translation of the guide is the last work of the beta, just before the release `0.1.0`: every other line that changes
the guide is done first, so it is translated once.

## Decided on 2026-12-28, a PNG icon for older browsers

Example: somebody with an older Mac (Safari 16.5.2) opens the vault among ten tabs and sees a grey compass. Safari
shows SVG icons from version 26 only. The vault and the guide give the same drawing as a PNG too; in the vault it is
written in the file (about 2 KB). Not sure: whether an older Safari shows any icon for a local file; the tester will
say. Rejected: doing nothing (only looks, but the fix is small), a PNG alone (less sharp on recent screens).

## Decided on 2026-12-28, first screen

Example: Bob opens the file and sees two titles one under the other, "Kinlight vault" and "Open the vault", which say
almost the same thing.

- The icon and "Kinlight" sit above the cards, beside the list of languages, on the lock screen and on the screen that
  creates a vault. The name of the product is not translated.
- One title per card, both of the same size: "Open my vault" and "I confirm my identity with the owner".
- The name of the owner stays under the screen (spec F-49), in bold. The title of the tab does not change.

Rejected: removing the name of the owner, or showing it only once the vault is open.

## Decided on 2026-12-28, translation with an AI

Example: somebody asks a coding assistant to translate into Italian. `docs/LOCALIZATION.md` gives a prompt to paste,
which sends the AI to the document itself instead of repeating its rules. The author reads every text before the pull
request and says that an AI translated; an AI never counts as a reviewer. Rejected: rules copied in the prompt (they
would drift apart), a chat window without access to the files (texts get lost).

## Decided on 2026-12-28, walkthroughs of a reviewer

Example: a sentence about the control words reads well alone, and is misunderstood during an invitation. A reviewer
follows six journeys of `docs/LOCALIZATION.md` besides reading the texts, and says which ones; all of them are followed
before the merge. Rejected: reading the sentences only.

## Decided on 2026-12-28, the message without scripts

Example: Jeanne opens the file on an iPhone, where no script runs and nobody can choose a language. `app.no_script` is
written in every language, one below the other. The list of safety texts of `docs/LOCALIZATION.md` is validated. Rejected:
English only (that is where the person is stuck).

## Decided on 2026-12-28, safety texts

A text is a safety text when a wrong translation can make somebody reveal a secret, let an intruder in, or lose data. Example: "never read it aloud". `docs/LOCALIZATION.md` lists their keys and the reviewer reads them first. Rejected: a mark in the English file (changes its format, and is forgotten as easily); no list.

## Decided on 2026-12-28, plurals

Example: after an import, Polish needs 1 wiersz, 2 wiersze, 5 wierszy. The browser picks the form (`Intl.PluralRules`) and the file gives one sentence per form, `other` being required. Rejected: two keys, one and several (Polish cannot be written); no plural at all, such as "Lines read: 5" (stiff, and the English to rewrite).

## Decided on 2026-12-28, one translation file per language

Example: a Pole adds `web/strings.pl-PL.json` and nothing else. Each key holds `en` and `text`, the same field names in every language. Rejected: one file with every language (translators collide, removing one needs cutting); PO or XLIFF (a reader to write or add, for about 290 texts).

## Decided on 2026-12-28, one branch per language

`feat/localization_FR`, then `feat/localization_PL`..., so that several translations can go on side by side. To write in `docs/LOCALIZATION.md`.

## Decided on 2026-12-28, plan of the localization and reviewers

- Plan in `docs/open/localization.md`: code in a branch, then `docs/LOCALIZATION.md` (application and guide), then the French screens made by following it to the letter; the French guide at the end of the beta, in another branch.
- **No language is accepted without a reviewer** who reads it, other than its author. Example: no Polish reader shows up, Polish waits. This replaces the fallback of "a language that the author does not read" (comparison by machine translation back into English), which can help but no longer lets a language in.
- Review by pull request: any GitHub account reviews and approves; several may share the work; merged when every screen text is approved, and every guide page offered; a text changed afterwards is approved again.
- A reviewer is proposed by the translator, or asked for in an issue "Review wanted: Polish" (`help wanted`).
- A language that gets too many complaints can be removed by deleting its files, with no list of languages elsewhere. Vaults already sent keep it; a vault updated afterwards shows English.

## Decided on 2026-12-28, a language that the author does not read

Example: an Italian translation passes every check, and one sentence asks to send the 6 words to the owner. A new language is accepted after a second person who reads it, other than its author, has reviewed the pull request. If nobody is found, the author compares the safety texts (6 words, control words, lost passphrase) with the English ones, by machine translation back into English. `LOCALIZATION.md` lists these texts. The same rule applies to later corrections. Rejected: trusting green checks (they see missing texts, not dangerous ones); always requiring a second reader (a rare language could wait for months); accepting only languages that the author reads.

## Decided on 2026-12-28, a translation that falls behind English

Example: a sentence of the owner page changes in English and the French one is forgotten.

- **Guide, one page at a time:** a translated page holds the fingerprint of the English page it was made from (`translated_from`). Any change in the English page flags it.
- **Application, one text at a time:** a translation file keeps the English sentence beside the translated one. A change of this sentence flags it.
- **French:** behind or missing, the CI fails.
- **Other languages:** the CI lists it. On a screen, the new English text shows, because an old safety advice may have become wrong. A guide page that is behind shows a banner saying that the English one is more recent; a missing page leads to the English one.
- **Not watched:** the screenshots (the script takes them again) and `docs/`, which stays in English.
- **Limit:** the check shows that somebody went back to the translation, not that it is right.

Rejected: version numbers raised by hand; comparing file dates; a checklist in `LOCALIZATION.md`.

## Decided on 2026-12-28, the user guide in French

Example: Jeanne reads no English, and the link under the French screens must not lead to an English page. The guide exists in English and French; it is translated at the end of the beta, when the English text is stable; the French screens link to it. For another language the guide is optional. The command-line tool stays in English. This replaces, for the guide, the decision of 2026-12-27 (French in `0.1.0`). Rejected: an English guide only; translating now (twice the work); requiring the guide from every contributor.

## Decided on 2026-12-28, a text missing in a language

Example: a contributor adds Polish, then leaves; a new feature adds 5 texts. English and French must be complete, or the build fails. In another language a missing text shows in English, and the CI lists the missing ones. Rejected: blocking until Polish is complete (an absent contributor stops a release); removing the incomplete language (a Pole who updates the vault loses it); machine translation of the gaps (nobody reads it).

## Decided on 2026-12-28, one file holds every language

Example: Mary is French, her son Tom lives in London; both get the same vault. The file holds every language, follows the language of the browser (English by default), and the first screen lets the person change it. The 6 words and the control words stay in English. Rejected: one file per language (Mary would send two files at each change); a language chosen by the owner and saved in the vault (Tom could not choose).

## Decided on 2026-12-28, the first assistant and outside contributions

The first online assistant, "If something happens to me" (owner dead, phone destroyed), sets the format and the way of writing the next ones, with outside contributors in mind. Example: an expert of a phone carrier explains how to get back the number of a phone lost at sea. To settle when the format is defined: who wrote it, who checked it, when, for which country, under which license.

## Decided on 2026-12-28, the format is frozen now

`kinlight-v1` does not change any more before `0.1.0`: its line moves to "Done so far (betas)". The promise made to users still starts at `0.1.0`, so `README.md`, `docs/FORMAT-v1.md` and `docs/DEVELOPERS.md` stay as they are. The witness vault is still to make.

## Decided on 2026-12-28, titles of the roadmap

Everything to do before `0.1.0`, the freeze of the format included, is listed under "Toward 0.1.0: beta" in `docs/open/ROADMAP.md`. "0.1.0: first release" holds no task, only what the tag means. Example: French screens are coded and tried in a beta, then `v0.1.0` is tagged. Rejected: a "Toward 0.1.0: release" section, which suggests a phase that the tags do not have; a release candidate (`0.1.0-rc.1`), one more step with no use for one author.

## Decided on 2026-12-27 (automatic lock, E-07)

Example: the owner added three entries, is typing a fourth one, and leaves for 30 minutes without saving.

- **Nothing to lose** (a beneficiary, or an owner with no change): after the idle time, the vault locks as with the
  "Lock" button, and its memory is emptied.
- **Changes not saved:** the screen is hidden and nothing is erased. The passphrase shows the vault again, as it was,
  a half filled form included. A wrong passphrase gives the usual message. "Lock and lose my changes" locks after a
  confirmation.
- **Idle time: 5 minutes** (10 at first, shortened on 2026-12-28 after the tries by hand, it felt long), the same for everyone, no setting in the page. One named constant, so that it is easy to
  change if testers ask. Idle means no click, key, touch or scroll in the vault. The page compares
  the time of the clock, so that a computer that slept locks when it wakes up. Rejected: 2 minutes (locks in the
  middle of a procedure), 30 minutes or more, a setting of the owner, one time per role, lock on a change of tab.
- **No warning before**, since nothing is ever lost. After a lock, the lock screen says: "Your vault was locked
  because nothing was done for a while." The sentence goes away once the vault is open. Rejected: a countdown, no
  explanation (the lock looks like a failure), the number of minutes in the text.
- **Screens that show the 6 words** (creation of a vault, invitation; the words and the screen where they are typed
  back): after the same idle time the words are removed and the page goes back (the name screen, already filled, or the
  lock screen), saying to throw away the paper. New words are drawn later. Nothing is lost: no vault and no code exist
  yet. The invitation code and the control words stay, they are not secret. Rejected: do nothing, hide behind a button
  (anyone can press it), ask to type the words to see them again.
- **A passphrase typed on the lock screen and not sent** is emptied after the same idle time, and "Show" is unticked,
  without a message.
- Accepted limit: in the second case the secrets stay in memory. This protects from someone who passes by, not from
  someone who digs into the browser.
- Rejected: no lock while something is not saved; save by itself then lock (a file nobody asked for, which one to
  send?); warn then lock and lose; hide in every case (secrets kept for nothing).

## Decided on 2026-12-27 (the control words are compared in order)

Example: Bob reads his 4 words in any order, and Mary finds all four on her screen. She must not accept them.

- The same words, in the same order, from 1 to 4. Said on both screens, in the guide, in the message to the beneficiary
  and in the documents.
- The button "The words are the same" keeps its words: the instruction above it is enough.

## Decided on 2026-12-27 (CSV import is validated)

- The author considers CSV import (F-45) finished and validated; the tests by hand are closed.
- Accepted without them: real exports of Chrome, Firefox and Bitwarden; a table saved on a Mac, by LibreOffice or
  Numbers; a beta tester importing their own export (parts of H1, H2 and H5).

## Decided on 2026-12-27 (the menu of the guide on two lines)

- On every screen: "Home, Owner, Beneficiary" (who I am), then "Q&A, Good practices" (help). The link of the online
  assistants will go at the end of the second line.
- A screen too narrow cuts the words short ("Benefi…"), it never adds a line.
- Look (2026-12-27, evening): first line dark blue, second line a quieter blue grey under a thin rule; the current page
  in bold; underlined only under the pointer.
- Rejected: wrapping at random; shorter words; a hidden menu.

## Decided on 2026-12-27 (the 6 words on paper, in two places)

Example: the house of Mary burns. The second paper, in a sealed envelope at her parents', saves her vault.

- Owner and beneficiary alike: one paper at hand, one in another home, **away from the file**. Words and file together
  open everything that this person can read.
- It matters for a beneficiary too: after the death of the owner, nobody can invite them again.
- Replaces "the words stay with the person" of the "Backup" decision below (I-07). The notary is still not put forward
  for the words.
- Rejected: a metal plate (too much for our users); a photo, a file or a password manager (the words end up next to the
  vault); splitting the words between two places (one lost place loses everything).

## Decided on 2026-12-27 (a "Good practices" page)

Example: Mary created her vault a month ago and wonders how to look after it. She has no precise question.

- A page like "Questions": a drawing, the two roles at the top, one folded advice per line. It grows over time.
- **No repetition:** an advice is written in full there only; the other pages say it in one line and link.
- Reached from the home page, the top menu and the "Questions" page. The question about categories moves there.
- In the top menu, "Questions" becomes "Q&A"; the page and the home button keep their words.
- **Every 6 months** everywhere, no longer "once a year".
- The buttons stay one above the other, as on every page.
- Rejected: everything in "Questions" (it would grow, and an advice is not a question one thinks of asking).

## Decided on 2026-12-27 ("only after my death": the text of the guide)

Added to the owner section of `guide/qa.md`, published. Method and limits: see "opening only after the death of
the owner" below.

- Three steps: invite, identify, add and save; do not send this file to the beneficiary, leave it with a notary on a USB
  key; tell the beneficiary to keep the 6 words and where the file is.
- **One more limit:** every copy saved after the addition opens with those words, so a newer file sent to another person
  could be passed on.

## Decided on 2026-12-27 ("in 20 years": the text of the guide)

Added to the owner section of `guide/qa.md`, published.

- The file: most likely a web browser, with no promise; the published format and the two decoders, for a developer.
- Then the real question, the 6 words: on paper, typed from that paper at each review every 6 months, and ask each
  beneficiary about theirs.
- **Optional advice:** keep the ZIP of the GitHub project next to the file. It holds the format and both decoders, and
  stays if GitHub or the links disappear. It holds no secret.
- Rejected: promising that the file will always open; a copy of the words at a notary (I-07); explaining the
  cryptography.

## Decided on 2026-12-27 ("I have a JSON file" in the guide)

Example: Mary exports her password manager, keeps the proposed format and gets a `.json` file. Kinlight refuses it.

- A question of the "Questions" page, owner section. It says first that Kinlight imports **CSV in UTF-8 only**, with a
  link to "Prepare your CSV file".
- In this order: export again as CSV; else convert with a spreadsheet on the computer (Excel, LibreOffice); else type
  the entries.
- **Never an online converter:** the passwords are in clear and the site may be a phishing trap. Delete the files and
  empty the trash afterwards.
- Text validated and added to `guide/qa.md`, published. Tried by the author on 2026-12-27 with a made up JSON file, from Excel to
  the import: no value was changed (leading zeros, `1E5`, accents, notes on two lines), but Excel is painful to use.
- Rejected: a conversion script (too technical, depends on each JSON); a step by step Power Query tutorial (long,
  different for each file, soon out of date).

## Decided on 2026-12-27 (online assistants)

- The "quick sheets" of the web site are named **online assistants**. Read "quick sheet" below as this.
- They are assistants that help the owner ask the right questions. Their first version is only web pages. With many
  users, two years from now for example, they could be connected to an AI: an idea, not a promise, and not written on
  the public page.
- The rules stay: nothing secret is typed on the site, and a beneficiary never needs it. An assistant with an AI would
  have to keep them.

## Decided on 2026-12-27 (the roadmap page)

- A page of the user guide, "What may come next" (`guide/roadmap.md`), linked from its home page: no promise, no date,
  **no version number**. No internal task and no "Not planned" list on it.
- `docs/open/ROADMAP.md` stays the reference; the page is updated by hand.

## Decided on 2026-12-27 (the order after `0.1.0`)

Rule: first what protects real data, then what helps a beneficiary, then what helps the owner.

- `0.2.0` new passphrase, `0.3.0` "Start here" and the colors, `0.4.0` who sees what, `0.5.0` richer entries and links
  between entries (merged: both answer "Will Bob really be able to sign in?"). Then, later: coverage table, search,
  other languages.
- The quick sheets of the web site have no version number.
- Rejected: "Start here" first (an entry titled "0 - Start here" helps meanwhile, nothing replaces a new passphrase).

## Decided on 2026-12-27 (the tasks left to place)

- **Before `0.1.0`:** check the trademark and the domain of the name, the legal warning about the account of a deceased
  person (guide and emergency sheet), where to keep the most recent file (guide).
- The independent review stays after `0.1.0`; the threat model before `1.0.0`; the emergency sheet for other countries
  later.
- The study of French or European "digital will" services is dropped: the competitive analysis covers part of it.
- The release to download gets its requirement in the specification (A-11).

## Decided on 2026-12-27 (the features left to place)

- **Not planned:** other entry types, attachments, a reminder by Kinlight, the graph of the access path (F-12), dated
  steps (F-24), sharing a passphrase among several people.
- **Update of the vault:** the guide insists that the owner books one hour in their calendar every 6 months to review it.
- Other languages: later. Passkeys, physical keys and hardware wallets: a quick sheet of the web site.
- "Account out of reach without the phone" is one of the warnings of the links between entries (`0.5.0`).
- The dependencies are copied into the repository with their licenses in `0.1.0` (L-06).
- **Backup:** the 6 words stay on paper, the original that the page asks to write. A copy of the file goes on a USB
  key or another medium, at a notary or with a relative, apart from the words. No copy of the passphrase at a notary
  is put forward (I-07). Rejected: the passphrase on a USB key (in clear, and a key stored for years can lose its data).

## Decided on 2026-12-27 (opening only after the death of the owner)

Example: Mary invites Bob as usual, saves the new file with his slot, and does not send it to him: she leaves it with a
notary. Before her death Bob has his words but no file that they open; the notary has the file but no passphrase.

- **Not a feature.** A file that works offline cannot know that its owner died, and a delay based on a date is defeated
  by changing the clock. It would take a third party or a server.
- The "Questions" page of the guide answers "Can my family open it only after my death?" with this method and its
  limits: replace the deposit after each important change, Bob cannot check it beforehand, a lost deposit loses
  everything (several deposits lower the risk), and it is no proof of death.
- Rejected: access after a delay or on a death certificate inside Kinlight.

## Decided on 2026-12-27 (the other ideas)

- **Full text search and filters:** kept, later.
- **Welcome message (E-06): not a feature.** The guided questions of the web site propose that the owner writes a
  personal message for each beneficiary: an entry that only this person sees.
- **Automatic lock after an idle time: in the beta**, to be in `0.1.0`. Unsaved changes must not be lost.
- **Access that needs two people: dropped.** Example: the daughter must validate with the spouse, and both parents die
  in the same accident; the daughter never gets in. To be reconsidered only if people ask.
- **Import from JSON or Markdown: dropped**, CSV only. The guide answers "I have another format, what do I do?".

## Decided on 2026-12-27 (no printout, "in 20 years" answered by the guide)

- **No printout of the secrets** (A-06, L-04): passwords in clear on paper and in the printer, soon out of date.
- **"How to open this vault" (L-03) is a question of the "Questions" page of the guide**, written during the beta,
  because everything needed to answer it exists today. The answer: the format is documented, decoders exist in two
  languages, ask a developer.
- The answer ends on the question that matters: **what do you do so that your passphrase is still there in 20 years?**
  The format can be read again later, a lost passphrase cannot be recovered.
- Rejected: a printable entry inside the vault; a printing screen.

## Decided on 2026-12-27 (the emergency procedure is the first quick sheet)

Example: Mary dies and her phone is destroyed. Bob opens the vault. The first red entry, "If something happens to me",
tells him not to cancel the mobile line, because codes sent by SMS would be lost.

- **It is an ordinary red entry**, written by the owner and placed first. No built-in text, no screen, no fourth color.
- A quick sheet of the web site gives the text to copy and explains why the phone comes first. The owner adapts it to
  their country, accounts and family.
- **This sheet is due for `0.1.0`**, when real data arrives, and is the model for the next ones. Its facts are checked
  before it is published: the spec marks some as not verified, and they are valid for France only.
- **Accepted:** an owner who writes nothing leaves their beneficiaries without this procedure.
- Rejected: a procedure built into Kinlight (always there, but frozen in the files already sent, tied to one country and
  to translate).

## Decided on 2026-12-27 (the vault keeps, the web site helps to think)

Example: Mary wonders what Bob would need if her phone is lost. A quick sheet on the web site asks the questions (who
is the carrier, where is the SIM PIN) and offers ready-made steps. She copies them into the "Procedure" and "Notes" of
an entry of her vault.

**Why**

- **Two jobs, two places.** Kinlight stores and protects what the owner wrote. Helping them decide what to write is
  writing and advice, not code.
- **Advice gets old.** A service changes its screens. A page of the site is corrected the same day, a vault file that
  was already sent never changes.
- **Kinlight stays small**, and the writing can start without waiting for a version.

**Rule**

- Templates (F-01 to F-05), standard procedures (F-23, B-04) and guided assistants (W-01 to W-06) become **quick
  sheets** on the web site, not features of Kinlight.
- The site is for **preparing**. Everything that matters is copied into the vault: a beneficiary **never needs the
  site** on the day it counts.
- Nothing secret is typed on the site.
- The 2FA fields and the warnings on what is missing stay in Kinlight (see "richer entries").

**Accepted:** the page cannot tell that a sheet was not followed; the completeness score (W-04) and the reminders
(W-03) of the assistants are dropped; the owner copies and pastes.

**Rejected:** templates and assistants inside the vault file (more code, and advice frozen in every file already sent).

**Emergency procedure (spec 4.8), same rule.** See the next section.

## Decided on 2026-12-27 (who sees what)

Example: Mary has 40 entries and checks that Bob sees the bank and Tom does not, without opening them one by one.

- The summary table and the preview "View as Bob" (V-07) stay planned.
- Rejected: opening the file with Bob's passphrase (Mary does not know it, by design).

## Decided on 2026-12-27 (dependencies between entries)

Example: the recovery codes of GitHub are in OneDrive, which needs the Microsoft account, which sends a code to Mary's
phone. If the phone is destroyed, the codes meant to replace it cannot be reached.

- The owner says which entries an entry needs (F-10), and the page warns about loops and dead ends (F-11).
- A step of a procedure can cite an entry, whose secret then shows in one click (F-20), in the same version: both link
  entries to each other.
- To settle when coded: a beneficiary may not be allowed to read the needed or cited entry.
- Rejected: writing it in "Notes" (free, but the page detects nothing).

## Decided on 2026-12-27 (richer entries)

Example: Mary enters the password of her bank. The bank also sends a code to her phone. Bob has the password, but
neither the phone nor a recovery code: he is locked out, and nothing told Mary.

- **One version for three things**, because together they answer "Will Bob really be able to sign in?": the 2FA and
  recovery code fields (B-03), a "device" entry with its unlock code (B-01), and warnings on what is missing (B-02,
  B-03).
- A warning never blocks a save.
- The procedure "Rebuild the phone" (B-04) goes with the standard procedures (F-23), which are quick sheets of the web site.
- Rejected: a text template in "Notes" (free, but the page cannot see what is missing, and the coverage table K-02
  would be impossible).

## Decided on 2026-12-27 (the owner may draw a new passphrase)

Example: a visitor sees the paper where Mary wrote her 6 words. Mary asks the page for 6 new ones, writes them down,
types them back, saves and sends the new file as usual.

**Why we allow it**

- **It is not choosing a passphrase.** The page draws 6 random words, as at the creation. Nobody ever types words of
  their own, so the rule "imposed on everyone" still holds and the new passphrase is as hard to guess as the first.
- **Ledger cannot, Kinlight can.** In a Ledger, every key and address is computed from the 24 words: new words mean a
  new, empty wallet. In Kinlight, the 6 words of the owner only open their own slot. They can change while the entries
  and the beneficiaries stay.
- **Without it**, Mary would have to create a new vault, type every entry again and invite everyone again.

**Rules**

- The beneficiaries keep their words. Nothing changes for them.
- The older files still open with the old words. The page says so, and Mary changes the passwords that matter.
- Only for an owner who has opened the vault: a lost passphrase is still lost for good.
- Rejected: no new draw, as with a Ledger (simpler to explain and one screen less, but too costly for Mary).

## Decided on 2026-12-27 (French in `0.1.0`)

- The screens exist in French from `0.1.0` (F-44), as the sample case for other languages. The passphrases and the
  control words stay in English. The command-line tool and the user guide stay in English.

## Decided on 2026-12-27 (priority of the entries)

Example: Bob must open Mary's phone before the bank, which sends a code to that phone.

- **One mark per entry, a color** (red, orange, green). It merges "Start here" (E-02, F-22) with the criticality (K-01),
  in `0.3.0`. The coverage table (K-02) comes later.
- Red comes first and means "deal with this first", green is the least critical. Red on top, as on a traffic light.
- Each group has a title in words: "Start here" (red), "Important" (orange), "Can wait" (green). The red ones are in
  the order chosen by the owner.
- Rejected: two marks, priority and color (almost the same question twice); colors without an order (sorted by title,
  "Bank" comes before "Mary's phone"); no color (less friendly).

## Decided on 2026-12-27 (wording of the guide)

- iPhone and iPad: say that Apple does not let them open such a file, without apologizing for it. Same tone in the
  guide and in the message of the file.
- Say to the owner that their vault is the invitation, and that only the new file opens for the person just added.

## Decided on 2026-12-26 (CSV import)

Full text, with examples, screens and rejected options: `docs/archive/csv_import.md`. Released in `v0.1.0-beta.2`.

- **Before `0.1.0`**, during the beta. F-45 goes from (C) to (M).
- "Import from a CSV file", next to "Add an entry", owner only. File, columns, preview, summary.
- UTF-8 only, separator detected. Columns guessed and correctable; home made files work, extra columns go to "Notes" if
  ticked. Only "Title" or "Web address" is required.
- **An import only adds.** A line is skipped only when everything it brings is already in an entry.
- A line that several entries hold gives the ticked people one of them only.
- **The preview is mandatory**, with "Cancel" until the end and no checkbox per line. One "Visible to" for the batch,
  which also applies to the entries already there.
- Above 999 entries, nothing is imported; a line too long, or without title and address, is left out and named.
- After the import: save, then delete the CSV file.
- Entries imported with nobody ticked block "Save" like any entry without a reader (V-03): kept so. Watch the beta
  testers.
- Texts added while coding the screens, kept: the warning when nobody is ticked, "N lines not imported." in the
  summary, "Who else can see the entries of this file?" and "Finish the import" when there is no new entry, the singular
  forms.
- Choices made while coding the engine, kept: `www.` stays in a title made from the address, a line break in a value
  is stored as when typed, both new lines with the same address and login are named.
- Automated tests for every rule, then from the feedback; never the real file of a user.

## Decided on 2026-12-26 (decoders)

Coded the same day.

- **One folder per language.** `test-vectors/v1/decode.mjs` moves to `test-vectors/v1/js/`. It is moved, not copied.
- **The sample is written in three places by the generator**, in one run: `v1/` (tests of Kinlight), `v1/js/` and
  `v1/rust/`. Each decoder folder is self-contained. Nothing is copied by hand.
- **The CI tests the decoders of the current format only.** When `v2` arrives, `v1/` is frozen and the CI moves to
  `v2`. That the application still opens old files is checked by its own tests (witness vault of `0.1.0`).
- **`cargo audit` also reads the `Cargo.lock` of the Rust decoder**: it opens real vaults with a real passphrase.
- **The Rust decoder is self-contained.** Someone who copies only `test-vectors/v1/rust/` can run it and check the
  sample vault. The folder holds its code, its Cargo files and its own copies of `family.vault.json`,
  `family.expected.json` and `bip39_english.txt`. Rejected: shared data read from the parent folders (the folder alone
  could not check anything); only the word list copied (the check of the sample would still need the parent folder).
  Accepted cost: the copies must stay identical to the originals.
- **HPKE is written by hand in the Rust decoder**, as in `decode.mjs`, following section 4 of `docs/FORMAT-v1.md`.
  Argon2id, AES-256-GCM, X25519, SHA-256 and HMAC come from established libraries. Rejected: the `hpke` crate (the
  one of the core, so a shared misuse would go unseen, and the steps would not show); other libraries than the core
  for every primitive (more dependencies, sometimes a C compiler). The rule "no homemade crypto" is about the product.
- **The Rust decoder hides the passphrase while it is typed** (`rpassword`, as `kinlight-cli`). Rejected: visible input
  as in `decode.mjs` (the 6 words would stay on screen). `decode.mjs` does not change.
- **`test-vectors/v1/rust/` and `test-vectors/v1/js/` each have a short README** that says how to run the decoder.
  `test-vectors/README.md` is updated to match.
- **A new format gets its own folder** (`test-vectors/v2/`), with its own samples and decoders.
- **The CI runs both decoders**, JavaScript and Rust.

## Decided on 2026-12-26 (Safari no longer blocks the beta)

Changes the criteria of the beta (2026-12-17). Example: no Mac is at hand, and everything else is ready.

- Safari on macOS is no longer a condition to enter the beta. It is a test of the beta (tests 1 and 2 of the
  roadmap), to pass before `0.1.0`. A tester on a Mac is told that Safari is not tried.
- The other criteria are met: the three tries with relatives succeeded without help (tests 10 to 12), remove and
  rename, Firefox, the user guide, the format ready to be frozen. Next: `v0.1.0-beta.1`.
- Rejected: waiting for a Mac (the beta would wait for a device).

## Decided on 2026-12-26 (how many beneficiaries)

The advice is "2 to 5" everywhere (was "3 to 5" in places): at least 2 people, and 5 are usually enough. The warning
above 10 does not change.

## Decided on 2026-12-26 (no field added before the freeze)

Example: Mary has 40 entries in `0.1.0`. "Start here", criticality, 2FA, other types of entries, dependencies,
attachments and access by two people all come later as added fields or blocks.

- The format gets no new field before `0.1.0`. Each one comes with its screen.
- At `0.1.0`, a witness vault (fake data) is kept and never changed again. A test checks that every later version
  opens it.
- Rejected: adding the likely fields now (designed without screens, kept for ever); turning the procedure into a
  list of steps now (code for a feature not designed yet).

## Decided on 2026-12-26 (independent review after `0.1.0`)

Example: after the release, a review finds a design flaw and the format becomes `kinlight-v2`.

- The independent review of the cryptography and of the page comes after `0.1.0` and does not block it. The author
  cannot pay for one: the risk is accepted. This closes the question of spec S-09. It stays a criterion of `1.0.0`.
- A new version of Kinlight would be published and the owners would update their vault. Limits, known:
  - Nobody is told: the file never calls the network. The owner learns it by "Is there a newer version of
    Kinlight?", under the first screen, when online. The same holds for a bug of the engine.
  - Copies made before keep the flaw. They have to be deleted, and a stolen copy is out of reach.
  - If the new version changes how the 6 words become a key, the owner has to invite everybody again.

## Decided on 2026-12-26 (the core of the format is frozen at `0.1.0`)

Example: Mary creates her vault with `0.1.0`. Fifteen years later Bob has this file, his 6 words and
`docs/FORMAT-v1.md`: that must be enough to write a reader.

- At `0.1.0`, the algorithms, the structure of the container, the word list, the invitation code and the control
  words are frozen under the name `kinlight-v1`. Changing one of them gives a new name, `kinlight-v2`.
- Every later version of Kinlight keeps reading `kinlight-v1`.
- The strength of Argon2id is not frozen: it is written in each file. A later version may create stronger vaults; an
  existing vault keeps its own, because changing it would mean inviting everybody again.
- Rejected: freezing only "newer versions read older files" (a reader written from the documentation would break);
  several algorithms to choose from (unused code, a forger could impose the weakest); protection against quantum
  computers now (an invitation code of about 2,000 characters instead of 64).

## Decided on 2026-12-26 (no retype button on the guest screen)

Closes the question of 2026-12-17. Example: Bob types one wrong word that is also in the word list, so Mary sees
other control words. Mary's screen "The words are different" tells what to ask: check the 6 words on paper, press
"Prove my identity", type them again, compare once more.

- The current screens are kept: they work well.
- Rejected: the advice back on Bob's screen (more to read for everybody, for a rare case).

## Decided on 2026-12-26 (adding fields after the freeze)

Confirms points 8 and 9 of "update a vault to a newer page" (2026-12-22). Example: Mary creates her vault with
`0.1.0`; `0.4.0` later adds a criticality to each entry.

- The freeze of the format does not forbid to add a field. The newer page reads the older vault without loss, the
  criticality is just empty. No field is ever removed.
- The format revision grows with each added field. An older page refuses to update a vault of a higher revision,
  because it would drop the field without saying so.

## Decided on 2026-12-24 (size of Notes and Procedure)

Example: Mary pastes by mistake the terms of her bank, 1 million characters, into "Notes". Without a limit, adding the
entry and editing it again each take about 20 seconds on a slow phone.

**Rule** (done, `v0.1.0-alpha.14`):

- "Notes" holds at most **10,000 characters**, and "Procedure" at most **10,000** too. A line break counts as one.
- Each limit has **its own named constant**, even while the two values are equal. Example: Procedure may later go down
  to 2,000 while Notes stays at 10,000, by changing one line.
- **The same for every limit that we set** (as `MAX_BENEFICIARIES` already does): one named constant, in one place,
  in `kinlight-core`. The page gets the value from the engine and never writes the number again, in code or in a text.
- Above the limit, the entry is refused with a message that gives the count and the limit. The text is never cut. The
  count shows only when the text gets close to the limit.
- The limit applies when an entry is written, not when a vault is read. It is not part of the format `kinlight-v1`: it
  can change later. After a lower limit, a longer text stays readable, and must be shortened the next time its entry is
  changed. One exception, older than this decision: the reader also refuses more than 999 beneficiaries.
- The limits are in `crates/kinlight-core/src/limits.rs`. The count shows from 90% of a limit.

Measured on 2026-12-24, in headless Chromium on a PC with the processor slowed down 4 times (not a real phone), with
the same number of characters in both fields and lines of 80 characters:

| Characters per field | Add the entry | Open it again and type |
|---|---|---|
| 10,000 | 0.1 s | 0.1 s |
| 100,000 | 0.5 s | 0.5 s |
| 1,000,000 | 19 s | 24 s |

With lines of 10 characters, 100,000 characters per field already take 12 s and 14 s.

**Rejected:**

- No limit: one accidental paste makes an entry painful to change.
- Cutting the text at the limit (`maxlength`): the end of a procedure disappears without a word.
- 100,000 characters: far more than needed, and slow with short lines.
- One constant for both fields: lowering one would need a code change in several places.

## Decided on 2026-12-24 (size of the other fields)

Example: Mary pastes the text of a long e-mail into "Title". The list of the entries can no longer be read.

**Rule** (done, `v0.1.0-alpha.14`), in characters:

| Field | Limit | Why |
|---|---|---|
| Title | 200 | a few lines on a phone |
| Web address | 2,000 | some sign-in addresses are very long |
| Login | 200 | an e-mail address fits easily |
| Password | 1,000 | room for a recovery phrase |
| First name, last name | 100 each | owner and beneficiaries |

Everything else is as for "Notes" and "Procedure" (see above): one named constant per limit in `kinlight-core`, so
that each one can change alone (the first name and the last name have their own too), the page gets the values from
the engine, a text is refused and never cut, and the limit applies when a text is written, not when a vault is read.

**Rejected:**

- No limit on these fields: the same accident remains possible.
- 10,000 everywhere: it does not protect the display of a title or of a name.

## Decided on 2026-12-24 (number of entries: 999)

Example: one day Mary imports 600 passwords from her browser. A faulty import could create 50,000.

**Rule** (done, `v0.1.0-alpha.14`): a vault holds at most **999 entries** (`MAX_ENTRIES`), as for the
beneficiaries. "Add an entry" then says so and opens nothing. Reading a vault refuses nothing, and there is no warning
before the limit.

Measured as above, with entries of about 1,000 characters and no beneficiary:

| Entries | File | Save | Open | Add an entry |
|---|---|---|---|---|
| 100 | 1.4 MB | 0.4 s | 0.8 s | 0.2 s |
| 300 | 2.0 MB | 0.5 s | 0.8 s | 0.2 s |
| 1,000 | 4.1 MB | 1.1 s | 1.2 s | 0.4 s |

**Rejected:**

- No limit: nothing then prevents a file too large to send or to update.
- 200 or 300: too tight for an import of passwords.
- 5,000: not measured, and nobody needs it.

## Decided on 2026-12-24 (a very large file cannot be updated: accepted)

Example: Mary has 999 entries and 999 beneficiaries, and ticks everything for everybody. A year later a new version of
Kinlight is out and she uses "Update a vault": the page refuses to read her old file, which is too large.

Why it is so large: each person has in the file their own box of keys (the slot), with one key per entry that they may
read.

| Beneficiaries who see the 999 entries | Keys in the file | Room taken by the keys, about |
|---|---|---|
| 5 | 5,000 | 0.5 MB |
| 999 | 1,000,000 | 90 MB |

The entries come on top (from 4 MB to about 30 MB when they are full). The file then probably passes 100 MiB, above
which the update refuses to read it. These are calculations, not measured. The file still opens with its own page: only
the move to a newer version is blocked.

**Rule:** accepted, nothing changes. 3 to 5 beneficiaries are advised, and a file of this size does not go by e-mail
anyway.

**Rejected:** raising the 100 MiB (one line, `MAX_FILE_BYTES` in `web/app.js`, if it is ever needed).

## Decided on 2026-12-24 (name: Kinlight)

Example: a beneficiary reads "Kinlight" in the file, in the guide and in the address of the guide, and it will stay so.

**Rule:** the product is named **Kinlight**, written with one capital letter. The address of the user guide written in
the vault file, `40tude.github.io/kinlight/`, is final. The trademark and the domain are still to check.

**Rejected:** Sillage, KinVault and Heirloom. A LinkedIn poll of 22 votes did not settle it
(`docs/archive/product_naming.md`).

## Decided on 2026-12-24 (bottom of the first screen: the vault and the program)

Example: under the first screen of `v0.1.0-alpha.13`, five lines mix the vault and Kinlight: the guide link sits between
the name of the owner and the file version, and the newer version link is under both versions.

**Rule** (done, `v0.1.0-alpha.14`):

- On the left, the vault: test notice, name of the owner, file version.
- On the right, the program: "How to use Kinlight", program version, "Is there a newer version of Kinlight?".
- On a narrow screen, the program goes under the vault, aligned on the left.

This replaces "just under the line of the versions" of the text of the link (same day).

**Rejected:**

- The five lines in one column: the vault and the program are mixed.
- Two columns on a phone too: they do not fit in 360 px.

## Decided on 2026-12-24 (icon: images written in the file are allowed)

Example: Mary opens her vault. The icon is written in the file, but Chromium and Firefox refuse it, because the page
forbids every load (checked on 2026-12-24).

**Rule** (done, `v0.1.0-alpha.13`):

- The security policy of the page also allows `img-src data:`, images written in the file itself.
- Every network access stays forbidden: nothing can be loaded or sent.

**Rejected:**

- No change: no icon on the vault file, only on the guide.
- An image file next to the vault: a vault is one file.
- Also allowing images from the internet: a way to send secrets out.

## Decided on 2026-12-24 (icon: the same everywhere)

Example: Mary reads the user guide in one tab and fills in her vault in another.

**Rule** (done, `v0.1.0-alpha.13`):

- The same icon on the vault file, the creator file and the online user guide.
- A file already sent does not change: it gets the icon when the owner updates the vault to a newer page.

**Rejected:**

- The vault and creator files only: less work, but the guide does not look like Kinlight in the tabs.
- Another color for the creator file: a second drawing to explain, and the titles of the tabs can tell them apart.

## Decided on 2026-12-24 (icon: the drawing)

Example: Mary has 12 tabs open and looks for her vault. The tab shows little more than the icon, 16 px wide.

**Rule** (done, `v0.1.0-alpha.13`):

- The icon of Kinlight is a keyhole full of light, which also reads as a person: yellow (`#f5c842`) on a night blue
  (`#183b56`) rounded square, two colors of the drawings of the user guide.
- The drawing:

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect width="64" height="64" rx="14" fill="#183b56"/>
  <path d="M24 35A16 16 0 1 1 40 35L48 59H16Z" fill="#f5c842"/>
</svg>
```

**Rejected:**

- The vault file with a padlock, as in the guide: the closest link with the guide, but blurred at 16 px.
- A house with a lit door: warm, but reads as "home page" and says nothing about the secret.
- A letter "K": the product name is not final.

## Decided on 2026-12-24 (newer version: the text of the link and of the web page)

Example: Bob sees "File version: 20261224_1500" and, next to it, "Check for a newer version". He thinks that the link
tells whether his vault is the latest one. No web page can know that.

**Rule** (done, `v0.1.0-alpha.13`):

- The link reads **"Is there a newer version of Kinlight?"**, just under the line of the versions, on the screens that
  show it. Everybody sees it: before the passphrase, the file does not know who reads it.
- The web page says, in plain words:
  - this is about the program, not the content of your vault: "Kinlight is the program. Your vault is what you put in
    it.";
  - a beneficiary has nothing to do, and asks the owner if they have a question;
  - an owner compares the numbers, downloads, then uses "Update a vault I already have";
  - Kinlight never sends an update.

**Rejected:**

- "Check for a newer version": read as the version of the vault.
- The word "Kinlight Engine" for the program: not a plain word, it suggests a part to replace by itself, it is a third
  word next to "vault" and "file", and `engine.js` already names something else in the code.
- A link shown to the owner only, after opening: the roadmap asks for the first screen, and a vault that no longer
  opens would not show it.
- Only an answer in the Questions page, without a link of its own: the person has to search.

## Decided on 2026-12-24 (newer version: the address carries the program version)

Example: Mary clicks and is asked to compare her number with the latest one. Later, a serious flaw is found in one
version: the web page must be able to warn the people who run it.

**Rule** (done, `v0.1.0-alpha.13`):

- The address is `https://40tude.github.io/kinlight/version/?v=<program version>`, such as `?v=0.1.0-alpha.12`.
- The web page shows that number. It does not claim "up to date".
- Nothing else is sent: no name, no vault version, no content.

It had to be decided now: a file already sent cannot add the number later.

**Rejected:**

- No number: the web page could never adapt to the version of the person.
- The web page answers "up to date" or "new version": the latest number to keep at each release, and a forgotten update
  would mislead.
- Also sending the vault version or the name of the owner: useless here, and private.

## Decided on 2026-12-24 (newer version: the link leads to a page of the guide)

Example: in 3 years Mary clicks the link of her old file. The address written in the file never changes, but what she
finds there may need to change.

**Rule** (done, `v0.1.0-alpha.13`):

- The link leads to a page of the guide, `https://40tude.github.io/kinlight/version/`.
- That page says in plain words, not technical ones, what to do, and links to
  `https://github.com/40tude/kinlight/releases/latest`. It holds no version number, so a release changes nothing in it.

**Limit.** If the repository is renamed, GitHub redirects `github.com` links but not the `github.io` site. The link to
the guide has the same limit: settle the names before `0.1.0`.

**Rejected:**

- A direct link to `releases/latest`: no page to write and it survives a rename, but the file is then bound to that
  GitHub page for good, and there is no room to explain what to do.
- A page that shows the latest number: to update at each release, and a forgotten update would say "up to date" wrongly.

## Decided on 2026-12-24 (newer version: a link, no check by the file)

Example: Mary creates her vault with `v0.1.0-alpha.12`. Six months later a bug is fixed. Her file cannot know it, and she
does not think of looking on GitHub.

**Rule** (done, `v0.1.0-alpha.13`):

- The first screen shows a link, next to the program version, to know whether there is a newer version.
- The file contacts nothing by itself: the person clicks, and the browser opens a web page. The page keeps forbidding
  every network request.

**Limit.** The link warns nobody: who does not click knows nothing.

**Rejected:**

- A check at each opening: the page would need the network, GitHub would see the IP address at each opening, and a flaw
  in the page would have a way out to send secrets.
- A "Check" button with the answer shown in the file: same network access, same risk.
- Only a sentence in the user guide: no code, but nobody reads it at the right time.

## Decided on 2026-12-24 (who builds the release)

Example: the author changes a line of `web/app.js` to try an idea, without committing it. An hour later, they build
`kinlight_creator.html` on their PC and attach it to a release. People download a file that matches no commit, and
nobody can see it.

**Rule** (done, first release `v0.1.0-alpha.12`):

1. The author pushes a tag `v*`. A tag means that this version matters.
2. A new workflow, `release.yml`, builds `kinlight_creator.html` from the tagged commit (`--locked`), computes the
   checksum and checks that the tag matches the version in `Cargo.toml`.
3. It creates the release as a **draft**, that only the author sees.
4. The author downloads the file, tries it, then presses "Publish". The file tried is exactly the file that people get.

Each tag has its own release. A new one does not replace the older ones.

**Why the CI and not the author's PC.** The file is built from a clean copy of one commit, and the build log is public.
Nothing left on the PC can slip into the file, and there is no build command to remember.

**Why a draft.** A tag can be pushed while the built file does not work. With a draft, the author opens it before
anybody else. The price is one click.

**The write permission, `contents: write`.** To run a workflow, GitHub starts a machine of its own and gives it a
temporary key to the repository, destroyed at the end. With `contents: read`, the machine can only read the code. With
`contents: write`, it can also change things: create a release, but also change the code or the tags. Creating a
release needs the second key, and GitHub has no key for releases only. So:

- `release.yml` is the only workflow with `contents: write`. It is an exception to "read-only token in every
  workflow" (2026-12-22, "CI").
- It runs on a tag push only, never on a pull request, so a stranger cannot start it.
- It uses the official GitHub actions and the `gh` command only.

**Limit.** This does not protect against somebody who takes over the GitHub account: they can replace the file,
whatever the method. No method considered here protects against that.

**Rejected:**

- Building by hand on the author's PC: no write permission to give, but the example above stays possible.
- Publishing at once, without a draft: simpler, but a stranger can download a broken file before the author notices.
- Building on both and comparing the checksums: the two files are not expected to be identical (the Rust version is
  not pinned; not tested).

## Decided on 2026-12-24 (checksum of the release)

A checksum is a fingerprint of 64 characters computed from the content of a file. If one byte changes, the checksum
changes.

Example: Paul gets `kinlight_creator.html` from a friend, on a USB stick. Is it the file of the author? He computes its
checksum and compares it with the one of the release:

```powershell
Get-FileHash .\kinlight_creator.html
```

**Rule** (done, first release `v0.1.0-alpha.12`):

- **SHA-256**, the default of `Get-FileHash`.
- `release.yml` writes it at the end of the release text. GitHub also shows one next to the file.
- The release text gives the command to check it on Windows, macOS and Linux, none for phones.
- The user guide asks nobody to verify it. It only says to download from the official page.

**Why.** Spec S-15 asks for one official download place with a checksum. It costs a few lines in the workflow and asks
nothing from the people who download.

**Limits.** Almost nobody will check: only somebody technical, or the author. Android has no tool for it built in. It
applies to the creator file as downloaded, not to a vault saved later, whose content is different. Somebody who can
replace the file on GitHub can also replace the checksum.

**Rejected:**

- A `.sha256` file next to the download: a second file that people can click by mistake.
- Only what GitHub shows next to the file: no work, but the checksum is then not part of our release, and its display
  does not depend on us.
- Signing the file: stronger, but a secret key to keep for years.

## Decided on 2026-12-24 (how to report a problem)

Example: Paule downloads the file, opens it on a phone and is stuck on a screen. She has no GitHub account and does not
know what an "issue" is. With no simple way to say it, she gives up and the author never knows.

**Rule** (done; the address is `kinlight.help@gmail.com`):

- **Two ways: an e-mail** to an address for Kinlight only, for everybody, **and GitHub Issues** for people who have an
  account.
- Both are in the release text and in the user guide, with the same warning: **never send your vault or your 6 words**,
  and take care with screenshots. An issue is public.
- We ask for little: what the person was doing, what they saw, their device, and the version under the first screen.

**Why.** Most people have no GitHub account. The address is written in the release and the guide, not in the Kinlight
file, so it can be changed later, for example if it gets too much spam.

**To do before relying on it:** the author tries both ways (e-mail tried on 2026-12-24). If one does not work well, look for something else.

**Rejected:**

- GitHub only: Paule cannot report anything.
- A Google or Microsoft form: no address shown, but one more third party that keeps the answers.
- A send button in Kinlight: the page does not use the network, and it is one more screen to write and test.

## Decided on 2026-12-24 (what people see of a release)

Example: Paule follows the guide, which says "Open `kinlight_creator.html`" and never says where to find it. On GitHub
she sees three files: the right one, plus "Source code (zip)" and "Source code (tar.gz)", which GitHub always adds. She
clicks on the zip and gets code.

**Rule** (done, `v0.1.0-alpha.12`):

1. **The release text** is short:

   ```text
   Test version. Do not store real passwords.

   To try Kinlight, download kinlight_creator.html below and open it on a computer (best)
   or an Android phone (Chrome or Edge). Ignore the "Source code" files.

   User guide: https://40tude.github.io/kinlight/

   Something does not work? Write to <address>, or open an issue on GitHub (public).
   Say what you were doing, what you saw, your device, and the version shown under the first screen.
   Never send your vault or your 6 words. Check your screenshots before sending them.

   SHA-256: <checksum>
   ```

2. **In the user guide:** a link "Download Kinlight" on the owner page, just before "Open `kinlight_creator.html`", and
   an entry "Something does not work" in the questions.
3. **The link** is `https://github.com/40tude/kinlight/releases/latest`, which always leads to the last published
   release.
4. So **alphas and betas are not marked "Pre-release"** on GitHub, because this link skips them. "Test version" stays in
   the release text and in the file.

The link in the guide is pushed only after the first release exists. Until then it leads to nothing.

**Why.** One address that never changes, and the person reads the warning and how to report a problem before they
download. The same address could later serve to know whether there is a newer version, which is not decided.

**Rejected:**

- Marking "Pre-release": more exact for GitHub, but people would have to choose in the list of all releases.
- A link that downloads the file at once: one click less, but nobody sees the warning nor how to report a problem.
- A link to one precise version in the guide: to change at every tag.

## Decided on 2026-12-24 (first release on a new tag, `v0.1.0-alpha.12`)

Example: once `release.yml` exists, the author wants to publish `v0.1.0-alpha.11`. Nothing happens: GitHub runs the
workflow as it is **in the tagged commit**, and the commit of `alpha.11` does not hold it.

**Rule:**

- The first release is a **new tag, `v0.1.0-alpha.12`**, set once the workflow is written and the CI is green.
- It stays an **alpha**: the criteria of the beta (2026-12-17) are not met, for example Safari is not tested and the
  format is not ready to be frozen.
- `alpha.11` stays a plain tag, without a release.
- Each later tag gives a draft release. The author publishes only the ones they want.

**Rejected:**

- A release on `alpha.11`: it needs a second trigger by hand in the workflow, or a build on the author's PC.
- Moving the `alpha.11` tag: one name would mean two contents.
- `v0.1.0-beta.1`: it would claim a maturity that our own criteria do not give yet.

## Decided on 2026-12-24 (an illustrated guide)

Example: somebody who has never heard of Kinlight opens the guide and meets a diagram of who sends which code. They
wanted to know what it is and what it is for.

- **The guide says what and why before how**, takes the reader by the hand, with much drawing and little text.
- **One step: a big number, a drawing, one short sentence.** A screenshot only when a button must be found.
- Colors: deep blue, yellow, warm white, green for success.
- Drawings are original, made by a script (`docs/assets/guide_art.mjs`). Styles seen elsewhere are ideas only.
- Home page: a family drawing, three drawn steps, then Owner, Beneficiary and Questions. The technical diagram of
  2026-12-23 is removed.
- One page at a time, the home page first, on the branch `docs/illustrated-guide`.
- Screenshots mix computer and phone. The owner page says that a computer is best and that an Android phone works.
- The owner page starts small: a practice vault with one made-up entry, one invitation, then "What's next" (delete it,
  add real entries and people, send the new file). A new drawing opens the page.
- The beneficiary page follows the same style: "Need it today?" first, then reassurance and five drawn steps, computer
  and phone screens. On paper the drawings are hidden.
- The Questions page: two tiles, Owner and Beneficiary, and folded answers.
- The Questions page explains the Shortcuts detour for iPhone and iPad, to read only; the owner page links to it. This
  replaces "not for users" of 2026-12-20. iPhone and iPad stay unsupported.
- Rejected: a progress bar and previous and next buttons (more clicks and code); 8 to 10 pages.

## Decided on 2026-12-23 (the address written in the vault file)

**One site, two addresses:**

- `https://www.40tude.fr/kinlight/`: the domain of the author;
- `https://40tude.github.io/kinlight/`: the address given by GitHub. Today it forwards to the first one, as mail is
  forwarded to a new home.

**The only question is which one is written in the vault file.** Once a file is sent, it cannot be changed.

Example: in 5 years the author stops paying for `40tude.fr` and removes it from the GitHub settings. A beneficiary
opens their old vault and clicks the link.

| Written in the file | What the beneficiary sees |
|---|---|
| `www.40tude.fr/kinlight/` | an error, or the site of somebody else |
| `40tude.github.io/kinlight/` | the guide |

- **The file holds `https://40tude.github.io/kinlight/`.** Nothing changes today: the reader arrives on
  `www.40tude.fr`. The day the domain disappears, the link still works.
- Still true only while the GitHub account and the repository keep their names: settle them before `0.1.0`, with the
  product name.
- Rejected: `www.40tude.fr/kinlight/`, a nicer address that dies with the domain.

## Decided on 2026-12-23 (Q&A: never call a number you did not already have)

Example: the owner receives a message in the name of Bob, with a code and the number of a hotel. The voice that answers
is made by an AI.

Text for `guide/qa.md`:

> **Can I call them at their hotel to compare the control words?**
> **NO. Absolutely not.** Call only a number you already had, such as their mobile phone.
> In the whole chain, the weakest link is not the encryption. It is the human being.
>
> Example: you receive a message: "It's Bob. My phone is broken, call me at my hotel, here is the number. And here is
> my code." You call. You hear the voice of Bob, friendly and in a hurry. It is not Bob: an AI copies their voice. The
> 4 words match, because they are the words of the code of the thief. You have just given a stranger everything you
> chose for Bob.
>
> **The safest way: do it together, in the same room**, and press "We are in the same room". Look away while they write
> down their 6 words.
> You cannot reach them and cannot meet? Wait. Nothing is lost.

- The tone is strict on purpose: no "better not".
- Rejected: allowing the hotel when the owner recognizes the voice (it asks the owner to judge the risk, and a voice can
  be copied).

## Decided on 2026-12-23 (Q&A: no categories for the entries)

Example: an owner has 60 entries and wants one beneficiary to see all the bank ones.

Text for `guide/qa.md`:

> **There are no categories. How do I sort my entries?**
> Kinlight has no categories, by design: no list of categories suits everybody. Your titles make your own.
> Start each title with the same word: first the family, then the name.
> - Bank - Main account
> - Bank - Savings
> - Health - Insurance
>
> Entries are sorted by title, so a family stays together.
> To let a person see a whole family, edit this person, type "Bank" in "Search a title", then press "Tick all". The
> button ticks only the entries found.

- The answer says that the lack of categories is a choice.
- Rejected: real categories (decided on 2026-12-18, no list on which everybody agrees); promising them for later.

## Decided on 2026-12-23 (Q&A: a beneficiary who lost the file)

Example: the owner has died and a beneficiary only has their 6 words. A copy of another beneficiary opens with them,
if it was saved after they were added.

Texts for `guide/qa.md`:

> **I lost the file, but I still have my 6 words. What can I do?**
> Look for it first: your messages, your downloads, a USB stick. Its name starts with `kinlight_vault_`, then the name
> of the owner.
> If the owner is alive, ask them to send you their latest file. Your 6 words open it. You do not need a new invitation.

> **I lost the file, and the owner has died. What can I do?**
> Your 6 words open any copy that was saved after the owner added you.
> - Ask the family and close friends of the owner. Their file is the same as yours: your 6 words open it.
> - Look for a USB stick or a printed note among the things of the owner, and ask the notary.
> - If you find several files, take the one with the latest date in its name.
>
> Ask for the file only. Never give your 6 words to anybody.
> If no copy exists, the content is lost. Nobody can rebuild it, not even Kinlight.

- `owner.md` advises: "Tell the people you trust who else has your file." The beneficiaries then know each other.
- Rejected: advising to search the mail or the accounts of the dead person (a legal question, still open in the
  roadmap, "To place"); keeping the list of who has a copy to the owner alone.

## Decided on 2026-12-23 (plan of the preliminary user guide)

Example: years after their invitation, a beneficiary takes out the printed sheet, in shock. They must find what to do in
the first three lines.

```text
index.md         How to use Kinlight, test notice, "I own this vault", "Someone sent me this file", diagram
beneficiary.md   A. The day you need it (first line: "First time? Go to B.")
                 B. The first time: invitation code, 6 words on paper, 4 control words, new file, delete the old one
                 C. If something goes wrong
owner.md         Before you start, create, entries, add a beneficiary, save, over time,
                 If something goes wrong, What Kinlight cannot do
qa.md            Two sections: Owner, Beneficiary
```

- **The beneficiary page starts with the day it is needed**, not with the invitation.
- **A Q&A page from the start**, with the two sections, even if empty.
- The beneficiary page aims at one printed sheet with its 4 images. If it cannot be read, come back to two pages.
- Rejected: the chronological order (the whole procedure to read on the worst day); no Q&A page, the "If something goes
  wrong" parts standing in for it.

## Decided on 2026-12-23 (images of the user guide)

Example: a button is renamed in the next version. The guide still shows the old one, and a beneficiary looks for it on
their screen.

- **A script takes the screenshots again with one command**, with the browser tool of the page tests (Playwright),
  phone size, sample data. Each image has a caption with the Kinlight version.
- **No image shows the 6 words.** The script replaces them with `WORD-WORD-WORD-WORD-WORD-WORD`.
- Two folders: `guide/images/auto/` (written by the script, never edited by hand) and `guide/images/manual/` (what the
  script cannot photograph). A Jekyll include, `shot.html`, shows an image with its version.
- One new, very simple diagram on the home page, who sends what to whom. It would also answer issue #2.
- Rejected: screenshots by hand (forgotten, of different sizes); diagrams only (the reader does not recognize their
  screen); one image per screen (too long).

## Decided on 2026-12-23 (one link to the guide, under the first screen)

Example: Bob receives the file of Mary by mail. Mary explained nothing and did not send a link. Only the file arrived.

- **One link, "How to use Kinlight", under the first screen only.** It leads to the home of the site, which offers
  "I own this vault" and "Someone sent me this file". The page of the beneficiary fits on one printed sheet.
- The vault still opens offline: the network is used only when somebody clicks.
- To code, with a new text in `web/strings.en-US.json`.
- A file keeps its address for good. Acceptable during the beta (fake data). The product name and a final address must
  be chosen before `0.1.0`.
- Rejected: a link on each screen (more to read, more frozen links); the guide inside the file (its mistakes would stay
  in every copy, and the images would make the file bigger); the owner sends the link (they will forget).

## Decided on 2026-12-23 (the user guide is a Jekyll site)

Example: a beneficiary looks for help on their phone. A Markdown file read on github.com shows them folders, code and
"Fork" buttons, and they close it.

- **The guide is a small website built by Jekyll and published by GitHub Pages**, written in Markdown in this
  repository, in its own folder `guide/`, apart from the developer documents. A Q&A and other pages may come later.
- The words of the interface are copied by hand from `web/strings.en-US.json` and checked before each publication.
- Rejected: Markdown read on github.com; HTML written by hand; a generator of our own in `xtask`, which would check the
  words but is one more tool to write and maintain.

## Decided on 2026-12-23 (a preliminary user guide before the beta)

Example: a friend of a friend creates a vault, adds their sister, saves, then sends her the old file. She types her 6
words and reads "Wrong passphrase". Nobody is there to help.

- **No beta without a preliminary user guide:** one page for the owner, one for the beneficiary, limited to the main
  path and the known traps. The complete guide stays for `0.1.0`. This makes "the user guide exists" (2026-12-17) precise.
- **It has images, because people do not read.** Each image is tagged with the Kinlight version it was taken from.
- **Minimal first, built to grow:** what is set up now is enriched later, not replaced.
- Rejected: a beta without a guide; the complete guide before the beta (rewritten each time a screen moves); text only.

## Decided on 2026-12-23 (Android: Chrome or Edge)

Example: Bob has only Firefox on his phone. He receives the file of Mary and does not see Firefox in "Open with". He may
pick "HTML Viewer" or "Docs", which do not run the page.

- **On Android, Kinlight opens with Chrome or Edge. Firefox for Android is not supported.** It does not offer to open a
  local file (tried on 2026-12-23). Firefox on a computer is supported.
- For the user guide. Nothing to code: `app.no_script` already says to open the file in a web browser.
- Rejected: another file manager that hands the file to Firefox (an app to install); hosting the page (no server).

## Decided on 2026-12-23 (save the file again)

Example: Mary adds Bob and presses "Save", but her phone downloads nothing. She presses "Save" again: she gets a file,
and the message no longer says to send it to Bob.

- **"Save the file again" under the message of a save**, also after the update of a vault. It downloads the same file,
  with the same name, and the message stays. The end of the creation already had this button.
- Rejected: counting on "Save" (the list of the people to send the file to disappears); dropping the line of the
  roadmap (the need is real if a download fails).
- No need to see a download fail on a phone first: the button is cheap.

## Decided on 2026-12-23 (a beneficiary writes nothing: no ticks, no notes)

Example: Bob follows the procedure of the bank. Three days later, Mary sends a new file where step 2 has changed.

- **No ticking of the steps (spec F-21): not planned.** A procedure is a text of the owner, shown as a numbered list.
- **No private note of a beneficiary (spec F-30, F-31): not planned.** The "Procedure" and "Notes" fields of an entry
  stay: the owner writes there what to do and what to know.
- Why: a beneficiary cannot write in the vault. Anything kept elsewhere is lost, or no longer matches, when the owner
  sends a new file. Asking a beneficiary to export and reload it at each new file is too much.
- This replaces "tickable procedures before the beta" (2026-12-22) and removes that criterion of the beta.
- Rejected: ticks or notes that last until the page is closed (they look as if they were kept); the storage of the
  browser (unreliable for a local file, lost with another device); a file to export and reload; a button that prints the
  steps with empty boxes (the paper can hold secrets and goes out of date); only postponing them after `0.1.0` (a later
  version would meet the same problem).

## Decided on 2026-12-23 (who calls to compare the control words)

Example: a hacker sends Mary their own invitation code in the name of Bob, then calls her. The 4 control words match.

- **The owner makes the call, at a number that they had before the invitation**, never one given in the message.
- Written in `docs/DEVELOPERS.md`, "Who calls whom" (with the table of attacks) and in `docs/WHY_TRUST.md`, "Use it
  with care". The reasons for each algorithm are added to `docs/DEVELOPERS.md`.
- The source, `docs/archive/back_to_crypto.md`, is translated, shortened and archived.
- Rejected: a new document with the whole translation, it would double `docs/DEVELOPERS.md`; archiving it without
  taking anything over, the rule would be lost.
- **The screen says it**: `person.compare_intro` starts with "Call the person yourself, at a number you already had".
  Spec 4.10 (step 4) and I-04 say the same. Rejected: a warning box, more to read; a box to tick, ticked without
  thinking.

## Decided on 2026-12-23 (use it with care)

Example: after a divorce, Mary removes her former partner, whose old copy still opens.

- **The advice on how to use a vault is written now**, without waiting for the guide: `docs/WHY_TRUST.md`, "Use it with
  care". **3 to 5 beneficiaries** is usually enough (was "about 5" in the backlog). The warning above 10 does not change.
- Rejected: waiting for the user guide.

## Decided on 2026-12-22 (guiding principles: a separate document)

Example: somebody proposes to send the file through a small server, and the answer should take one line.

- **The guiding principles have their own document**, `docs/PRINCIPLES.md`, linked from `README.md`,
  `docs/DEVELOPERS.md` and `CLAUDE.md`.
- **Seven principles** (validated on 2026-12-23): one file; built for decades, assuming that a browser still opens an
  HTML file with JavaScript; no homemade cryptography; made for the worst day; the owner decides; the page does not
  spread secrets; be honest about the limits.
- Rejected: a section of `docs/DEVELOPERS.md`, of the specification, of `CLAUDE.md` or of `README.md`, and "Warn rather
  than block" as a principle, it is a way of guiding the owner, case by case.

## Decided on 2026-12-22 (tests of the page: end to end)

Details: `docs/archive/page_tests.md` (#6). Example: "Edit" on a beneficiary did nothing from 5 entries, and no test ran
the page.

- **The page is tested end to end only:** a real browser on the file built by `xtask`, unchanged.
- Rejected: JavaScript unit tests (`app.js` would have to be split, so the delivered page would change), a simulated page
  such as jsdom (its Worker and network policy are not those of a browser), and screenshot comparison (too many
  failures for nothing).
- **The tool that drives the browser is Playwright** (Microsoft). The beta criteria need Firefox and Safari, and it
  waits by itself for what appears, such as the entries after the passphrase.
- Rejected: Puppeteer (nothing for Safari), Selenium (more code for the same test), and Rust crates limited to Chrome
  (`chromiumoxide`, `headless_chrome`).
- **The tests are written in JavaScript, and npm enters the repository for them only**, in their own folder with its
  own `package.json`. The interface uses no npm package and the delivered page does not change.
- Rejected: Python (a third language in the project, more packages) and Rust (`playwright-rs` is the work of one
  person, before 1.0, and ships a Node.js runtime anyway).
- **First four scenarios, in this order:** Bob opens the sample vault; the whole story from creation to the new file
  opened by Bob; with 5 entries, edit then remove Bob; HTML pasted in every field stays text (F-47). Later: update of a
  vault, wrong passphrase, lists and search, damaged vault.
- Rejected: everything at once, and one test per screen.
- **Four configurations for every scenario**, with the browsers that come with Playwright: Chromium on a computer
  (1280 px), Chromium as a phone (360 px, touch), Firefox on a computer and WebKit on a computer. Start with Chromium on
  a computer, then turn on the others as soon as the first scenario passes.
- Rejected: WebKit as a phone (iPhone is not supported), Firefox as a phone (not really emulated), the installed Chrome
  and Edge (versions differ between machines), and Chromium alone. A real phone and a real Mac are still tried by hand.
- **The tests live in `e2e/` and one command runs them, which first builds the pages with `xtask`**, so an old file is
  never tested. `docs/DEVELOPERS.md`, "Tests", explains them to a newcomer and is completed when they are written.
- Rejected: building by hand before (forgotten one day) and a PowerShell script around (not the same on Linux).
- **In the CI, the page tests are the last steps of the two "latest" jobs**, Windows and Linux, in the four
  configurations. Playwright and the browsers are installed by commands. No report is kept: it would hold copies of the
  built page. The added time is measured at the first run.
- Rejected: Linux only, the "minimum" job (it checks old versions, not the page), a separate workflow (it would build
  everything again), and caching the browsers.
- **A test that fails one time in ten is a bug to fix, in the test or in the page.** No automatic retry, at home or in
  the CI; no fixed pause, a test waits for something visible. One that cannot be fixed at once is set aside with
  `test.fixme` and a GitHub issue.
- Rejected: retries (a rare real bug would pass), removing the test, and longer timeouts everywhere.
- **No passphrase in the output of the tests, even a fake one.** They are typed by one small function that replaces the
  error of Playwright, which would quote them. The value of a secret field is never asserted, and no trace is recorded
  in the CI. Check with a failure made on purpose.
- Rejected: accepting it because the data is fake, filling the field without the typing of Playwright, and filtering the
  log afterwards.
- **The output folder of the tests is not kept** (`preserveOutput: "never"`): after a failure, Playwright writes there a
  copy of the screen, which can hold a typed passphrase.
- **A failed test may show the titles and texts of the sample data**, public in this repository. Passphrases stay
  forbidden. Example: Bob does not see the right entries, and the failure lists their titles.
- Rejected: masking them, a failure would then say almost nothing.
- **A short fixed list is still tried by hand** (`docs/DEVELOPERS.md`, "What is still tried by hand"), before each tag
  that changes `web/` and, for real devices and people, before the beta. Every bug found by hand gets a test, when a
  test can see it.
- Rejected: nothing written, everything by hand at each tag, and renting phones online.
- **Nothing more for flaws in the npm packages:** Dependabot alerts and security updates cover them, and they are not in
  the delivered page. The version of Playwright, and so of its browsers, is raised by hand before the beta, then at each
  version.
- Rejected: `npm audit` in the CI, and automatic version updates.
- **The document is archived** (`docs/archive/page_tests.md`), now that the four scenarios run. The later scenarios are
  followed in issue #6. Rejected: keeping it open until they are written, no question is left in it.

## Decided on 2026-12-22 (tickable procedures before the beta)

Replaced on 2026-12-23: no ticking, see "a beneficiary writes nothing" above.

Example: Bob follows the procedure of the bank, stops at step 3 and comes back the next day.

- **Ticking the steps of a procedure comes before the beta** (spec F-21), as the beta criteria of 2026-12-17 already
  said. The roadmap had placed it in `0.2.0`.
- Rejected: after `0.1.0`, proposed in `docs/open/beta_readiness.md` (decision 4).
- Still open: where the progress is kept (F-31).

## Decided on 2026-12-22 (CI: when it runs)

Example: one evening the author fixes a line of `kinlight-core`, commits on `main` without `cargo fmt --check` and
pushes. A week later, `alpha.10` is tagged on that commit.

- **The CI runs on a push to `main`, on a pull request, and by hand** (`workflow_dispatch`, for example after a new Rust
  release). The failure shows before the tag, and an outside contribution is checked before the merge.
- Rejected: on a tag (the tagged commit was already checked on `main`; the release line of the beta will add its own
  trigger), on a push to every branch (each pull request would be checked twice), skipping commits that only touch the
  docs (little to gain on a public repository, and a wrong filter skips a real check), and a scheduled run (to see again
  with the dependency checks).

Example: a path in `xtask` only works on Windows. Everything passes for the author, and `dist` fails for someone on
Linux.

- **The CI runs on Windows and Linux, with the same checks on both.** Windows is the machine of the author, checked from a
  clean clone without `.cargo/config.toml`. Linux covers contributors and people who rebuild the page or the decoder.
- Rejected: Linux only, Windows only, and macOS as a third system (the risk on a Mac is mostly Safari, which these checks
  do not test; to see again with #6).

Example: a dependency started to require Rust 1.89 while the guide announced 1.88. The author, on a much newer Rust,
could not see it.

- **Full checks on Windows and Linux with the latest stable Rust and the latest Node.js LTS.**
- **A third "minimum" job, on Linux only,** with Rust 1.89 and Node.js 24.7: tests, page build and decoder. No format
  nor lints, which change from one version to the next.
- **`rust-version = "1.89"` in `Cargo.toml`** (to code): cargo tells whoever has an older Rust, and `cargo update` avoids
  dependencies that require more.
- Accepted limit: a new stable Rust may add a lint and turn the CI red without any change in the repository.
- Rejected: latest versions only (the announced minimums would silently become false), minimum only, the minimum on
  Windows too, and a pinned `rust-toolchain.toml` (to see again with the release and its checksum).

Example: a stranger opens a pull request that changes the page to send the passphrase to a server. If the CI kept the
built page, a trapped `kinlight_creator.html` could be downloaded from the official repository.

- **The CI builds the page to check that it builds, then throws it away.** The only official download stays the future
  release, with its checksum (spec S-15).
- Rejected: keeping the page at every run, and keeping it on `main` only (a second place to download, without checksum,
  for versions that nobody tried).

Example: a flaw is published in `hpke`, which protects the keys of each person. Nothing was committed for three months,
so nobody warns the author, and the page built from the repository holds the flaw.

- **`cargo audit` in a separate workflow:** on a push to `main`, on pull requests and once a week. It is the one
  exception to "no scheduled run". A red run for a flaw is not confused with a red run for the code.
- **Dependabot alerts and security updates**, repository settings, turned on by the author. A known flaw opens a pull
  request with the fix. Nothing is merged without the author; before merging, try the built page, which the CI does not
  test yet.
- **No version updates** (no `dependabot.yml`): a new version without a flaw changes nothing by itself.
- Accepted limit: GitHub disables the weekly run of a public repository after 60 days without activity. The alerts stay.
- Rejected: `cargo deny` (a configuration file to maintain; to see again with L-06), Dependabot version updates (too much
  noise for one person, on cryptography code), alerts without security updates (the author would have to find the fix),
  and nothing before the beta.

Example: the account behind a third-party action is taken over and the called version is replaced; the next push runs
this code in the CI.

- **Only the official actions of GitHub** (`actions/...`), called by major version number. The rest is done with commands
  (`rustup`, `cargo install cargo-audit --locked`).
- **Read-only token** (`contents: read`) in every workflow.
- Rejected: third-party actions pinned by SHA (to update by hand) or called by version number.

Example: a format change breaks how `xtask` reads a vault. The blank page still builds, and the CI would stay green.

- **The CI builds both the blank page and the page with the sample vault** (fake data only).
- Rejected: the blank page only, and the page with a vault only (the blank page is the file that people receive).

A failed check warns and blocks nothing: no branch protection rule was decided.

After the first run, which was slow: compiled dependencies and `cargo-audit` are cached with `actions/cache`.

## Decided on 2026-12-22 (update a vault to a newer page)

Threats, screens and reasons: `docs/archive/update_vault.md`. Example: Mary's vault was made with a page that has a bug.
"Save" copies that page, so the fix never reaches her vault. **Coded and tried by hand: `0.1.0-alpha.9`.**

1. The new creator file has a button "Update a vault I already have". The old file is read as data, never run.
2. The whole vault is taken, nothing of the page. Same passphrases, nobody to invite again.
3. The opened vault says "NOT updated yet. Is this your latest vault?", with the file version and the usual lists.
   Nothing is written before "Save".
4. Only the owner passphrase updates. A beneficiary is refused.
5. Nothing is saved automatically.
6. After the save: "Open the new file once, then delete:" and the name of the chosen file.
7. Same message: send the new file to all beneficiaries (exception to the rule of 2026-12-18).
8. Before release `0.1.0`, no conversion. From `0.1.0`, every newer page reads every older vault **without loss**, no
   field is ever removed, and the vault carries a format revision.
9. A page refuses a vault saved by a newer version of Kinlight or with a newer format revision.

- **Known risk, not removed: a fake Kinlight** that asks for the file and the passphrase. Only one official download
  place and the guide reduce it. Spec S-15.

- While coding: the "Wrong passphrase" message of the update screen leaves out "Prove my identity", a button that
  this screen does not show (accepted, exception written in `CLAUDE.md`). A chosen file above 100 MiB is refused.
- Checked in headless Chrome on 360 px with fake data: trapped old file, newer version and revision, old format, file
  without a vault, beneficiary, lock before save, saved file opened by a beneficiary, 6 beneficiaries.

## Decided on 2026-12-22 (sample data in English)

Example: a tester opens the sample vault. The screens are in English, but the entries were in French.

- **Sample data, tests and code examples are in English.** The sample vault of `test-vectors/v1` is regenerated, with
  the same three passphrases: Mary POPPINS (owner), Bob RAZOWSKI and Han SOLO. Mary is not a RAZOWSKI, which is the
  name of Bob. Some tests keep accented text, to check that it survives encryption. Part of #1.
- The diagrams, the specification and `docs/DEVELOPERS.md` use the same names. The history of decisions, the test
  notes and `prototypes/` keep the old ones.

## Decided on 2026-12-22 (under the first screen)

Example: a friend receives the creator file, fills a vault with real passwords, then reports a bug. Bob, for his part,
is the beneficiary of Mary and of Paul and does not know which file is in front of him.

```text
  Test version. Do not store real passwords.
  Vault of Mary RAZOWSKI
  File version: 20261220_170432 (UTC)           Kinlight 0.1.0-alpha.8
```

- **On the first screen only**, in grey: the lock screen, or the name of a new owner (no "Vault of" nor file version
  there). Spec F-49.
- **The notice tells the tester what to do.** "Use fake data only" could be read as "this vault holds fake data and
  cannot be changed". It goes away by itself when the version has no suffix (`0.1.0`).
- **The name of the owner is written in clear in the file** at each save (`kinlight-owner` element, outside of the
  vault: the format does not change). The file name already shows it, but renaming the file no longer hides it. A file
  saved before this change shows no name. Spec S-07, S-12.
- Rejected: reading the name from the file name (lost when the file is renamed, and phones do not always give it), the
  footer on every screen, a window to close at the start.
- A link to an online user guide may come under the first screen. Not decided, see "Open decisions".
- Checked in headless Chrome (360 px and computer): creation, save, lock, renamed file. Tried by hand on 2026-12-22 on a computer
  and with the narrow screens of the developer tools (414 and 331 px), not on a phone.

## Decided on 2026-12-22 (vault and file)

Example: Bob receives Mary's file by mail. The interface said "vault", "file" or "page" for the same object, and he
could not tell whether he had one thing or three.

- **"vault" inside Kinlight, "file" outside.** Create, open, lock and save the vault; keep, send, delete and find the
  file. "Keep this file: it is your vault" makes the link. The interface never says "page" for the object.
- Rejected: "vault" everywhere ("Delete this vault" sounds like destroying Mary's data, and Bob sees a file in his
  Downloads folder), "file" everywhere (the name of the product is lost, and "lock the file" means nothing), and
  "vault file" (two words for one object). Replaces the proposal of `docs/open/add_beneficiary.md`.
- The two unexpected error messages say "Close this tab", not "Close this page". Rejected: "Close this file" (a browser
  does not close a file) and no closing step (opening the file again would leave two tabs).
- Coded in `web/strings.en-US.json`.

## Decided on 2026-12-22 (no copy button for a password)

Example: Bob opens the vault on his phone to sign in to the bank. The password has 20 characters. He presses "Show
password", then types it again, or selects it and copies it himself.

- **No "Copy" button next to the password of an entry.** The page never puts a secret in the clipboard by itself: the
  clipboard can keep it in its history or sync it to another device. Spec E-05.
- Known limit: the shown password can be selected and copied by hand. Without a button, Bob can also make a typing
  mistake. The tests with people will say whether the button is missed.
- Rejected: a "Copy" button, and a button that empties the clipboard after a delay (not reliable in a browser, and the
  history stays).

## Decided on 2026-12-21 (version names)

Written in `docs/DEVELOPERS.md`, "Versioning". Example: the page shows `0.1.0-beta.2`, so a tester knows it is a beta of the first release and uses fake data only.

- Semantic Versioning: `0.1.0-alpha.N`, `0.1.0-beta.N`, then the release `0.1.0`, then `0.2.0` up to `0.99.0` (one minor version per main feature), `1.0.0` only when criteria written in the roadmap are met. A fix alone is a patch, such as `0.3.1`.
- **Real data is allowed from `0.1.0`, so the format is frozen at `0.1.0`** (it was `1.0.0` before). Before that, fake data only.
- Old tags `v1.0.0-alpha.1` to `7` were renamed `v0.1.0-alpha.1` to `7`, same commits. `Cargo.toml` is at `0.1.0-alpha.8`.
- Rejected: `YY.MM` (no release calendar), a plain counter, calling the first release `1.0.0`.
- Roadmap: `docs/open/ROADMAP.md`, one line per feature, with its version. Still a draft. The program version is in the page since 2026-12-22.

## Decided on 2026-12-20 (lost passphrase, new versions, iPhone)

- **A lost passphrase is lost for good**, for a beneficiary as for the owner. By design. Example: Bob loses his paper.
  Nothing can give him back his access. Mary, if alive, removes him from the current vault and invites him again from
  the start, then sends the new file. Rejected: "replace the passphrase" of a beneficiary. Spec I-05, V-08.
- **A change reaches people only with a new file.** After a new entry, a changed password or a fixed bug, the owner
  redistributes the vault; a beneficiary who did not receive it stays on the previous version. By design. Spec A-09.
  How an owner gets a fixed page
  into an existing vault: see "Decided on 2026-12-22 (update a vault to a newer page)".
- **iPhone and iPad: settled for now.** The file says to use a computer (PC or Mac) or an Android phone. A vault
  received as an attachment is expected to open on a Mac; not tried yet.

## iPhone: findings of 2026-12-20

- **The problem.** A vault received by mail on an iPhone shows a blank page: the iOS file preview (Quick Look) applies
  the styles but runs no JavaScript, and "Open with" offers no application. Every screen of the page starts `hidden`,
  and the `<noscript>` message is not shown.
- **Workaround, tried with a fake vault: it works.** A shortcut of the Apple **Shortcuts** app opens the file in
  Safari. Idea from https://romaevt.com/blog/open-html-files-with-javascript-on-iphone-and-ipad/ . Saving a vault as
  its owner from an iPhone is not confirmed.
  1. Save the attachment: tap it, **Share**, **Save to Files**.
  2. Once, in **Shortcuts**, create a shortcut with these actions (names may vary with the iOS version):
     1. **Select File**.
     2. **Base64 Encode**, with **Line Breaks** set to **None**.
     3. **Text**: `data:text/html;base64,` followed by the variable **Base64 Encoded**, with no space.
     4. **Open URLs**, on that text.
  3. Run the shortcut and choose the vault file. Safari opens it.
- **Not for users (author).** Asking iPhone users to build this shortcut is a deal breaker. It stays a tool for the
  author.
- **Decided (author).** iPhone and iPad are not supported in V1: use a computer or an Android phone. Instead of a
  blank page, the file says so. Rejected for now: a hosted page (no server) and a native app. Spec C-03.
  Tried on an iPhone on 2026-12-20: the preview shows the message.

## Decided on 2026-12-20 (less to read, after the alpha session)

Example: Bob presses **Send my invitation code** and gets a screen of text that he does not read, with three buttons.

- "Check your copy": on a computer the cursor is in the field, for the owner and for a guest. Typing stays hidden.
- Lock screen hint: `No passphrase yet? Press "Send my invitation code"` instead of "See below". Inside the field on a computer,
  under it on a phone, where it would be cut off.
- The screen "Your invitation" is gone: the button leads to the 6 words, which have a **Back** button.
- Code screen, 3 lines: send this code; close but keep this file; when the owner calls, press "Prove my identity".
- The way back to the code is "Prove my identity", then **Show my invitation code**. "I already have my passphrase on
  paper" is gone, because step 1 draws a new passphrase. Known limit: nothing tells Bob that his code is there.
  Rejected: keeping the button on the passphrase screen.
- Coded and checked in headless Chrome (computer and 360 px). Not tried by hand yet. Tagged `v0.1.0-alpha.7`.

## Decided on 2026-12-20 (the list of entries)

Example: the owner has 200 passwords and no beneficiary yet. From 5 entries, the vault screen is a list, one line each,
5 rows in sight (`ENTRY_ROWS_IN_SIGHT`; 10 was tried first and filled the whole screen), with the chosen entry below. Same list for a
beneficiary. A new entry arrives closed, an edited one comes back open. Sorted by title. No automatic groups: the user guide will advise titles such as "CLASS - INSTANCE". Spec V-12.

## Decided on 2026-12-20 (the guest who comes back for the call)

Example: Bob sent his code. Mary calls. Bob opens the file, pastes his passphrase in the first field and reads "Wrong
passphrase": the testers did not find that they had to press **Start** further down.

- Lock screen: **Open the vault** first (opened many times), then **Confirm your identity with the owner** (used once):
  **Send my invitation code** (step 1) and **Prove my identity** (step 2).
- **Prove my identity** asks for the 6 words and shows the 4 control words, then what happens next: open the new vault,
  then delete this file (in this order, so that the file is still there if the words differ). The code screen no longer shows the control words,
  and keeps only the code and what to do next.
- "Wrong passphrase" also says to use **Prove my identity** if the new vault has not arrived. Second and last exception to
  "no hints", the same for everybody (changes the rule of 2026-12-16).
- Rejected: two buttons both called **Start**, an extra screen or button after the failure, the guest block first, and a
  first question "are you invited?". Replaces the lock screen and the code screen decided on 2026-12-17.

## Decided on 2026-12-18 (feedback from the hand tests of alpha.4)

Details and reasons for each item (F1 to F9): `docs/tests/20261218_test_alpha_v4.md`. Planned for `v0.1.0-alpha.5`.

- **Invitation code.** Example: Mary selects the code in a mail and takes a line break with it. The field drops what
  cannot be seen and shows the clean code; a word, a second code or a changed character is refused with the reason.
  A code that somebody already has is refused at once, with the name. Spec I-10. Rejected: an input mask, and refusing
  invisible characters.
- **Many entries.** Example: Mary has 200 entries and gives Riri all the bank ones: she types "bank", then "Tick all".
  Spec V-11 and F-46. Rejected for now: categories.
- **Beneficiaries.** From 5, the section is a folded list; "Rename" becomes "Edit", with the entries. Spec V-08, V-10.
- **Small items.** A "names are required" message goes away once the names are typed; on a computer the first name
  has the focus, and buttons are smaller. No change on a phone. The removal question no longer says "they" twice.
- **No new rule to send the file again after a removal.** The other people see the same entries.

## Decided on 2026-12-18 (remove and rename a beneficiary)

Example: Mary removes Bob, who is the only one to see 30 of the 40 entries. Paul and Anna stay.

- **Old files.** Bob still opens the file he has. The confirmation says so, lists the entries he can see and advises to
  change the passwords that matter. Nothing is forced (S-08). Rejected: saying nothing (Mary would believe that the
  access is gone).
- **Entries that nobody would see.** The confirmation lists them and offers to give them all to other beneficiaries,
  here Paul and Anna. Mary can tick nobody: the save stays refused until each entry has a reader (V-03). Rejected: a
  screen that lists each orphan entry with its own checkboxes (one more screen, long on a phone; to reconsider if real
  tests show that owners often split the entries), a table of entries and people (unreadable on a phone), and a default
  heir (a person would receive secrets that Mary did not decide to give at that moment).
- **When it takes effect.** Like an addition: the removal changes the opened vault, then Save writes the file.
- **Renaming.** Mary typed "Bbo": she corrects it, Bob keeps his 6 words and needs no new invitation.
- **Many beneficiaries.** From 5, the checkboxes of people become a dropdown where several can be ticked, with the
  ticked names in sight; from 11, it also has a search field (V-10). The open list shows 5 names, a scroll bar and
  the total, and is only built when opened. The warning above 10 does not change (V-09).
  Rejected: the native multiple list of the browser (hard on a phone, needs Ctrl+click on a PC).

## Decided on 2026-12-18 (whom to send the new file to)

Example: Mary removes Bob and gives the bank to Anna, then saves. Anna's file does not show the bank.

- After a save, the page names everyone whose view changed since the last file (an entry given, taken away, edited or
  deleted), apart from the people added since then. For them the message says that the file they have still opens,
  but shows the old content. A renaming alone does not count. Spec F-42.
- Known limit: the page compares with the file it opened or last saved. If Mary saves, sends nothing and locks the
  vault, the next save does not name these people again.
- Rejected: naming everybody after each save (the owner would stop reading the list), and naming only the people
  added (Anna would keep an old file without anybody knowing).

## Decided on 2026-12-18 (order and display of names)

Example: the list showed "Paul DURAND, Eve LAMBERT, Anna MARTIN", sorted by last name, and the order was not seen.

- Lists of people show "DURAND, Paul", as US directories do. Sentences, titles and the summary of a closed
  dropdown keep "Paul DURAND" (in the summary, two kinds of commas would mix). The last name stays in capitals.
- Sorted by last name then first name, with accents in their place: Évrard before Zola, which the order of the
  core did not do. The page sorts (`web/engine.js`). Spec V-08.
- Rejected: sorting by first name (splits families), and "Paul DURAND" with the last name in bold (too weak on a
  phone).

## Decided on 2026-12-17 (the guest's screens)

Written in `docs/open/add_beneficiary.md` ("Decisions"), with the slides `docs/assets/invitations.pptx`. Example: Bob sends his
code and closes the vault. Mary calls three weeks later. Bob reopens the vault, types his passphrase and finds the
same 4 control words, so no page needs to stay open. The aim of every change: less text, more guidance.

- Lock screen: two separate blocks ("I have my passphrase", then "I've been invited" with a **Start** button), a short
  hint in the field, the version at the bottom.
- "You have been invited" lists the passphrase (secret), the invitation code, the control words (not secret) and the
  vault that the owner sends. The return button is "I already have my passphrase on paper", not "saved".
- The code screen is one chronological list: send, close but keep the file, come back at the call, open the new vault
  and delete the first one. The 4 words are shown at the first visit too.
- The lock screen, the return button and the place of the control words changed on 2026-12-20, see above.
- Done 2026-12-17: the 5 screens are written in the interface, checked in headless Chrome on 360 px (first visit, return visit, wrong word, hint, no overflow, owner unlock). The vocabulary was settled on 2026-12-22, see "vault and file".

## Decided on 2026-12-17 (text only)

- **Entries hold plain text only.** Notes, procedures and every other field: no image, no link, no equation (LaTeX, MathJax), no diagram (Mermaid), no Markdown, no HTML. Example: a note with `<img src="x">` or `https://bank.example` shows exactly these characters, and the address cannot be clicked. The page already works this way (`textContent`, no rendering library, and a policy that forbids every network request). Written as spec F-47. Checked by an automated test of the page since 2026-12-22 (`e2e/`). Links stay out of V1, so the question of their security does not arise.

## Decided on 2026-12-17 (web address)

- **A badly formed web address warns, and does not block.** Example: Mary types "microsoft" in "Web address". A warning appears under the field and she can still add the entry. Well formed: optional `http://` or `https://`, a host with at least one dot, optional port and path, no space. Never checked online: the vault works offline. Spec F-48. Rejected: refusing the entry, and correcting the text for her.

## Decided on 2026-12-17 (phone)

- **No installable page, no icon made by the page.** "Add to phone" is greyed out in Edge on the S25: a page can only be
  installed when a website serves it, and a vault is a file opened from a mail or from Downloads. A hosted page would
  break the form factor (no server). Example: Bob puts an icon on the first vault in January, Mary sends a new vault in
  March, and the icon keeps opening January's vault without a word. So the page does nothing about it.
- **What works on Android today, for the guide** (author, Galaxy S25): "My Files", then Downloads, long press on the
  file, "More" (three dots), "Add to Home screen". The icon is named after the long file name, which the author could not
  change. "Add to favorites" in the same menu: its use is not known yet. The same warning applies to the icon: it
  opens that file, never the newest one.
- Idea kept for later: https://github.com/40tude/kinlight/issues/5

## Decided on 2026-12-17 (first vault of a guest)

- **The guest can delete the first vault.** Example: Bob keeps two files, the first one that Mary sent and the new one.
  A month later he opens the first one by mistake, types his 6 words and reads "Wrong passphrase", with no way to know
  why. Once the new vault opens, he can delete the first one: it holds nothing readable for him. This corrects the
  spec, which said that the guest has nothing to delete. The page cannot do it for him (a browser cannot delete a
  file) and the new vault does not know the name of the first one. Whether the page should say it is a question in
  `docs/open/add_beneficiary.md`.
- `docs/open/add_beneficiary.md` lists every step of an addition, for each person, to agree on the steps before simplifying
  them. It also proposes one vocabulary (a vault is the file; never "page" for it), not yet adopted.

## Decided on 2026-12-17 (alpha)

- **Alpha starts with `v0.1.0-alpha.1`.** For the first time, the whole story works: create, fill in, invite, open.
  What is left to check needs real devices and real people.
- **Who and how.** The author alone first (PC and old Galaxy), then a relative in the same room, then a relative
  on the phone. The steps of the first day are in `docs/tests/20261217_test_alpha_v3.md` (in French).
- **Fake data only.** The format is not frozen before `0.1.0`. Example: a vault filled today with real passwords
  might not open with a later version. Real data waits for `0.1.0` (decided on 2026-12-21; it was `1.0.0`).
- **Beta, for people whom nobody helps, starts when:** the three tests above succeed without help; renaming and
  removing a beneficiary and tickable procedures are done (replacing a lost passphrase was dropped on 2026-12-20, tickable procedures on 2026-12-23); Firefox and Safari on
  macOS are tested; the user guide exists (https://github.com/40tude/kinlight/issues/3); the format is ready to
  be frozen.

## Decided on 2026-12-17 (no copy button for the passphrase)

- **No "Copy" button next to a drawn passphrase.** Example: Mary clicks Copy, then "I have written it down" without
  writing anything, and pastes the words into the check field. The check passes, she closes the page, and her
  passphrase only lives in a clipboard that will be overwritten tomorrow: her vault is lost. The clipboard
  history (Windows Win+V, phone keyboards, cloud sync) can also keep the 6 words in clear. The check step exists to
  prove that the words were copied by hand. Rejected: a button with pasting blocked in the check field (the words
  still go through the clipboard, and people who retype from a password manager are in the way), and a button for
  the owner only (same risk, two behaviors to explain). The invitation code keeps its "Copy the code" button: it is
  not a secret.

## Decided on 2026-12-16 (invitation screens)

Written on 2026-12-17. Example: Mary is the owner, Bob is the guest. The reasons for the last three, with
examples, are in `docs/DEVELOPERS.md`, "Choices made in the invitation screens".

- **What travels.** Bob sends Mary a code. Mary sends Bob a new file, never a code: the entries are
  in the file, and the first file holds nothing for him. He opens the new file with his own 6 words.
- **Two choices on the lock screen.** "I have my passphrase" (the current field) and "I've been invited"
  (see "Coming back" for the wording). Reason: a guest who types the 6 words in
  the first file gets "Wrong passphrase", because only the next file knows them.
- **Sending the code.** One button copies the code, and the page says what to do next: paste it in a
  message to the owner, then wait for a call. Key `invite.copy_code` ("Copy the code"), which replaces
  `invite.send_to_owner`. Rejected: a button that opens an email. The page cannot know which mail the
  person uses: someone on Gmail in the browser would see Outlook open.
- **Closing the page too early.** Bob copies the code and closes the page, then Mary calls to compare
  the control words, which were on that page. He opens the file again, types his 6 words, and finds the
  same code and the same control words: they are always computed the same way. Rejected: writing the
  control words down, because they could be confused with the 6 words, and sending them with the code,
  because whoever replaces the code would replace them too.
  Limit: if he types a wrong word that is also in the word list, the page cannot know it and shows another
  code and other control words. When the words differ on the phone, first check the 6 words on his paper.
- **Side by side on one computer.** No special screen: the code is copied from one tab to the other, and
  the page of the owner says that comparing the control words is not needed when the guest is there. The
  guest still writes down the 6 words without showing them.
- **Coming back.** "I've been invited" then asks: "Draw my passphrase", or "I already wrote down my
  passphrase", which shows the same code again. Rejected: a third choice on the lock screen (more to read for
  everyone, also on the day the vault is needed), and a link after "Wrong passphrase" (Bob would first
  go through an error, and it widens the exception to S-10).
- **Entries that nobody sees.** When Mary ticks only some entries for Bob, the form lists the entries that no
  beneficiary would see and says that each needs one before the save. She can still add Bob, then Paul.
  Rule V-03 does not change. Rejected: refusing to add Bob, and saying nothing before the save.
- **Add, then save.** "Add this beneficiary" changes the opened vault only, like an entry. Save writes one file
  with every change, then says to send it to the people added since the last file. Rejected: one button that
  adds and saves (two guests would give two files, and pending changes would leave without being asked for).
- **Updates, for the guide and not for the page.** The owner first lists every account, then sends a new
  file about once a year and after each important change (bank, phone, email). The beneficiary keeps the
  messages received and opens the most recent file when the day comes. No automatic reminder in V1.

## Decided on 2026-12-16 (save)

The reasons, with examples, are in `docs/DEVELOPERS.md`: "Why a version is not always the real time" and
"Why the page reopens the last saved vault".

- **Late clock.** The highest version must always be the newest file, even when a device believes it is
  2024. The new version is the time of the device or, when this is not later than the opened or last
  saved file, the version of that file plus one second. If the device is more than one minute behind, the
  page says so and asks to check its date. Rejected: saying nothing (the owner would not know), and
  refusing to save (one save on a device set to 2031 would block the vault until 2031).
- **Lock after a save.** The same page then opens the last saved vault, not the one of its file.
  Otherwise the owner would see the old content, and the next save would write it as the newest file.
  Rejected: asking to open the new file instead, too hard on a phone.
- Known limits: a page that is reloaded shows the vault of its own file again; the same old file opened
  twice on a device with a late clock can give two files with the same version.

## Decided on 2026-12-16 (wrong passphrase)

- After "Wrong passphrase.", the page advises to check that there is no space before or after the
  passphrase, which copy and paste or a phone keyboard can add. The text is always the same, whatever
  was typed, and the input is not trimmed: a space stays an error. This relaxes spec S-10; nothing
  else about the expected form may be revealed. Spec S-10 updated.

## Decided on 2026-12-16 (creation screen)

- The page says "save", never "download", when it writes a vault file: nothing comes from the web.
  "Downloads" is only the name of the folder.
- Changing the name during the creation keeps the same passphrase: it does not depend on the name, and
  the person may already have written it down.
- The page that creates a vault is `kinlight_creator.html`. A vault is saved as
  `kinlight_vault_Pierre_DURAND_20261216_112543.html`: first and last name of the owner, then the UTC
  version, so that a person who receives several vaults can tell them apart. Accents are removed, spaces
  and signs become `_`. Git ignores `kinlight_vault_*`.
- Accepted consequence: whoever sees the file knows whose vault it is. No name is readable inside the
  file, and renaming the file changes nothing else.
- The name of the owner cannot be changed once the vault is created. Accepted limit: the creation screen
  shows the name and lets the person correct it before the vault is created. After that, the only way is
  to create another vault.
- The last screen names the file to keep and the file that can be deleted.
- Spec updated (S-10, F-42, F-43, A-04, S-07, S-12, labels).
- `docs/SPECIFICATION.md` is the only version of the spec from now on. The claude.ai project reads
  it too; there is no other copy to keep in sync.

## Decided on 2026-12-16 (language)

- Every message and user interface is in US English from now on, instead of French. What was
  written before is tracked in https://github.com/40tude/kinlight/issues/1.
- The `web/` UI is ready for other languages from the start: all its texts are in one file, none is
  written directly in the pages. Only US English is provided for now. The CLI stays in US English.
- The English word for *fiche* in every interface is "Entry", plural "Entries". Since 2026-12-18 the code and the file format say `entry` too.
- The en-US labels and string keys of spec section 2, table "Libellés d'interface cités dans ce
  document", are validated.
- The saved file is named `kinlight_YYYYMMDD_HHMMSS.html` (git-ignored). Replaced on the same day, see
  "creation screen".

## Decided on 2026-12-16 (V1 core)

- Slots use HPKE (RFC 9180), crate `hpke`: standard construction over X25519 and AES-256-GCM.
- Everyone, owner included, has an X25519 key pair derived from the passphrase. The owner slot
  keeps only the public keys of the beneficiaries.
- Passphrases are imposed on everyone, owner included, as on a Ledger: 6 words drawn at random from
  the English BIP-39 list (66 bits), uppercase, separated by hyphens. The core refuses any other
  form when giving access. When opening, only letter case is forgiven, never a space.
- Entry and slot sizes are rounded up to 1 KiB.
- Control words come from the same English BIP-39 list. The UI must not let people confuse the 4
  control words (not a secret, open nothing) with the 6 words of the passphrase (secret).
- Argon2id stays at 64 MiB and 3 passes, as in V0. Final: changing it later would mean inviting
  every beneficiary again. Confirmed after measuring the opening time in the browser (spec S-01),
  median: 0.12 s on a PC, 0.10 s on a Galaxy S25, 1.24 s on an old Galaxy with 4 GB of memory. A
  build with WebAssembly SIMD is slower on all three, so it is not used.
- A damaged entry blocks nobody: the other entries are shown, and the UI must warn clearly and
  suggest another copy (`damaged_count`). The owner cannot save until they accept the loss
  (`OwnerVault::accept_loss`). Documented in `docs/FORMAT-v1.md` section 4 and spec S-14.
- Replaced, see "invitation screens". The invitation button is a string key, `invite.send_to_owner` ("Send to owner"), with no name in
  it because no name is readable in the file.
- Spec updated for V1: section 7 (algorithms, quantum limits) and section 4.10 (invitation).
