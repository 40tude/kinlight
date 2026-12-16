**Getting the robustness checked**

No website can "grade" a crypto app automatically. Here's what exists, by cost:
- **Free, now:**
  - `cargo audit` / `cargo deny` for vulnerable dependencies;
  - GitHub CodeQL + Dependabot;
  - OpenSSF Scorecard, a project hygiene score you can show as a badge;
  - `cargo-fuzz` on the file parser;
  - Google's Wycheproof test vectors to check the crypto against known attacks.
- **Public bug bounty:** YesWeHack (French) or HackerOne. It's only useful once you have users.
- **Real independent audit** (the strongest argument): Cure53, Trail of Bits, NCC Group or Radically Open Security. They're expensive, but **NLnet** (EU grants) and **OSTIF** often fund audits of open-source projects like this one.

Suggested order: set up the free tools now, then apply to NLnet before a public launch.
