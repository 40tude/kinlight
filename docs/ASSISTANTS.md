# Online assistants

This guide is for somebody who arrives in the project and wants to understand the assistants, or to write one. You do
not need to program: an assistant is a text file.

- [What an assistant is](#what-an-assistant-is)
- [Who reads what](#who-reads-what)
- [The tree: family, category, assistant](#the-tree-family-category-assistant)
- [Where the files are](#where-the-files-are)
- [Write your first assistant](#write-your-first-assistant)
- [The parts of an assistant](#the-parts-of-an-assistant)
- [Facts and sources](#facts-and-sources)
- [Images](#images)
- [The 360 degree tour and its decision tree](#the-360-degree-tour-and-its-decision-tree)
- [How the site is built](#how-the-site-is-built)
- [Not done yet](#not-done-yet)

Why things are this way, with the rejected options: [open/assistants.md](open/assistants.md) and [STATUS.md](STATUS.md).

## What an assistant is

Kinlight is a vault: Mary writes in it what her son will need if something happens to her. The hard part is not the
vault, it is knowing **what to write**. An assistant is a web page that answers that for one subject.

Example: Mary opens "Open your computer". The page tells her why it matters, what to collect on a sheet of paper, and
gives her the text to copy into an entry of her vault, with blanks such as `[user name]` to fill in.

Three rules follow from this:

- **Nothing secret is typed on the site.** The page proposes text; Mary writes the passwords in her vault only.
- **Her son never needs the site.** Everything he needs is copied into the vault, which works offline, for decades.
- **It covers what is digital only:** an account, a device or a file. A will or a paper contract is out.

What the owner has to do starts with **TODO:**, in capitals and in bold, as in the comments of a program:
`**TODO:** create an entry...`. Not "To do". A translation may use its own word, also in capitals and bold.

Every written assistant follows two rules:

- **At least one TODO:**. With nothing for the owner to do, the page has no reason to exist. An announced page (see
  below) is not written yet.
- **Keep, transfer or close**: the page helps the owner decide what becomes of the account or digital service. If it
  goes on, the owner writes whether it is free or paid, and if paid, how the payment and the renewal go on (which
  card, which bank account, when). Never a full card number.

An assistant may be **short**. One page on one subject is better than a long one that nobody finishes.

## Who reads what

| Reader | Reads | On |
|---|---|---|
| The owner (Mary) | the assistants and the tour | the web site |
| The loved one (her son) | the entries that Mary wrote | the vault |

So the text of the page speaks to the owner ("your computer"), and the text **to copy into the vault** speaks to the
loved one ("Do not reset this computer").

## The tree: family, category, assistant

Three levels, and these are the words to use everywhere:

```text
Keys to everything                 family
  Computers                        category, "Start here"
    Open your computer             assistant
    Use another computer           assistant
  Phone lines and internet         category, "Start here"
    ...
```

- There are four families, in `website/_data/categories.yml`, in the order in which a loved one needs things.
- Each category has a priority: `start` (red, "Start here"), `important` (orange), `later` (green, "Can wait").
- **Where does my subject go?**
  1. Without it, is the loved one kept out of several other things? Then "Keys to everything" (email included).
  2. Else, what does the loved one want to do? Choose the family, then the category. Do not sort by technology.
  3. One place only. What your assistant depends on is written inside it, with a link.

  Example: GitHub asks for an email and a phone, but it only gives access to code, so it is not a key to everything.
- **A device is placed by what it is used for.** Example: a Ledger looks like an encrypted USB stick, which is in "NAS
  and backups", but the family wants to get the crypto money back: it goes to "Savings, investments and crypto".
- **One short page per intention**, even for one company: the Microsoft account goes to "Main accounts", "keep or stop
  Microsoft 365" to "Online subscriptions", "get the files of OneDrive back" to "Cloud storage and photos". The pages
  link to each other instead of repeating the sign-in.
- The names of the families and categories are in `website/_data/i18n/<code>.yml`, one file per language.
- Inside a category, assistants are sorted by title.

## Where the files are

```text
website/
  _data/categories.yml             the tree: families and categories
  assistants/
    template_assistant.md          copy this to start
    assets/                        working files, such as the drawing of the decision tree
    en/                            every assistant, in English
      index.md                     the list, built by itself
      tour.md                      the 360 degree tour
      images/                      the images of the tour
      computer_owner/index.md      one assistant: one folder
    fr/                            the same names, for what is translated
```

The name of a folder is `subject_provider`, in lower case, with a country code only when the assistant depends on a
country: `phone_orange_fr`, `authenticator_microsoft`, `computer_owner`. **It is the address of the page: never rename it
after publication.**

## Write your first assistant

Example: you know Free, a French phone carrier.

1. Check the list on the web site: maybe somebody wrote it. Choose the category, here `phone_lines`.
2. Copy `website/assistants/template_assistant.md` to `website/assistants/en/phone_free_fr/index.md`.
3. Fill the header (the lines between `---`):

   | Line | What to write |
   |---|---|
   | `title` | What the page helps with, short |
   | `description` | One sentence for the reader |
   | `category` | An `id` of `website/_data/categories.yml` |
   | `country` | `FR` here. Remove the line when the subject depends on no country |
   | `author` | Your GitHub name |
   | `date`, `last_modified_date` | Today. See below for later changes |
   | `checked` | The day you verified the facts |

4. Fill every section, described below. Write in US English, even when the subject matters to one country only.
5. Look at it on your computer: [website/README.md](../website/README.md), "Preview on your computer".
6. Open a pull request (a proposal of change on GitHub). It adds one folder: **you edit no list and no menu**, the page
   appears by itself.

`last_modified_date`: once per clone, run `git config core.hooksPath .githooks`, and the date is written at each commit.
Without it, for example on the web site of GitHub, change it by hand.

To translate an assistant: [LOCALIZATION.md](LOCALIZATION.md), "Translating the web site".

## Announce an assistant

To say that a page will come, publish it with its header, the "under construction" banner, one sentence on what it will
tell, and the empty sections. **Leave out the line `checked`**: nothing has been checked, so no date shows. Example:
`wallet_ledger`.

## The parts of an assistant

All are mandatory, so that a reader always finds the same page.

| Section | Holds | Tip |
|---|---|---|
| Why it matters | What the family loses without it | A concrete case, three or four lines |
| Keep, transfer or close | The choice the owner has to make, then the payment of what goes on | Two **TODO:** lines, ready in the template |
| What to collect | The list to gather **on paper** | One line per `[...]`. Never a password. Includes the choice and the payment above |
| Copy into your vault: Title | The title of the entry | Starts with the prefix of the subject (`Computer -`, `Phone -`), the same in all assistants of a subject: the owner searches it and ticks them all for one person |
| Copy into your vault: Procedure | The steps for the loved one, one per line | Short sentences, in the order of the actions |
| Copy into your vault: Notes | What has no place elsewhere | The vault shows plain text only: no link, no image, no formatting |
| Sources | The official pages you read | Links |

A password goes in the field "Password" of the entry, never in the notes or the procedure text of your page.

## Facts and sources

A wrong step can erase a computer. So:

- Read the official page of the publisher (Microsoft, Apple, the carrier), and cite it under "Sources".
- Write in `checked` the day you read it. Fixing a typo does not change it.
- What you could not verify, leave it out, or say on the page that it is not verified.
- No real data anywhere: no real number, address, name or password.

## Images

Optional. PNG or WebP, 500 KB at most, in the `images/` folder next to your `index.md`. Show one with this line, not
with the Markdown `![...](...)` form:

```liquid
{% include pic.html file="steps.png" alt="Three steps, numbered 1 to 3" %}
```

A translation shows its own image of the same name if there is one, else the English one. So draw **numbers rather
than words**, and put the legend in the text: nobody has to redraw anything.

## The 360 degree tour and its decision tree

The tour (`en/tour.md`) shows the whole tree, empty categories included, so that the owner gets ideas. Under its first
lines, `{% include family_toc.html %}` links to each family: the links are built from the tree, never typed.

Under its drawing, each family states its goal, then shows a decision tree. Both are written in `en/tour.md`, between
`{% capture <family> %}` and `{% endcapture %}`. Only "Keys to everything" is written so far: the other families hold
placeholders.

In the family "Keys to everything", a decision tree shows where a loved one starts. The goal: **be at a computer, able
to sign in, and able to confirm the second step with a phone.** Without the owner's computer, use another one; without
their phone, set up another one with their number.

```text
Their computer?   yes: 1    no: 2
Their phone?      yes: 3    no: 4, then 5
then 6, then 7
```

| Number | Leads to |
|---|---|
| 1 | the assistant `computer_owner` |
| 2 | the assistant `computer_other` |
| 3 to 7 | a category, further down the tour: the subject is broad, the owner chooses their case |

To change it:

1. Edit `website/assistants/assets/keys_where_to_start.drawio` with [draw.io](https://www.drawio.com/).
2. Export it, from the root of the repository:

   ```powershell
   & "$env:LOCALAPPDATA\Programs\draw.io\draw.io.exe" -x -f png -s 1.5 -b 10 --theme light `
     -o website/assistants/en/images/keys_where_to_start.png website/assistants/assets/keys_where_to_start.drawio |
     Out-Null
   ```

3. The legend is the numbered list in `en/tour.md`, between `{% capture keys %}` and `{% endcapture %}`. Change the
   drawing and the list together, in every language that has the tour.

The drawing holds no word, so one image serves every language.

## How the site is built

GitHub builds the site with Jekyll, which turns text files into web pages. Nothing is registered anywhere:

- `_includes/assistant_list.html` walks all the pages under `assistants/en/` that have a `category`, and sorts them into
  the tree. The list (`index.md`) shows only what holds an assistant; the tour shows everything.
- A category gets an anchor from its `id` (`#phone_lines`), so a page can link to it.
- The tour passes one block per family to that include, which puts it under the drawing of the family.
- The language of a page comes from its folder (`en/`, `fr/`). A missing translation shows the English page. One that is
  older than the English page shows a banner.

The rest of the site (header, menu, choice of the language): [DEVELOPERS.md](DEVELOPERS.md), "Languages and online
assistants".

## Not done yet

- No automatic check of pull requests. A wrong `category` puts the assistant under "Not sorted" at the bottom of the
  list; a forgotten date is not seen.
- Some assistants still hold fake content, to test the layout.
- The licence and review rules for contributions are not written.
