# Translating Kinlight

This page is for people who add or correct a language, and for people who review a translation. It tells you everything
to do, in order. If a step is missing or wrong, that is a bug of this page: please report it.

Kinlight has two things to translate:

| What | Where | Open to translations |
|---|---|---|
| The screens of the application, that is of the vault file | `web/strings.<code>.json` | Yes |
| The web site: user guide and online assistants | `website/` | Yes, see [Translating the web site](#translating-the-web-site-user-guide-and-assistants) |

The two are translated separately: [Translating the application](#translating-the-application-the-vault-file) is for the screens, and [Translating the web site](#translating-the-web-site-user-guide-and-assistants) has its own steps.

English is the reference. Every other language is translated from it.

**No language is accepted without a reviewer:** a second person who reads that language, other than the author of the
translation. A wrong translation can make somebody reveal a secret or lose their data, and the author of Kinlight
cannot read every language. See [Review](#review).

## Table of contents

- [What is never translated](#what-is-never-translated)
- **[Translating the application (the vault file)](#translating-the-application-the-vault-file)**
  - [What you need](#what-you-need)
  - [Step 1: get the code and create your branch](#step-1-get-the-code-and-create-your-branch)
  - [Step 2: create your file](#step-2-create-your-file)
  - [Step 3: translate](#step-3-translate)
  - [Step 4: check](#step-4-check)
  - [Translation with an AI](#translation-with-an-ai)
  - [Review](#review)
  - [Walkthroughs](#walkthroughs)
  - [When the English text changes](#when-the-english-text-changes)
  - [French](#french)
- **[Translating the web site (user guide and assistants)](#translating-the-web-site-user-guide-and-assistants)**
  - [What there is to translate](#what-there-is-to-translate)
  - [Before you start](#before-you-start)
  - [Prepare before you translate](#prepare-before-you-translate)
  - [Step 1: make your copy of the project](#step-1-make-your-copy-of-the-project)
  - [Step 2: add your language (only once per language)](#step-2-add-your-language-only-once-per-language)
  - [Step 3: translate a page or an assistant](#step-3-translate-a-page-or-an-assistant)
  - [Step 4: check](#step-4-check-1)
  - [Step 5: send your work](#step-5-send-your-work)
  - [The web site with an AI](#the-web-site-with-an-ai)
  - [For the reviewer](#for-the-reviewer-1)
  - [When the English page changes](#when-the-english-page-changes)
  - [French](#french-1)
- [Removing a language](#removing-a-language)
- [Why it works this way](#why-it-works-this-way)

## What is never translated

- The **6 words** of a passphrase and the **4 control words**. They are English words, part of the file format.
- The invitation code, which starts with `KL1`.
- The command-line tool.
- `Kinlight`, `CSV UTF-8`, file names.

## Translating the application (the vault file)

One file per language, `web/strings.<code>.json`. You need Git and a few commands.

### What you need

- A GitHub account.
- Git, and Node.js to create your file.
- To try your translation on your computer: Rust, installed as described in [DEVELOPERS.md](DEVELOPERS.md), and
  `rustup target add wasm32-unknown-unknown`.

### Step 1: get the code and create your branch

Fork https://github.com/40tude/kinlight on GitHub, then:

```powershell
git clone https://github.com/<your-account>/kinlight
cd kinlight
git switch -c feat/localization_PL
```

One branch per language, named after it: `feat/localization_FR`, `feat/localization_PL`. Several translations can then
go on side by side.

### Step 2: create your file

The name of the file holds the code of the language and of a country, such as `fr-FR`, `pl-PL` or `it-IT`. A browser
set to another country of the same language, such as `fr-CA`, gets your translation too.

At the root of the repository, replace `pl-PL` with your code and run:

```powershell
node -e "const fs=require('fs');const en=JSON.parse(fs.readFileSync('web/strings.en-US.json','utf8'));const empty=v=>typeof v==='string'?'':Object.fromEntries(Object.keys(v).map(f=>[f,'']));fs.writeFileSync('web/strings.pl-PL.json',JSON.stringify(Object.fromEntries(Object.entries(en).map(([k,v])=>[k,{en:v,text:empty(v)}])),null,2)+'\n',{flag:'wx'})"
```

The command prints nothing. It creates one new file, `web/strings.pl-PL.json`, next to the English one,
`web/strings.en-US.json`. **This is the only file that you work on.** It never overwrites a file that exists.

The new file lists every text of the screens, each one under its key, with the English sentence in `en` and an empty
`text` for your translation:

```json
{
  "language.name": {
    "en": "English",
    "text": ""
  },
  "vault.save": {
    "en": "Save",
    "text": ""
  }
}
```

The real file holds a few hundred of them. That is the whole change: no list of languages exists anywhere else.

### Step 3: translate

Fill each `text`. **Never change `en` or the key.** `en` records what you translated: when the English sentence changes
later, the difference shows that your text is behind.

Start with `language.name`: the name of your language, written in your language (`Français`, `Polski`). The first
screen lists the languages with it, and nothing builds without it.

#### Words to keep consistent

Before translating anything else, choose one translation for each of these, use it everywhere, and list your choices in
the pull request: the reviewer checks them first.

The web site uses the same words: [Prepare before you translate](#prepare-before-you-translate) shows the choices made
for French, a model to follow for your own list.

| English | Meaning |
|---|---|
| vault | What is done inside Kinlight: create, open, lock, save |
| file | The same thing seen from outside: keep, send, delete, find, its name |
| passphrase | The 6 words that **open the vault**. Secret |
| password | A secret **stored inside an entry**. Never the same word as "passphrase" |
| invitation code | What a future beneficiary sends to the owner. Not a secret |
| control words | 4 words read aloud to check the invitation code. Not a secret, they open nothing |
| owner | The person who builds the vault |
| beneficiary | A person who may read part of it |
| entry | One element of the vault |

A reader must never confuse the 4 control words with the 6 words of the passphrase. Never use "page" to name the vault
or the file, and add no word about cryptography.

#### How to speak to the reader

- If your language has a formal and an informal "you", choose one and keep it. French uses the formal one.
- Kinlight does not know whether `{name}` is a woman or a man. Turn the sentence so that no word agrees with the
  person: "{name} is removed" becomes in French "Le retrait de {name}...".
- Read each text as somebody with no technical skill, on a hard day: short sentences, everyday words.

#### Names of buttons and fields

Some sentences name a button or a field between quotes, such as "Prove my identity", "Send my invitation code" or
"Visible to". Use **exactly** the words you gave to that button or field, between the quotation marks of your language.
No check can see this: read your file again.

#### Marks

- `{name}`, `{count}` and the like are replaced by Kinlight. Keep them as they are. You may move them.
- `**words**` are shown in bold. Keep the two pairs of asterisks around the matching words.
- Use the punctuation and spacing habits of your language.

#### Numbers and plurals

A text that counts something has one sentence per **plural form**:

```json
"import.lines": {
  "en":   { "one": "{count} line read", "other": "{count} lines read" },
  "text": { "one": "{count} ligne lue",  "other": "{count} lignes lues" }
}
```

The forms depend on the language. List those of yours, here for Polish:

```powershell
node -e "console.log(new Intl.PluralRules('pl-PL').resolvedOptions().pluralCategories)"
```

It answers `one, few, many, other` for Polish. Add to `text` the forms that the script of step 2 did not create.
`other` is required; a form that is missing shows `other`. A form may leave `{count}` out ("1 person").

### Step 4: check

```powershell
cargo run -p xtask -- dist test-vectors/v1/family.vault.json
```

The command prints the path of one HTML file. Before that it lists what is wrong, one line per key:

| Message | What to do |
|---|---|
| `not translated`, `empty text` | Fill `text` |
| `behind the English text` | Copy the new English sentence into `en`, then correct `text` |
| `no such key in English` | Remove the key from your file |
| `the {marks} are not those of the English text` | Put back every `{...}` of the English text, and no other |
| `the ** of the English text are not kept`, `a ** is not closed` | Fix the asterisks |
| `the form "other" is missing`, `unknown plural form` | Fix the plural forms |

A text with a problem is **left out of the file**, which shows the English sentence instead. For French, the build
fails: see [French](#french).

Then read your texts on the screens: follow every [walkthrough](#walkthroughs). Check on a narrow window, as a phone,
that nothing is cut.

`app.no_script` cannot be tried this way: it shows where scripts do not run, such as the preview of an iPhone, with
every language one below the other.

Without Rust on your computer, skip this step: GitHub builds the file of your pull request. Say in the pull request
that you did not try it.

### Translation with an AI

An AI may translate for you. It needs to read the files of the repository and to run commands on your computer, as a
coding assistant does. With a chat window only, hundreds of texts copied by hand easily end with some missing.

Do steps 1 and 2, then paste this prompt, with your language and your code:

```text
You are helping me translate Kinlight into <LANGUAGE> (code <xx-XX>).
Read docs/LOCALIZATION.md first and follow it step by step.
- Change web/strings.<xx-XX>.json only.
- Before translating, propose the glossary and wait for my approval.
- Never change a key or an "en" field.
- Run the build and fix every warning.
- Make the safety sheet and translate each safety text back into English,
  so that I can compare.
- Report every place where the document was unclear or missing something.
- Do not commit or push. I read everything first.
```

The translation is yours:

- Read every text before you open the pull request, and say there that an AI translated.
- An AI never counts as a reviewer. The [review](#review) by a person stays required.
- The translation back into English helps you to see a wrong meaning. It does not replace the reviewer.

### Review

1. Open a pull request from your branch to `main`. Commit title: `feat: add Polish screens`.
2. Find a reviewer who reads your language. If you know nobody, open an issue titled "Review wanted: Polish", with the
   label `help wanted`. Without a reviewer, the language waits.
3. The reviewer follows the [walkthroughs](#walkthroughs), with the two files that the author sends.
4. The reviewer may use any GitHub account. In the tab "Files changed" of the pull request, they comment on lines or
   suggest changes, then choose "Review changes", "Approve", and **say what they read and which walkthroughs they followed**.
5. Several reviewers may share the work. The pull request is merged when every text of the screens is approved, and every walkthrough followed by a reviewer.
6. A text changed after an approval is approved again.

The same rules apply to later corrections.

#### For the reviewer

You do not need to install anything. Reading a sentence alone is not enough: the walkthroughs show whether somebody who
meets it in the middle of an action understands what to do. Read the English sentence in `en`, then the translation in `text`. Read the
safety texts first: they are where a mistake costs the most. Then read the rest. Check too that the names of buttons
quoted in sentences match the buttons.

#### Safety texts

A wrong translation of these can make somebody reveal a secret, let an intruder in, or lose data.

The tool `docs/assets/safety_sheet.mjs` puts them side by side with English, whether or not you can bring their screen
up. It reads the keys in the table below, and writes one sheet with a box to tick per text in the temporary folder of
your computer, then prints its path. It needs Node.js only. Run it with your code, for example for French:

```powershell
node docs/assets/safety_sheet.mjs fr-FR
```

It never writes over an existing sheet: delete the old one to get a new one. A correction goes in
`web/strings.<code>.json`, not in the sheet.

| Risk | Keys |
|---|---|
| Reveal a secret | `create.passphrase_intro`, `invite.passphrase_intro`, `invite.warning`, `invite.check_warning`, `invite.prove_warning`, `invite.control_not_secret`, `invite.words_title`, `invite.next_send`, `person.differ_check`, `import.then_delete` |
| Let an intruder in | `person.compare_intro`, `person.compare_same_room`, `person.words_same`, `person.same_room`, `person.words_differ`, `person.differ_compare`, `person.differ_stop`, `update.choose_hint`, `person.remove_question`, `person.remove_unsaved`, `person.remove_advice` |
| Lose data | `create.warning`, `create.done_keep`, `create.done_delete`, `create.done_delete_unnamed`, `lock.words_removed`, `invite.next_close`, `invite.after_delete`, `update.delete_old`, `vault.damaged_owner`, `vault.accept_loss`, `vault.loss_accepted`, `vault.lock_unsaved`, `vault.lock_anyway`, `entry.delete_question`, `footer.test_version`, `update.keep_file`, `update.not_updated` |

Whoever adds such a text to Kinlight adds its key here.

### Walkthroughs

Six journeys where a misunderstanding costs the most. A reading of the sentences does not replace them.

**The two files.** The author of the translation builds them (step 4) and sends them to the reviewer: the sample vault,
and the blank file that creates a vault. Both hold fake data only. The reviewer opens them in a browser, chooses the
language on the first screen, and takes the passphrases of the sample people from `test-vectors/v1/family.expected.json`
of the repository. Buttons are named here in English: the screen shows their translation.

One person can play two parts, with the same file open in two tabs, one for the owner and one for the beneficiary.
**At each screen, do only what the text says.** Wherever you hesitate, the text is to improve.

#### 1. Invite a beneficiary

1. Beneficiary: open the sample vault, "Send my invitation code", write the 6 words down, type them back, copy the code.
2. Owner (Mary): open the sample vault, "Add a beneficiary", paste the code.
3. Beneficiary: go back to the first screen, "Prove my identity", type the 6 words.
4. Owner: compare the 4 words with those of the beneficiary, "The words are the same", give a name, tick an entry,
   "Add this beneficiary", "Save".
5. Beneficiary: open the new file with the 6 words.

Check: is it clear that the 6 words are secret, never read aloud nor sent? That the 4 control words are read aloud,
in order, and open nothing? That the owner calls, at a number already known?

#### 2. The control words differ

Do steps 1 to 3 above, then press "The words are different".

Check: is it clear what to try, and that the person must **not** be added if the words stay different?

#### 3. Create a vault

On the blank file, create a vault until "Your vault is saved". On the way, type the 6 words wrong once.

Check: is it clear that losing the passphrase loses the vault, which file to keep, and which one may be deleted?

#### 4. Save and send

In the sample vault, as Mary, change an entry that Bob sees, then "Save".

Check: is it clear which file is now the good one, and whom to send it to?

#### 5. Remove a beneficiary

In the sample vault, as Mary, press "Remove" beside Bob, read, then remove them and give the entries that nobody else
would see to Han, or to nobody, and "Save".

Check: is it clear that copies which Bob already has still open, and that changing the passwords themselves is the only
protection?

#### 6. Import, and update

As Mary, import a file of `test-vectors/import/`. Then, on the blank file, press "Update a vault I already have" and
choose a vault saved in walkthrough 3 or 4.

Check: is it clear that the CSV file holds passwords in clear and must be deleted, and that a file received from
somebody else must never be updated?

### When the English text changes

The build says which translations are behind. In a language other than French, the screen shows the new English
sentence until somebody translates it: an old safety advice could have become wrong. Nobody is blocked.

To catch up: run the command of step 4, and for each `behind the English text`, copy the new sentence into `en` and
correct `text`. For keys that are new, add them with their `en` and `text`.

### French

French is maintained by the author of Kinlight, and is complete at all times: a French text missing or behind stops the
build. Whoever changes an English text changes the French one in the same commit. Its words: coffre (vault), fiche
(entry), titulaire (owner), bénéficiaire, phrase de passe (passphrase), mot de passe (password), code d'invitation,
mots de contrôle. The languages held to this are listed
in `COMPLETE`, in `xtask/src/strings.rs`.

## Translating the web site (user guide and assistants)

This part is written for somebody who has never used Git. Everything can be done in a web browser. The example
translates into Polish; replace `pl` with your language.

### What there is to translate

The web site has one rule: **a part of the site is a folder, and inside it there is one folder per language.** You copy the
`guide/en` folder to `guide/pl`, and what you translate of `assistants/en` to `assistants/pl`, with the same names.

```text
website/
  guide/en/  owner.md, ...    the pages of the user guide, in English
  guide/pl/  owner.md, ...    yours
  assistants/
    en/  index.md, tour.md    the list and the 360 degree tour, in English
         phone_orange_fr/     one assistant ("fr" is its country, France, not a language)
           index.md
           images/
    pl/                       yours, with the same names
```

| What | English file (never change it) | Your Polish file (you create it) |
|---|---|---|
| A page of the user guide | `website/guide/en/owner.md` | `website/guide/pl/owner.md` |
| The home page | `website/guide/en/index.md` | `website/guide/pl/index.md` |
| The list of the assistants | `website/assistants/en/index.md` | `website/assistants/pl/index.md` |
| The 360° tour | `website/assistants/en/tour.md` | `website/assistants/pl/tour.md` |
| One assistant | `website/assistants/en/phone_orange_fr/index.md` | `website/assistants/pl/phone_orange_fr/index.md` |

You do not have to translate everything. One page or one assistant alone is welcome. A page that you did not translate
shows in English.

### Before you start

- You need a [GitHub](https://github.com) account. It is free.
- Open an [issue](https://github.com/40tude/kinlight/issues) titled, for example, "Polish: the assistant for Orange".
  Nobody else then does the same work, and you learn whether the English text is about to change.
- **A second person who reads Polish must review your work.** Look for one now, or write in your issue that you need one.
- The code of a language on the web site has **two letters**: `pl`, `fr`, `it`. (The screens of the application use
  `pl-PL`: that is another file.)

### Prepare before you translate

Do this before the first sentence, and write it in your issue, so that your reviewer agrees **before** you write
thousands of words. Changing one word afterwards means reading every page again.

#### 1. The words

Start from the screens in your language, `web/strings.<code>.json`: their words are already chosen and reviewed. Then
choose the words that only the web site uses. Here is what was decided for French, as an example:

| English | French | Note |
|---|---|---|
| vault / file | coffre / fichier | From the screens |
| entry | fiche | From the screens |
| owner | titulaire | From the screens. The menu of the site said "Propriétaire": one person must have one name everywhere |
| beneficiary | bénéficiaire | From the screens |
| passphrase / password | phrase de passe / mot de passe | From the screens. Never the same word for both |
| invitation code / control words | code d'invitation / mots de contrôle | From the screens |
| email | courriel | A screen already said it; "e-mail" was the other choice |
| digital legacy vault | coffre d'héritage numérique | "vault" stays « coffre », as on the screens |
| For the people you love | Pour ceux que vous aimez | The title of the home page: agree on it with your reviewer |
| your loved ones | vos proches | |
| Good practices / Questions and answers | Bonnes pratiques / Questions et réponses | |
| Q&A (in the menu) | Q&R | Short: the menu has two lines only, and cuts long words on a phone |
| I own this vault | C'est mon coffre | A title said aloud, not word for word |
| tap (iPhone) | toucher | The word of Apple in French |
| online assistant | assistant en ligne | |
| to draw (words) | tirer au sort | |
| recovery codes / sign-in codes | codes de secours / codes de connexion | |
| password manager / spreadsheet | gestionnaire de mots de passe / tableur | |
| trash / USB key | corbeille / clé USB | |

#### 2. The style

Choose once. For French: the formal "you" (vous), quotation marks « », a space before `: ; ? !`, and no word that
guesses whether a person is a woman or a man.

#### 3. What to check

- **Are the screens translated?** If `web/strings.<code>-<COUNTRY>.json` does not exist, keep the English names of the
  buttons, or translate the screens first.
- **One word everywhere:** the screens, the menu (`website/_data/i18n/<code>.yml`) and the pages. Read the menu file even
  if it already exists.
- **The words of the screenshots:** the four `shot_` lines of your menu file (step 2).
- **Names in other software.** The guide names menus and buttons of Excel, LibreOffice, Numbers and Shortcuts (iPhone).
  Use the names that this software shows in your language. Look on a real one; when you cannot, say in the pull request
  which names you did not check.
- **Sentences that your translation makes false**, such as "This guide in French" in the ideas for the future: report
  them in your issue.
- **A reviewer:** find one now.
- **A preview:** can you run it on your computer (step 4)? If not, say so in the pull request.

### Step 1: make your copy of the project

1. Open https://github.com/40tude/kinlight and press **Fork**, then **Create fork**. You now have your own copy. You
   cannot break anything.
2. In your copy, press the button that says **main**, type `feat/localization_PL`, and choose **Create branch**. A
   branch is a place for your changes, apart from the rest.

### Step 2: add your language (only once per language)

If `website/_data/i18n/pl.yml` exists, go to step 3.

1. Open `website/_data/i18n/en.yml` and press the button **Copy raw file**.
2. Go back to the first page of your copy, check that your branch is shown, then **Add file**, **Create new file**.
3. In the name box, type `website/_data/i18n/pl.yml`. Each `/` makes a folder.
4. Paste, and translate **what is after each colon**. Never change what is before it.

```yaml
name: Polski                 # was: name: English
home: Strona główna          # "home" stays, "Home" is translated
country: "Kraj:"             # keep the quotation marks when the text holds a colon
```

`name` is the name of your language, written in your language. Press **Commit changes**, which saves the file.

The four lines that start with `shot_` are what is typed in the screenshots of the guide: a made-up entry. Translate
them, and use **the same words** in the example of the page `owner.md`. Keep the quotation marks; `\n` starts a new
line.

### Step 3: translate a page or an assistant

1. Open the English file and press **Copy raw file**.
2. **Add file**, **Create new file**, type the name of your file from the table above, and paste.
3. Fix the header, then translate the text.
4. **Commit changes**.

#### The header

The header is the part at the top, between the two lines `---`.

**For an assistant**, keep these four lines only:

```yaml
---
title: "Orange: odzyskaj swoją linię"
description: "Translate this sentence."
last_modified_date: 2026-12-30 18:00:00   # today, the time you write
translated_from: 2026-12-29 10:00:00      # copy last_modified_date of the English file
---
```

`translated_from` says which English version you translated. When the English page changes, yours shows a banner that
says so. The other lines (`category`, `country`, `checked`...) are read from the English file: remove them.

**For a page of the user guide, the list of the assistants and the tour**, keep `title` (translated) if there is one
and `sheet: true` if it is there. Add the same two dates as for an
assistant: `last_modified_date` (today) and `translated_from` (copy `last_modified_date` of the English file).

**If you work with Git on your computer** rather than in the browser, turn on the hook of the project, once per clone:

```powershell
git config core.hooksPath .githooks
```

At each commit, it then writes `last_modified_date` in the pages that you commit. It does not choose `translated_from`
for you: copy it by hand. (It sets it only when the English page is part of the same commit.) In the browser, there is
no hook: write both dates yourself.

#### The text

| Translate | Never change |
|---|---|
| Titles, sentences, lists | The signs of the layout: `#`, `*`, `-`, `1.`, `|` |
| The description of an image, `alt="..."` or `![...]` | File names, `file="..."`, web addresses |
| The words between `[...]` in the blocks to copy | `<a id="...">`, `class="..."`, `markdown="1"` |
| The text inside the blocks between three backquotes | The three backquotes themselves |
| The `alt="..."` of `{% include shot.html ... %}` and `{% include pic.html ... %}` | The rest of that line |
| | The marks `{: ... }`, on their own line such as `{: .step}` or right after a link such as `{:target="_blank" rel="noopener"}`, and everything from `<script>` to `</script>` |

- Buttons and words of Kinlight: use **exactly** those of the screens in your language
  (`web/strings.pl-PL.json`). If the screens are not translated, keep the English names of the buttons.
- Keep the warnings as strong as in English. "Never" is not "you should avoid".
- The prefix of a title to copy (`Phone -`) is translated, the same way in every assistant: `Telefon -`.
- Put no real password, phone number, name or address anywhere.

#### Links and images

**Change none of them.** Your file is as deep in the folders as the English one, so `](owner.html)`,
`](../../assets/art/family.svg)` and `file="steps.png"` work as they are. A link to a page that nobody translated
leads to the English page.

One thing to add, the **names of the anchors**. Some links point to a place in a page, such as
`good_practices.html#owner`. That name comes from the English title "Owner": once you translate the title, the place is
lost, and the link lands at the top of the page. So, under each translated title that a link points to, add a line with
the English name:

```markdown
## Titulaire
{: #owner}
```

To find them, search the English pages for `#` in the links. Today: `## Owner` and `## Beneficiary` in
`good_practices.md` and `qa.md`. A place written `<a id="..."></a>` needs nothing: keep that line.

#### Images and diagrams

**You have nothing to draw and nothing to capture.**

- The drawings hold no words.
- The screenshots of the user guide are taken by a script, in your language, from your screens and your `shot_`
  words. The author of Kinlight runs it after your work is merged; until then your pages show the English pictures.
- The diagrams of the assistants use numbers, explained by the text under them: translate that text.
- The images of an assistant are taken from the English folder. **Do not copy them.**
- The decision tree of the tour holds no word: translate the numbered list under it, and keep its link targets
  (`computer_owner/`, `#phone_lines`) as they are.

You **may** give your own picture when one holds words that the script does not take: the two captures of Excel
(`website/guide/en/images/manual/`), or a capture of an assistant.

1. Give it the same name. PNG or WebP, 500 KB at most.
2. GitHub uploads into an existing folder only. Create it first: **Add file**, **Create new file**, name it
   `website/guide/pl/images/manual/.gitkeep` (an empty file that just holds the folder), and **Commit changes**. Then open that
   folder, **Add file**, **Upload files**, and drop your image.
3. The page needs no change: your image is shown in your language, the English one everywhere else. For an assistant,
   the folder is `website/assistants/pl/<name>/images/`.

Hide every real number, name and address before you upload a capture.

#### Example: translating an assistant

Piotr translates `phone_orange_fr` into Polish. The English assistant shows captures of the French web site of Orange.
Piotr has no Orange account, and these captures are good enough.

- **In the browser:** create `website/assistants/pl/phone_orange_fr/index.md`, paste the English text, translate it.
  Create no `images` folder.
- **On a computer:** copy the folder `assistants/en/phone_orange_fr` to `assistants/pl/phone_orange_fr`, **delete the
  copied `images` folder**, translate `index.md`. A copied image left there would hide the English one, and stay old
  when the English one changes.

The Polish page then shows the Polish text and the French captures. If Piotr later makes one capture again, say
`steps.png`, only that file goes into `pl/phone_orange_fr/images/`; the other images stay the English ones.

### Step 4: check

Read your page once on GitHub: open your file, it shows the text laid out. Links and images do not work there.

- [ ] Nothing is left in English, except names of products.
- [ ] No link and no image was changed.
- [ ] Every link that ends with `#something` lands on the right place.
- [ ] The header holds what is said above.
- [ ] No real data.

To see the real page, install [Docker Desktop](https://www.docker.com/products/docker-desktop/), download your branch
(**Code**, **Download ZIP**), unzip it, and follow [website/README.md](../website/README.md), "Preview on your computer".
Then choose your language in the list at the top right, click every link, and look at the page in a narrow window, as on
a phone. If you cannot do this, say so in your pull request: it is fine.

### Step 5: send your work

1. In your copy, press **Contribute**, then **Open pull request**. A pull request asks to take your changes into
   Kinlight.
2. Check the four names: `40tude/kinlight`, `main`, your copy, `feat/localization_PL`.
3. Title: `feat: add Polish assistant for Orange`. In the description, say what you translated, whether you saw it in a
   preview, whether an AI helped, and who reviews.
4. Press **Create pull request**.

To correct something afterwards, change your files in the same branch: the pull request follows.

### The web site with an AI

An AI may translate for you. It needs to read the files of the repository and to run commands on your computer, as a
coding assistant does. Do step 1, get your branch on your computer with Git (see
[step 1 of the screens](#step-1-get-the-code-and-create-your-branch)), then paste this prompt, with your language and
your code:

```text
You are helping me translate the web site of Kinlight into <LANGUAGE> (code <xx>).
Read docs/LOCALIZATION.md first and follow "Translating the web site" step by step.
The French pages in website/guide/fr/ are an example.
- Translate the user guide only, not the assistants.
- Before translating, propose the glossary, list what you need me to check,
  and wait for my approval.
- Create or change files under website/guide/<xx>/ and website/_data/i18n/<xx>.yml only.
  Never change an English page.
- Use exactly the names of the buttons of web/strings.<xx-XX>.json.
- Check every link, image and anchor on the built site, and each page at 360 px.
- Tell me which names of other software you could not check.
- Report every place where the document was unclear or missing something.
- Do not commit or push. I read everything first.
```

The translation is yours: read every page before you open the pull request, and say there that an AI translated. An AI
never counts as a reviewer.

### For the reviewer

In the tab **Files changed**, open the English file beside the translation. Comment on a line with the `+` that appears
at its left. Read first the steps to copy and the warnings. Then **Review changes**, **Approve**, and say what you read.
A text changed after your approval is approved again. An AI never counts as a reviewer.

### When the English page changes

Your page shows a banner. Change your text, then set `translated_from` to the new
`last_modified_date` of the English file, and your `last_modified_date` to today. Nothing is blocked meanwhile.

### French

The user guide is translated into French. No check holds it complete yet: a page behind English shows its banner.
Whoever changes an English page of the guide should change the French one in the same commit.

## Removing a language

A language that gets too many complaints is removed by deleting its file for the screens, and for the web site
`website/_data/i18n/<code>.yml` and the folders `website/guide/<code>/` and `website/assistants/<code>/`. Vaults already sent keep it; a vault updated afterwards
shows English.

## Why it works this way

Decisions and rejected options: [open/localization.md](open/localization.md) for the screens,
[open/assistants.md](open/assistants.md) for the web site.
