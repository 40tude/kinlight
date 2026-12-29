// The languages in which the screenshots of the user guide are taken: English, and each language that has both
// its screens (web/strings.<code>-<COUNTRY>.json) and its guide (website/guide/<code>/). Nothing to register.
import { existsSync, readdirSync, readFileSync } from "node:fs";

const at = (path) => new URL(`../../${path}`, import.meta.url);

const screens = () => readdirSync(at("web")).flatMap((file) => file.match(/^strings\.([a-z]{2}-[A-Z]{2})\.json$/)?.[1] ?? []);

export const localeOf = (language) => screens().find((locale) => locale.startsWith(`${language}-`));

export const languages = () => [
  "en",
  ...screens()
    .map((locale) => locale.slice(0, 2))
    .filter((language) => language !== "en" && existsSync(at(`website/guide/${language}`))),
];

/** The texts of the screens in a language, by key. A text not translated shows in English, as in the page. */
export function screenTexts(language) {
  const file = JSON.parse(readFileSync(at(`web/strings.${localeOf(language)}.json`), "utf8"));
  if (language === "en") return file;
  return Object.fromEntries(Object.entries(file).filter(([, value]) => value.text).map(([key, value]) => [key, value.text]));
}

/** What is typed in the screenshots: the `shot_` lines of website/_data/i18n/<code>.yml, each a quoted string. */
export function words(language) {
  const lines = readFileSync(at(`website/_data/i18n/${language}.yml`), "utf8").matchAll(/^(shot_\w+): (".*")\s*$/gm);
  const found = Object.fromEntries([...lines].map(([, key, value]) => [key, JSON.parse(value)]));
  for (const key of ["shot_title", "shot_password", "shot_procedure", "shot_notes"]) {
    if (!found[key]) throw new Error(`website/_data/i18n/${language}.yml: ${key} is missing`);
  }
  return found;
}
