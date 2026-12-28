// What the scenarios share. Fake data only.
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { test } from "@playwright/test";

const json = (path) => JSON.parse(readFileSync(new URL(`../../${path}`, import.meta.url), "utf8"));

/** The visible texts of the page, by key, so that a change of wording does not break a test. */
export const STRINGS = json("web/strings.en-US.json");

/** An English text with its {placeholders} filled, in the plural form of `values.count`, as the page does. */
export function filled(key, values) {
  let found = STRINGS[key];
  if (typeof found !== "string") found = found[new Intl.PluralRules("en-US").select(values.count)] ?? found.other;
  return Object.entries(values).reduce((sentence, [name, value]) => sentence.replace(`{${name}}`, value), found);
}

/** A person of the sample vault. Their passphrase is a public test value. */
export const samplePerson = (firstName) =>
  json("test-vectors/v1/family.expected.json").people.find((person) => person.firstName === firstName);

/**
 * The only way to type a passphrase. The error of Playwright quotes what it types, up to the log of
 * the CI: this one does not. Never assert the value of a secret field, for the same reason.
 */
export async function typePassphrase(field, passphrase) {
  try {
    await field.fill(passphrase);
  } catch {
    throw new Error("could not type the passphrase");
  }
}

/** A button of the page, found by the key of its text, as a person finds it by what it says. */
export const button = (page, key) => page.getByRole("button", { name: STRINGS[key], exact: true });

/**
 * Does what a person does with the 6 words that the page draws: reads them, says so, types them back.
 * Returns them. The caller then presses the button of its screen.
 */
export async function writeDownPassphrase(page) {
  let passphrase;
  try {
    const drawn = page.locator("#drawn-passphrase");
    await drawn.waitFor({ state: "visible" });
    passphrase = await drawn.textContent();
  } catch {
    // The error of Playwright may quote the content of the element.
    throw new Error("could not read the drawn passphrase");
  }
  await button(page, "create.written").click();
  await typePassphrase(page.locator("#copy"), passphrase);
  return passphrase;
}

/** Opens a vault file and unlocks it. */
export async function openVault(page, file, passphrase) {
  await page.goto(file);
  await typePassphrase(page.locator("#passphrase"), passphrase);
  await button(page, "unlock.open").click();
}

/**
 * Runs `action`, which makes the page save a file, and returns the address of that file. It goes in
 * the output folder of the test, which is not kept.
 */
export async function savedFile(page, action) {
  const [download] = await Promise.all([page.waitForEvent("download"), action()]);
  const path = test.info().outputPath(download.suggestedFilename());
  await download.saveAs(path);
  return pathToFileURL(path).href;
}
