# User guide

Written for the people who use Kinlight, not for developers. Published by GitHub Pages from this folder.
Decisions: `docs/STATUS.md`.

| Path | What it is |
|---|---|
| `index.md`, `beneficiary.md`, `owner.md`, `qa.md` | The pages |
| `good_practices.md` | Advice for both roles. An advice is written in full here only; the other pages say it in one line and link |
| `assistants/` | The online assistants: one folder each, copied from `template_assistant.md`. The list builds itself |
| `i18n/<code>/`, `_data/i18n/` | Translations of the pages, and the words of the menu. See `docs/DEVELOPERS.md`, "Languages and online assistants" |
| `version.md` | Where the vault sends "Is there a newer version of Kinlight?". Its address must never change |
| `prepare_csv.md` | Where the import screen sends "How to prepare your CSV file". Its address must never change |
| `roadmap.md` | "What may come next", linked from the home page. A shorter copy of `docs/open/ROADMAP.md`, without version numbers or dates: update it by hand when the roadmap changes |
| `images/auto/` | Screenshots written by a script. Never edit them by hand |
| `images/art/` | The drawings, written by `docs/assets/guide_art.mjs`. Edit the script, not the files |
| `images/manual/` | Your own images |
| `_data/version.yml` | Version of the screenshots, written by the script |

- **Words of the interface:** copy them exactly from `web/strings.en-US.json`, and check them before publishing.
- **New screenshots:** `cd e2e`, then `npm run shots`.
- **Your own image:** put it in `images/manual/`, then add in the page:

```liquid
{% include shot.html file="manual/open-with.png" alt="Choose Chrome" version="0.1.0-beta.1" %}
```

## Preview on your computer

Both ways run from the root of the repository and write nothing in it.

### With WSL: quick, rebuilds while you edit

Needs a WSL distribution with Ruby and its build tools (Ubuntu: `sudo apt install ruby-full build-essential`). Replace
`Ubuntu-26.04` with the name of yours (`wsl -l`). Install Jekyll once, in your Linux home:

```powershell
wsl -d Ubuntu-26.04 -- bash -lc 'GEM_HOME=$HOME/.gems/guide gem install jekyll webrick'
```

Then, each time:

```powershell
wsl -d Ubuntu-26.04 -- bash -lc 'GEM_HOME=$HOME/.gems/guide $HOME/.gems/guide/bin/jekyll serve --source guide --destination ~/kinlight_site --disable-disk-cache --force_polling --port 4849'
```

Open <http://localhost:4849>. After a change, wait a few seconds and press F5. `Ctrl+C` stops the server.
This is a recent Jekyll, GitHub publishes with an older one: before publishing, use Docker if in doubt.

### With Docker: the same Jekyll as GitHub

```powershell
docker run --rm -v "${PWD}/guide:/github/workspace/guide" -v "$env:TEMP\kinlight_guide:/github/workspace/_site" `
  -e GITHUB_WORKSPACE=/github/workspace -e INPUT_SOURCE=guide -e INPUT_DESTINATION=_site `
  -e INPUT_BUILD_REVISION=local -e PAGES_REPO_NWO=40tude/kinlight `
  ghcr.io/actions/jekyll-build-pages:v1.0.13
Invoke-Item "$env:TEMP\kinlight_guide\index.html"
```

## Publication

A push to `main` that changes `guide/` publishes the site (`.github/workflows/pages.yml`). Once, in the repository on
GitHub: Settings, Pages, Source "GitHub Actions".
