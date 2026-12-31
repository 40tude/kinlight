---
published: true
title: "Provider: what the assistant helps with"
description: "One sentence for the reader."
category: phone_lines                    # one of website/_data/categories.yml
country: FR                              # remove the line when no country
author: your GitHub name
date: 2026-12-29 10:00:00                # creation
last_modified_date: 2026-12-29 10:00:00  # set at each commit by the hook; without it, by hand
checked: 2026-12-29                      # day you checked the facts
---

<!--
TWO RULES. AN ASSISTANT THAT BREAKS ONE OF THEM IS NOT ACCEPTED.

1. AT LEAST ONE **TODO:**
   An assistant holds at least one thing for the owner to do, written "**TODO:** ..." in the text of the page
   (not inside a ```text block, where bold does not show). With nothing to do, it has no reason to exist.

2. KEEP, TRANSFER OR CLOSE
   The assistant helps the owner decide what becomes of the account or digital service: keep it, transfer it or
   close it. If it is kept, the owner says whether it is paid or free. If it is paid, the owner writes how the
   payment and the renewal go on: which card, which bank account, when.
-->

<!--
Copy this file to website/assistants/en/<subject_provider>[_<country>]/index.md, for example en/phone_orange_fr/.
Every section is mandatory. No title with "#": the page shows the one of the header.
Images: PNG or WebP, 500 KB at most, in the images/ folder next to your index.md. No real data. Show one with
this line, and a description (not the Markdown ![...](...) form):
{% raw %}{% include pic.html file="x.png" alt="What the image shows" %}{% endraw %}
Date: with the hook (git config core.hooksPath .githooks), last_modified_date is written at your next commit.
Without it, for example on the web site of GitHub, change it yourself.
Translation: see docs/LOCALIZATION.md, "Translating the web site".
-->

<h2 align="center"><span style="color:#F87115"><b> 🚧 This post is under construction 🚧</b></span></h2>


## Why it matters

## Keep, transfer or close

**TODO:** decide what becomes of this account, and write your choice in the entry:

- **Keep** it, when your family still needs it: say why.
- **Transfer** it, when someone else takes it over: say who.
- **Close** it, when nobody needs it: say what to save first.

**TODO:** if you keep or transfer it, write whether it is **free** or **paid**. If it is paid, write:

- the price and how often it is charged;
- the next renewal date, and whether it renews by itself;
- what pays it: which card (its bank and last four digits), which bank account (for a direct debit) or which other
  account (PayPal, app store);
- what your family has to do so that the payment goes on after that card or account is closed.

Never write a full card number.

## What to collect

On paper, never a password. One line for each `[...]` of the procedure.

- [...]
- What to do with the account afterwards: keep, transfer or close.
- If it goes on: free or paid. If paid: price, renewal date, and the card, bank account or other account that pays.

## Copy into your vault

### Title

```text
Phone - [name of the phone]
```

### Procedure

```text
[One step per line.]
```

### Notes

```text
Afterwards: [keep, transfer to (name) or close this account]
Cost: [free, or price and how often]
Renewal: [date, automatic or not]
Paid by: [card (bank, last four digits), bank account (direct debit) or other account]
To go on paying: [what to do]
[...]
```

## Sources
