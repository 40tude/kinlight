# Online assistants and translations of the web site

Status: open

## History

* 2026-12-30 : Decision tree in the tour, first two real assistants, guide `docs/ASSISTANTS.md`.
* 2026-12-29 : New tree (4 families, 22 categories), colors, drawings, scope, first text of the tour.
* 2026-12-29 : One folder per language for the assistants too; the list and the tour move there; images fall back to
  English.
* 2026-12-29 : The web site is in `website/`, the user guide in `website/guide/` (`docs/STATUS.md`).
* 2026-12-28 : Initial document: what is decided, the layout of `guide/`, the plan.

## Question

How is the web site organized so that adding an online assistant, or a translation, is only adding files? The roadmap
lines concerned are the first online assistant and the languages of the web site (`docs/open/ROADMAP.md`).

## Example

Mary is the owner. She opens "Assistants" on the web site, follows the 360° tour to list what she has to write down,
then opens the assistant of her phone carrier. A contributor who knows that carrier wrote it and sent it as a pull
request that only adds one folder. Another one later adds its Polish translation.

## What is decided (2026-12-28, `docs/STATUS.md`)

* "Assistants" ends the second line of the menu of the web site. The vault gets no link.
* Two kinds of pages: one 360° guided tour (followed first, and again later), and many specialized assistants.
* Adding an assistant is dropping one folder at the right place: nothing else to edit.
* One folder per language, English included, with the same file names (changed on 2026-12-29).
* A translation that does not exist shows the English page. One that is behind English shows a banner.
* English is the only language that an assistant must have. The guide and the screens keep their rule (French complete).
* The work starts with a skeleton that holds fake content, on the branch `feat/assistants`.

## Scope (2026-12-29)

The assistants cover what is digital. Example: a Medium subscription yes, a motorbike magazine on paper no; no
will, no paper documents. An owner may still write any entry they want.

## Layout

Changed on 2026-12-29: the same shape as the user guide, one folder per language. Example: Anna copies what she wants of
`assistants/en/` to `assistants/pl/` and translates it.

```text
website/assistants/
  README.md
  template_assistant.md
  en/                         every assistant; English is mandatory
    index.md                  the list
    tour.md                   the 360 degree tour
    images/                   images of the list and the tour
    phone_orange_fr/
      index.md
      images/
  fr/                         the same names, for what is translated
```

The list and the tour left `guide/<code>/`: all about the assistants is in one place.

## Order of the list (2026-12-29)

Three levels on screen: family, category, assistant. These are the words to use everywhere (rejected: class and
instance, category and subcategory). Example: Mary looks for her phone carrier under "Keys to everything", "Phone lines
and internet".

The tree is `website/_data/categories.yml`, in the order in which a loved one needs things. The colors: red "Start
here", orange "Important", green "Can wait".

| Family | Categories |
|---|---|
| Keys to everything | 🔴 Computers; 🔴 Phone lines and internet; 🔴 Smartphones and tablets; 🔴 Main accounts; 🔴 Email; 🔴 Sign-in and security |
| Digital life | 🟠 Cloud storage and photos; 🟠 Messaging; 🟢 Social networks; 🟢 Online subscriptions; 🟢 Websites, domains and code |
| Money and administration | 🔴 Banks and payments; 🟠 Household bills; 🟠 Insurance; 🟠 Taxes and public services; 🟠 Savings, investments and crypto; 🟢 Online shopping |
| Home and devices | 🔴 Alarms and cameras; 🟠 Home network and Wi-Fi; 🟠 NAS and backups; 🟢 Connected home; 🟢 Vehicles |

* **Where a subject goes (2026-12-30):** 1. without it, is the loved one kept out of several other things? Then "Keys to
  everything". 2. Else, choose by what the loved one wants to do. 3. One place only, dependencies written inside the
  assistant, with a link. A device is placed by what it is used for (a Ledger goes to
  "Savings, investments and crypto"), the account it uses stays where it is. The internet subscription is
  a phone line, the network in the house is not.
* **Main accounts** (Microsoft, Apple, Google, Samsung) have their own category: they block the computer, the phone
  and more. The assistants of the devices say which of them they depend on; legacy contacts are there. Gmail stays
  in "Email". Rejected: inside "Sign-in and security" (hidden); repeated under computers and phones; first.
* Every assistant about an account asks what to do with it afterwards (close, keep, transfer): no family of wishes.
* One file holds this tree. An assistant only names its category; its family follows.
* Folders stay flat inside a language: moving a category changes no address.
* The list shows only the families and categories that hold an assistant. In a category, assistants are sorted by
  title. The 360° tour follows the same tree and shows all of it, with one drawing per family and one hint per category.
* Rejected: one alphabetical list; order by folder name; an order number per assistant; grouping by country; a family
  "Health" or "People and wishes" (almost nothing digital); a color without its word; a color per assistant; one drawing
  per category.

## Names of the folders (2026-12-29)

`subject_provider`, lower case, with the country code only when the assistant depends on a country, so that folders
about one subject sit together: `phone_orange_fr`, `phone_orange_es`, `authenticator_microsoft`, `wifi_home`. The
name is the address of the page: it does not change after publication. Rejected: free names (`AA_Orange`);
`provider_subject` (subjects scattered); the category in the name; a country code on every name.

## Template of an assistant (2026-12-29)

Example: somebody who knows a phone carrier copies `template_assistant.md` and fills it. The tour has its own shape.

```markdown
---
published: true
title: "Orange: get your phone line back"
description: "What your family needs to keep your number."
category: phone_lines                    # its family follows
country: FR                              # removed when no country
author: GitHub name
date: 2026-12-29 10:00:00                # creation
last_modified_date: 2026-12-29 10:00:00  # always written in the file
checked: 2026-12-29                      # facts last checked
---
## Why it matters
## What to collect
## Copy into your vault
### Title
Phone - [name of the phone]
### Procedure
### Notes
## Sources
```

* Every section is mandatory. "What to collect" is the list of what to gather, on paper, never a password; each line
  matches a `[...]` to fill in the vault.
* The title proposed for the entry starts with the prefix of its subject (`Phone -`, `Bank -`, `Wifi -`), the same for
  all assistants of a subject: the owner searches it and ticks them all for one person.
* `last_modified_date` is a field of the file, not only computed at publication. `checked` stays apart: fixing a typo
  checks no fact.
* Language and layout are not written by the author.
* Rejected: a free article; a form on the site; optional sections; `TEL-` prefixes.
* Who fills `last_modified_date`: the `pre-commit` hook of the author on their computer; a contributor by hand. The
  check of pull requests refuses a file that changed while its date did not. Rejected: the hook alone (a contributor
  does not have it); a robot that writes in the pull request (it needs to write on a stranger's branch).

## Images and diagrams (2026-12-29)

Example: an assistant shows a capture of a customer area, with a real phone number and French text.

* Optional, in `images/` next to `index.md`, PNG or WebP, 500 KB at most, with a description (alternative text) that is
  translated with the page. A diagram is an image like any other (drawio, exported as PNG).
* A diagram holds numbers rather than words, with the legend under it, so that nothing is redrawn per language.
* Written `{% include pic.html file="x.png" alt="..." %}`. A translation shows its own image of the same name, else the
  English one: Piotr translates the Orange assistant into Polish, copies no image, and the captures of the French site
  show. Cost: not the Markdown form, so the image does not show when the file is read on GitHub.
* Rejected: images copied in each language (they grow with each language and stay old); one `images/` folder outside the
  languages.
* No real data (numbers, addresses, names). Only drawings and captures of one's own, no logo alone.
* Rejected: SVG (it can hold code that runs on the domain when the image is opened alone); Mermaid (needs a script);
  no images; images hosted elsewhere.

## Decision tree of the tour (2026-12-30)

Example: Mary's son has neither her computer nor her phone. The tree sends him to another computer, then to a new SIM
card, then to the code application, which the SIM card does not bring back.

* In "Keys to everything", under its drawing: the goal in a few lines, the tree, its numbered legend.
* Goal: be at a computer, able to sign in and to confirm the second step with a phone.
* The drawing holds pictograms and numbers, no word: one image for all languages.
* Number 1 leads to `computer_owner`, 2 to `computer_other`; a broad subject leads to a category.
* Then `computer_windows` and `computer_mac` for the details.
* Rejected: publishing later; boxes full of text (unreadable on a phone); questions that both lead to the same place;
  one assistant per pair of carrier and phone.

## Choice of the language (2026-12-29)

The web site behaves as the vault. Example: Jeanne reads French only and arrives on the English home page.

* A drop-down list at the top right holds every language of the site, each written in its own language.
* The language of the browser is followed; a choice made in the list is remembered on the device.
* A page that is not translated shows in English, and the language stays chosen for the next pages.
* It takes a small script, which contacts nothing and follows nobody. Without scripts, the site reads in English.
* A new language is one line in a data file, plus the translated pages.
* Rejected: a list without script (no detection, the choice is lost); detection without a list; "EN | FR".

## Plan

| # | Step |
|---|---|
| 1 | Settle the open points below, one by one |
| 2 | Write in `docs/DEVELOPERS.md` what will be built and why |
| 3 | Languages: `i18n/` folders, choice of the language in the menu, fall back to English, tried on one existing page |
| 4 | "Assistants" page and tour, two fake assistants (`phone_orange_fr` in English and French, `authenticator_microsoft`), list built by Jekyll |
| 5 | Add a third one, `wifi_home`, to check that its folder is enough |
| 6 | Preview with the Jekyll image of GitHub (`website/README.md`), then tries by the author |
| 7 | Later, after the skeleton: checks on pull requests, instructions for contributors, real content, merge |

Merged into `main` on 2026-12-29 with the fake pages, decided by the author: there is no user outside the testers.

Steps 2 to 5 are done (2026-12-29). Checked with the Jekyll image of GitHub and in a browser: the list builds itself,
`wifi_home` needed its folder only, images show from a translated page, the language of the browser and the choice in
the list are followed, the banner shows on an old translation.

Choices made while coding, to confirm:

* The names of the families and categories are in `website/_data/i18n/<code>.yml`, so that a new language is one file.
  `website/_data/categories.yml` holds the tree only.
* `translated_from` holds the `last_modified_date` of the English page, not a fingerprint as noted for the guide:
  Jekyll cannot compute one.
* The `relative-links` plugin that GitHub turns on is disabled: it rewrote the paths of the images.

Settled on 2026-12-29: on a phone, the French menu was cut ("Accu...", "Propriéta...") because the list of languages
took room on its first line. The list now sits in a header of its own, with the logo and the name, as in the vault
(`docs/STATUS.md`).

The French tour (`fr/tour.md`) is written once "Keys to everything" is stable, not necessarily complete (2026-12-29).
Until then a French reader gets the English page.

Before `0.1.0`: remove or finish the fake assistants.

## Open points

1. Settled: order of the list and names of the folders, see above.
2. Settled: template of an assistant, see above.
3. Settled: images and diagrams, see above.
4. Settled: choice of the language, see above.
5. Contributions, after the skeleton: checks, review, license, out of date assistants.
6. Content, after the skeleton: the first real assistants, checked facts, legal warning, what `0.1.0` needs.

## Options

Layout of the translations:

* **Next to the English file** (`owner.fr.md`): hundreds of files mixed in one folder with many languages.
* **One folder per language in each assistant** (chosen on 2026-12-28, replaced): a translator visits every assistant.
* **One tree per language** (chosen on 2026-12-29): as the user guide, one place for a translator, one folder to remove
  with a language. Cost: renaming or removing an assistant touches every language.
* **One file per assistant, images outside the languages**: an assistant would not be one folder.
* **A folder `topics/` for the assistants, beside `home/` and `tour/`**: not the shape of the guide.

## Decision

Open points above still to settle.
