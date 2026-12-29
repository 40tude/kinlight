# Online assistants and translations of the web site

Status: open

## History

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
* English stays where it is. Translations go in `i18n/<code>/`, next to the English file, with the same file name.
* A translation that does not exist shows the English page. One that is behind English shows a banner.
* English is the only language that an assistant must have. The guide and the screens keep their rule (French complete).
* The work starts with a skeleton that holds fake content, on the branch `feat/assistants`.

## Layout

Changed on 2026-12-29: one folder per language, English included, then `guide/` became `website/`, with the pages of the
guide in `website/guide/` (`docs/STATUS.md`).

```text
website/
  guide/en/  fr/                  the pages of the guide, assistants.md (the list) and tour.md, per language
  assistants/
    phone_orange_fr/
      images/                     optional, shared by all languages
      en/index.md                 English, mandatory
      fr/index.md
    authenticator_microsoft/
      en/index.md
```

## Order of the list (2026-12-29)

Three levels on screen: family, category, assistant. Example: Mary looks for her phone carrier under "Keys to
everything", "Phone lines and internet".

| Family | Categories |
|---|---|
| Keys to everything | Phone lines and internet; Sign-in and security; Computers and smartphones |
| Digital life | Email and messaging; Cloud storage and photos; Domains and hosting; Social networks; Software subscriptions |
| Financial and administrative | Banking and investments; Insurance contracts; Tax and administrative accounts; Recurring payments |
| Physical assets | NAS and backup devices; Vehicles; Connected home equipment |
| Personal transmission | Beneficiaries identified; Important contacts; Personal instructions; Documents and procedures |

* One file holds this tree. An assistant only names its category; its family follows.
* Folders stay flat: moving a category changes no address.
* The list shows only the families and categories that hold an assistant. In a category, assistants are sorted by
  title. The 360° tour follows the same tree and shows all of it.
* Rejected: one alphabetical list; order by folder name; an order number per assistant; grouping by country.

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

* Optional, in `images/` of the assistant, PNG or WebP, 500 KB at most, with a description (alternative text) that is
  translated with the page. A diagram is an image like any other (drawio, exported as PNG).
* A diagram holds numbers rather than words, with the legend under it, so that nothing is redrawn per language.
* A translated image is `<code>/images/<same name>`, written `images/x.png` in the page instead of `../images/x.png`.
* No real data (numbers, addresses, names). Only drawings and captures of one's own, no logo alone.
* Rejected: SVG (it can hold code that runs on the domain when the image is opened alone); Mermaid (needs a script);
  no images; images hosted elsewhere.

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
* **One tree per language** (`website/guide/fr/...`, noted earlier for the guide): an assistant is spread over many folders.
* **`i18n/<code>/` next to the English file** (chosen): an assistant stays in one folder, English stays visible. Cost:
  longer paths from a translated page to the images.

## Decision

Open points above still to settle.
