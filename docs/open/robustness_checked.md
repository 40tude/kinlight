# Getting the robustness checked

Status: open

## History
* 2026-12-26 : The independent audit comes after `0.1.0`, not before a public launch.
* 2026-12-18 : Aligned with docs/README.md (Status line, history order, template).
* 2026-12-17 : Initial document

## Comments 

No website can "grade" a crypto app automatically. Here's what exists, by cost:
- **Free, now:**
  - `cargo audit` / `cargo deny` for vulnerable dependencies;
  - GitHub CodeQL + Dependabot;
  - OpenSSF Scorecard, a project hygiene score you can show as a badge;
  - `cargo-fuzz` on the file parser;
  - Google's Wycheproof test vectors to check the crypto against known attacks.
- **Public bug bounty:** 
  - YesWeHack (French) 
  - HackerOne. 
  - It's only useful once you have users.
- **Real independent audit** 
  - They're expensive, but **NLnet** (EU grants) and **OSTIF** often fund audits of open-source projects like this one.
  - The strongest argument
    - Cure53, 
    - Trail of Bits, 
    - NCC Group 
    - Radically Open Security. 

Suggested order: 
* set up the free tools now, 
* then apply to NLnet. This comes after `0.1.0` and does not block it (decided on 2026-12-26).
