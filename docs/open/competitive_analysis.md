# Competitive analysis: digital legacy vaults

Status: open

## History

* 2026-12-25 : Initial document

## Question

What exists next to Kinlight, what makes Kinlight different, and what should be done about it, in which order?

This completes section 9 of `docs/SPECIFICATION.md` (research of 2026-12-10) and partly answers a question of
`docs/open/ROADMAP.md`: do French or European services handle procedures? The actions at the end are **proposals**.
Nothing here is decided.

## Summary

* Kinlight holds a real niche: one offline file, one view per person, and an owner who never knows the passphrase of a
  beneficiary. No other tool found combines the three.
* The niche is no longer empty. **OpenFirst** is a near twin and is missing from the specification.
* The main obstacles are not the cryptography. They are the iPhone detour, access without any delay, and copies that must be sent
  again by hand.
* Kinlight is in alpha, and the beta may come around the end of 2026. So the first actions are checks and
  sentences, not features.

## How reliable is this

* The network of the working session blocked the sites of the vendors. The facts come from search extracts, often of the
  vendors' own pages. **Check a price or a feature before quoting it in public.**
* No competing tool was run, and no source code was read.
* "To check" means that no clear answer was found. It does not mean "no".

## 1. Kinlight today

State: `v0.1.0-alpha.14`, fake data only.

### Capacity

| What | Limit | Advised |
|---|---|---|
| Entries | 999 | No advice given |
| Beneficiaries | 999, warning above 10 | A few: "at least 2 people in all; usually, 5 are enough" in the guide, 2 to 5 in `docs/WHY_TRUST.md` |
| Notes, per entry | 10,000 characters | |
| Procedure, per entry | 10,000 characters | |

* **Capacity is not a weakness.** 999 entries hold a whole browser export, and 10,000 characters are several printed
  pages: enough for a complete "rebuild the phone" procedure.
* It compares well: Keeper and Proton stop at 5 emergency contacts, and the free plan of Cipherwill at 5 beneficiaries.
* The bottleneck is **filling the vault**: every entry is typed by hand, because there is no import yet.
* A completely full vault is too big for email (about 30 MB for the entries alone, by calculation). An ordinary vault
  is far from it.

### Strengths

* **No service to depend on.** No server, account or subscription. Documented format, independent decoder.
* **One view per person in the same file.** All copies are identical, so a beneficiary who lost the file can use the copy of
  somebody else.
* **A careful invitation.** The passphrase is drawn on the device of the beneficiary, and 4 control words are compared by
  phone.
* **Standard cryptography and imposed passphrases.** Argon2id, AES-256-GCM, HPKE, 6 random words.
* **Honest about its limits.** Rare in this market, and a reason to trust it.

### Weaknesses

| Weakness | Consequence |
|---|---|
| iPhone and iPad: a detour to read | The file preview of Apple runs no JavaScript. The Shortcuts detour of the [Q&A](../../website/guide/en/qa.md) works to read a vault (tried on 2026-12-24), but asks for 4 actions to build. The invitation is not covered |
| Immediate access | Bob reads what Mary shares as soon as he has the new file. Many competitors add a delay or ask for a proof of death |
| Copies sent again by hand | Copies grow old, and nothing reminds the owner |
| An `.html` attachment | A common phishing vehicle: about [31% of phishing payloads in March 2026](https://www.gblock.app/articles/microsoft-q1-2026-phishing-83-billion-qr), according to a secondary source. Kinlight asks people to open one and type a secret in it |
| Lost owner passphrase | By design, nobody can edit the vault any more. Beneficiaries still read their part |
| Everything is typed twice | No import from a password manager |
| Maturity | Alpha, no independent audit, one author |

**Promise and product.** The specification justifies Kinlight by four needs. Offline export and a beneficiary with no
skills are addressed. Templates with detection of gaps are not built, and a procedure is today a numbered list.

## 2. The competitors

### A. One offline file (direct competitors)

* **[OpenFirst](https://openfirst.io/)**: one HTML file, offline, AGPL, with
  [a passphrase for each person who needs one](https://openfirst.io/how-to-use/).
  * It says **where** the secrets are and holds none: "a map, not a vault".
  * Encryption is optional, with [PBKDF2](https://github.com/mr21free/openfirst.io), weaker than Argon2id against
    graphics cards.
  * It says when a review is due, and advises a yearly dry run with an heir.
  * **Not known: does each person see different content?** This decides how unique Kinlight is.
* **[ReMemory](https://eljojo.github.io/rememory/)**: the key is split between friends (3 of 5, for example), and each one
  gets a `recover.html`. It survives the loss of a share, but hands over files, not entries.
* **Small projects**: [Legado Digital Familiar](https://github.com/andresgonzalezperez-hash/legado-digital-familiar),
  [KluisMap](https://huggingface.co/spaces/toxicdreamsnederland/kluismap-aes256-vault),
  [tw72h](https://dev.to/edward_kyoon_5eeeda14bba/zero-cloud-single-file-offline-emergency-vault-with-webcrypto-aes-256-gcm-gf256-shamir-2-of-3-3b64)
  (December 2026, key split 2 of 3). The idea is becoming common.

A tool of this group that decrypts with JavaScript should meet the same iPhone preview problem. This is a deduction, not a test.

### B. Password managers (the most dangerous competitors)

The secrets are already there, and up to date.

* **Bitwarden**: [a delay of one day or more, view or takeover](https://bitwarden.com/help/add-and-manage-trusted-emergency-contacts/). The contact needs an account.
* **Proton**: [1 to 30 days](https://proton.me/support/emergency-access), [up to 5 contacts](https://proton.me/blog/emergency-access), account needed, paid plan.
* **Keeper**: [up to 5 contacts, from no delay to three months](https://docs.keeper.io/user-guides/emergency-access), account needed.
* **NordPass**: [7 days, Premium plan](https://support.nordpass.com/hc/en-us/articles/5691777958929-How-to-give-Emergency-Access-in-NordPass), account needed.
* **LastPass**: [a delay set by the owner](https://support.lastpass.com/s/document-item?_LANG=pt_BR&bundleId=lastpass&language=en_US&topicId=LastPass%2FSet_Up_and_Manage_Emergency_Access.html), paid plan.
* **1Password**: [no legacy contact](https://www.1password.community/1password-at-home-31/legacy-if-i-die-23960), but an Emergency Kit to print.
* **Dashlane**: the sources disagree.
* **Ente** (photos, codes, documents): [7, 14 or 30 days](https://ente.com/help/locker/features/legacy/). Its
  [Legacy Kit](https://ente.com/blog/legacy-kit) is 3 printed sheets, any 2 of which are enough, with no account for the helper.

### C. Online family vaults (mostly American)

* **[Everplans](https://www.everplans.com/pricing)**: $99.99 a year. A deputy reports the death, then a
  [delay of 3 hours to 30 days](https://help.everplans.com/hc/en-us/articles/360000704303-How-do-Deputies-access-the-after-death-sections-of-my-Everplan) starts.
* **[Trustworthy](https://www.trustworthy.com/faq)**: free plan, then from $10 a month. Identity and a proof of death are checked.
* **[Prisidio](https://www.prisidio.com/plans)**: $45 a year for one person.
* **[GoodTrust](https://mygoodtrust.com/pricing)**: $149 once, with a will.
* **[Cipherwill](https://www.cipherwill.com/pricing)**: free up to 5 beneficiaries, then $40 a year. Triggered by inactivity.
* **[Eternal Vault](https://eternalvault.app/changelog/)**: $7.99 a month or $199 once. Key split between contacts.

### D. France and Switzerland

* **[Legapass](https://legapass.com/en/estate-planning-transmission/)**: free basic offer (transmission is charged), Premium from
  €5.99 a month. A bailiff controls the transmission: a legal backing that Kinlight does not have.
* **[Asfaly](https://communiques.categorynet.com/retraites/526236-le-rgpd-sarrete-au-deces-asfaly-lance-un-coffre-fort/)**:
  recent, [€1 a month](https://www.asfaly.com/conditions-generales-dutilisation-cgu-politique-de-cookies/), opened with a death certificate.
* **[Digiposte](https://www.jesauvegardemesdocuments.fr/blog/digiposte-coffre-fort-numerique-guide/)** (La Poste): an "heirs" option for documents.
* **[Willeol](https://willeol.com/)** and **[NumHerit](https://numherit.fr/)**: close positioning, prices not found.
* **[SecureSafe](https://securesafe.com/pricing)** (Switzerland): inheritance by activation code. Once the subscription has
  lapsed, [the process cannot be started](https://help.securesafe.com/faq-data-inheritance-subscription-has-expired)
  without the support team. **The best example of what Kinlight avoids.**

None was seen to put step-by-step procedures forward. This is not proof that none does.

### E. Free mechanisms of the platforms

* **Apple** Legacy Contact: [no access to the passwords of the iCloud Keychain](https://support.apple.com/en-us/102631).
* **Google** Inactive Account Manager: [data shared after 3 to 18 months of inactivity](https://security.googleblog.com/2021/10/google-protects-your-accounts-even-when.html?hl=ro).

Complements to recommend, not rivals.

### F. Further away

* **Self-hosted dead man's switches**: [LastSignal](https://www.linuxtoday.com/blog/lastsignal-is-a-new-open-source-dead-mans-switch-you-can-self-host/), Aeterna. The server must outlive its owner.
* **Crypto assets**: [Casa](https://www.unchained.com/compare/unchained-vs-casa), from $250 a year. [Inheriti](https://inheriti.com/), from €39.99 plus options.
* **Paper**: [Nokbox](https://www.thenokbox.com/products/life-legacy-estate-planning-package), $129, or printable binders
  from about $5 to $40. With the notebook in a drawer, probably the hardest habit to beat.

## 3. What makes Kinlight different

| Argument | How strong |
|---|---|
| Survives the end of its maker | **Strong** against online services: in 2014, [26 of 61 listed services had already gone](https://digitalinheritanceguide.com/compare/digital-legacy-services/). None against OpenFirst and ReMemory |
| Different views in one file | **Strong**, unless OpenFirst does it too |
| The owner never knows the passphrase of a beneficiary | **Strong**: not seen in any other single-file tool |
| No account for the beneficiary | **Medium**: true against most password managers, but Ente and OpenFirst do it |
| Room for 999 entries and long procedures | **Medium**: useful, but nobody chooses a vault for its limits |
| Free and open source | **Weak**: common in group A |
| Step-by-step procedures | **Potential**: the place looks free, but the feature is still to build |

**Suggested message:** "Your password manager keeps your passwords. Kinlight tells each of your loved ones what to do, even
if every service is gone."

## 4. Comparison table

| Solution | Type | Price (to verify) | How the person gets access | Account for that person | Offline, without the maker | Content per person | Strength | Weakness against Kinlight |
|---|---|---|---|---|---|---|---|---|
| **Kinlight** | HTML file | Free | Immediate, 6 words | No | **Yes** | **Yes** | Views and invitation | *Alpha, iPhone detour, no delay* |
| **OpenFirst** | HTML file | Free (AGPL) | Immediate, passphrase | No | **Yes** | To check | Simple, review reminder | No secrets in the file, PBKDF2 |
| **ReMemory** | File and split key | Free | Several people together | No | **Yes** | No | Survives a lost share | No entries, no views |
| **Bitwarden** | Password manager | Paid plan, to check | Delay from 1 day | Yes | No | No | Secrets up to date | Account, dependency |
| **Proton** | Password manager | Paid plan | 1 to 30 days | Yes | No | No | Whole Proton account | Account, dependency |
| **Keeper** | Password manager | To check | 0 to 3 months | Yes | No | No | Flexible delay | Account, dependency |
| **NordPass** | Password manager | Premium plan | 7 days | Yes | No | To check | Simple | Account, fixed delay |
| **LastPass** | Password manager | Paid plan | Delay set by the owner | To check | No | To check | Short delay possible | Dependency |
| **1Password** | Password manager | Paid | Paper kit | No with the kit | No | Shared vaults | Family sharing | No legacy feature |
| **Ente** | Photos, codes, documents | To check | 7 to 30 days, or 2 sheets of 3 | No with the kit | No | No | Legacy Kit | All or nothing |
| **Everplans** | Online vault | $99.99 a year | Report of death, then a delay | Yes | No | Yes | Guided content | Subscription |
| **Trustworthy** | Online vault | Free, then from $10 a month | Proof of death | To check | No | Yes | Human service | Price, trust needed |
| **Prisidio** | Online vault | $45 a year | Invited people | To check | No | To check | Price | Subscription |
| **GoodTrust** | Will and vault | $149 | To check | To check | No | To check | Legal documents | Focused on the US |
| **Cipherwill** | Automatic release | Free or $40 a year | Inactivity | To check | No | Yes | Automatic | Deleted after about 100 days |
| **Eternal Vault** | Automatic release | $7.99 a month or $199 | Inactivity | To check | No | To check | Split key | Dependency |
| **Legapass** | French service | Free or €5.99 a month | Death certificate, bailiff | To check | No | To check | Legal backing | Dependency |
| **Asfaly** | French service | €1 a month | Death certificate | To check | No | To check | Price | Very recent |
| **Digiposte** | Documents | To check | Death certificate | To check | No | To check | La Poste brand | Not about passwords |
| **SecureSafe** | Swiss vault | From CHF 40.80 a year | Code, then a delay | To check | No | Yes | Dedicated feature | Blocked when the subscription lapses |
| **Apple, Google** | Platforms | Free | Death or inactivity | Varies | No | Google: yes | Official | No passwords |
| **LastSignal, Aeterna** | Self-hosted | Free | Inactivity | No | No, needs a server | Yes (messages) | Automatic | Maintenance |
| **Casa** | Crypto assets | From $250 a year | Delay | Yes | No | No | Specialist | One use only |
| **Nokbox, binder** | Paper | $5 to $149 | Immediate | No | **Yes** | No | Universal | No encryption |

## 5. Call to action, by priority

Proposals. Effort: **S** hours, **M** days, **L** weeks. The beta may be a few days away, so group 1 adds no feature to
the page.

### Before the beta: check and say

| # | Action | Why | Effort | Done when |
|---|---|---|---|---|
| 1 | Finish the tests already planned: real people, Safari, `alpha.14` on a phone | Already the condition for the beta. No finding here is more important | M | The beta lines of the roadmap are ticked |
| 2 | Use OpenFirst for one hour, with two passphrases | Tells whether "one view per person" is still unique | S | The "To check" cell of the table is filled |
| 3 | Say in the owner guide that access is **immediate** | Mary may believe that Bob must wait for her death. The guide does not say it today | S | One sentence next to "tick what they can see" |
| 4 | Send a vault through Gmail, Outlook.com and one French provider, and note each warning | The `.html` attachment is the way in for every beneficiary | S | Results in `docs/tests/` |
| 5 | On an iPhone: try the whole invitation through the Shortcuts detour, then a ready-made shortcut shared by an iCloud link | Bob may own nothing else. Installing a shortcut is easier than building one | S | Known: works or not. The manual method stays in the Q&A, because the link depends on Apple |

### Before 0.1.0: do not close doors

| # | Action | Why | Effort | Done when |
|---|---|---|---|---|
| 6 | Decide what the format freeze covers, **with templates, criticality and a review date in mind** | Procedures are the best future difference. A freeze that forgets them makes it costly | M | The open decision of `STATUS.md` is closed |
| 7 | Correct section 9 of the specification: add OpenFirst, soften "no verified tool combines" | The justification of the project must stay true | S | Section 9 updated after action 2 |
| 8 | Write the threat model, with immediate access and the `.html` attachment | Real data will be allowed | M | Document linked from `WHY_TRUST.md` |
| 9 | Turn on the free checks (CodeQL, fuzzing of the parser, Wycheproof), then prepare a request for a funded audit | Trust is the first question about such a tool | M | See `docs/open/robustness_checked.md` |
| 10 | Check the trademark and the domain | Cheaper before people know the name. A quick web search found no identical name, which is not a trademark search | S | USPTO, EUIPO and INPI searched |
| 11 | Use the message of section 3 in the README and the guide | "Encrypted HTML file" describes the means, not the need | S | Read and understood by a non-technical person |

### After 0.1.0: widen the gap

| # | Action | Why | Effort | Done when |
|---|---|---|---|---|
| 12 | Move templates and standard procedures earlier (now `0.8.0` and `0.9.0`) | The difference that is hardest to copy. 10,000 characters per procedure already leave the room | L | Roadmap reordered, first template: "rebuild the phone" |
| 13 | Move CSV import earlier (now `0.11.0`) | 999 entries are possible, but nobody types 200 by hand | M | A browser export becomes entries, after a preview. Taken on 2026-12-26: before `0.1.0` |
| 14 | Yearly review reminder without a server: a calendar file to download | Old copies are the silent failure. OpenFirst already does something close | S | The owner can add the reminder after a save |
| 15 | Study deferred access without a server, such as a sealed passphrase at a notary, or two people together | The feature most competitors have and Kinlight does not | L | A decision, even "not planned" |

### Do not do

* **A server, an account or an automatic release.** It would remove the main difference and break principle 1.
* **Raise the limits.** They are already far above the advised use.
* **Compete with password managers on daily use.** Kinlight completes them.

## Questions for the author

1. If OpenFirst also shows different content to each person, what becomes the first argument: the invitation or the
   procedures?
2. Is immediate access a choice to defend, or a gap to close (action 15)?
3. Which of actions 1 to 5 block the beta? Proposal: 1 and 3 only.

## Decision

Empty while open.
