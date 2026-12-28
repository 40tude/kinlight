# Translating Kinlight

This page is for people who add or correct a language, and for people who review a translation. It tells you everything
to do, in order. If a step is missing or wrong, that is a bug of this page: please report it.

Kinlight has two things to translate:

| What | Where | Open to translations |
|---|---|---|
| The screens of the application, that is of the vault file | `web/strings.<code>.json` | Yes |
| The user guide (the web site) | `guide/` | Not yet, see [The user guide](#the-user-guide) |

English is the reference. Every other language is translated from it.

**No language is accepted without a reviewer:** a second person who reads that language, other than the author of the
translation. A wrong translation can make somebody reveal a secret or lose their data, and the author of Kinlight
cannot read every language. See [Review](#review).

## What is never translated

- The **6 words** of a passphrase and the **4 control words**. They are English words, part of the file format.
- The invitation code, which starts with `KL1`.
- The command-line tool.
- `Kinlight`, `CSV UTF-8`, file names.

## What you need

- A GitHub account.
- Git, and Node.js to create your file.
- To try your translation on your computer: Rust, installed as described in [DEVELOPERS.md](DEVELOPERS.md), and
  `rustup target add wasm32-unknown-unknown`.

## Step 1: get the code and create your branch

Fork https://github.com/40tude/kinlight on GitHub, then:

```powershell
git clone https://github.com/<your-account>/kinlight
cd kinlight
git switch -c feat/localization_PL
```

One branch per language, named after it: `feat/localization_FR`, `feat/localization_PL`. Several translations can then
go on side by side.

## Step 2: create your file

The name of the file holds the code of the language and of a country, such as `fr-FR`, `pl-PL` or `it-IT`. A browser
set to another country of the same language, such as `fr-CA`, gets your translation too.

At the root of the repository, replace `pl-PL` with your code and run:

```powershell
node -e "const fs=require('fs');const en=JSON.parse(fs.readFileSync('web/strings.en-US.json','utf8'));const empty=v=>typeof v==='string'?'':Object.fromEntries(Object.keys(v).map(f=>[f,'']));fs.writeFileSync('web/strings.pl-PL.json',JSON.stringify(Object.fromEntries(Object.entries(en).map(([k,v])=>[k,{en:v,text:empty(v)}])),null,2)+'\n',{flag:'wx'})"
```

It never overwrites a file that exists. Each key now holds the English text in `en` and an empty `text`:

```json
"vault.save": {
  "en": "Save",
  "text": ""
}
```

That is the whole change: no list of languages exists anywhere else.

## Step 3: translate

Fill each `text`. **Never change `en` or the key.** `en` records what you translated: when the English sentence changes
later, the difference shows that your text is behind.

Start with `language.name`: the name of your language, written in your language (`Français`, `Polski`). The first
screen lists the languages with it, and nothing builds without it.

### Words to keep consistent

Before translating anything else, choose one translation for each of these, use it everywhere, and list your choices in
the pull request: the reviewer checks them first.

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

### How to speak to the reader

- If your language has a formal and an informal "you", choose one and keep it. French uses the formal one.
- Kinlight does not know whether `{name}` is a woman or a man. Turn the sentence so that no word agrees with the
  person: "{name} is removed" becomes in French "Le retrait de {name}...".
- Read each text as somebody with no technical skill, on a hard day: short sentences, everyday words.

### Names of buttons and fields

Some sentences name a button or a field between quotes, such as "Prove my identity", "Send my invitation code" or
"Visible to". Use **exactly** the words you gave to that button or field, between the quotation marks of your language.
No check can see this: read your file again.

### Marks

- `{name}`, `{count}` and the like are replaced by Kinlight. Keep them as they are. You may move them.
- `**words**` are shown in bold. Keep the two pairs of asterisks around the matching words.
- Use the punctuation and spacing habits of your language.

### Numbers and plurals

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

## Step 4: check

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

Then read your texts on the screens. Open the file that was built and choose your language in the list of the first
screen. The sample vault holds fake data; the passphrases of its people are public test values, in
`test-vectors/v1/family.expected.json`. Try at least:

- as the owner: open, add and edit an entry, import a CSV file (`test-vectors/import/`), save;
- as a beneficiary: open the vault;
- the invitation: "Send my invitation code", then "Prove my identity";
- on the blank file, built with `cargo run -p xtask -- dist`: create a vault.

Check on a narrow window, as a phone, that nothing is cut.

`app.no_script` cannot be tried this way: it shows where scripts do not run, such as the preview of an iPhone, with
every language one below the other.

Without Rust on your computer, skip this step: GitHub builds the file of your pull request. Say in the pull request
that you did not try it.

## Review

1. Open a pull request from your branch to `main`. Commit title: `feat: add Polish screens`.
2. Find a reviewer who reads your language. If you know nobody, open an issue titled "Review wanted: Polish", with the
   label `help wanted`. Without a reviewer, the language waits.
3. The reviewer may use any GitHub account. In the tab "Files changed" of the pull request, they comment on lines or
   suggest changes, then choose "Review changes", "Approve", and **say what they read**.
4. Several reviewers may share the work. The pull request is merged when every text of the screens is approved.
5. A text changed after an approval is approved again.

The same rules apply to later corrections.

### For the reviewer

You do not need to install anything. Read the English sentence in `en`, then the translation in `text`. Read the
safety texts first: they are where a mistake costs the most. Then read the rest. Check too that the names of buttons
quoted in sentences match the buttons.

### Safety texts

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

## When the English text changes

The build says which translations are behind. In a language other than French, the screen shows the new English
sentence until somebody translates it: an old safety advice could have become wrong. Nobody is blocked.

To catch up: run the command of step 4, and for each `behind the English text`, copy the new sentence into `en` and
correct `text`. For keys that are new, add them with their `en` and `text`.

## French

French is maintained by the author of Kinlight, and is complete at all times: a French text missing or behind stops the
build. Whoever changes an English text changes the French one in the same commit. Its words: coffre (vault), fiche
(entry), titulaire (owner), bénéficiaire, phrase de passe (passphrase), mot de passe (password), code d'invitation,
mots de contrôle. The languages held to this are listed
in `COMPLETE`, in `xtask/src/strings.rs`.

## Removing a language

A language that gets too many complaints is removed by deleting its file (and, later, its folder of the guide). Vaults
already sent keep it; a vault updated afterwards shows English.

## The user guide

Not open to translations yet: French comes first, at the end of the beta, and the tools for it are not written. The
rules are decided: the French guide goes in `guide/fr/`, each translated page records the fingerprint of the English
page it was made from (`translated_from`), a page that is behind says that the English one is more recent, and a missing
page leads to the English one. A guide is optional for a language: the screens alone are welcome.

## Why it works this way

Decisions and rejected options: [open/localization.md](open/localization.md).
