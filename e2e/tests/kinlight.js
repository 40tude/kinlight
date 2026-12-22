// What the scenarios share. Fake data only.
import { readFileSync } from "node:fs";

const json = (path) => JSON.parse(readFileSync(new URL(`../../${path}`, import.meta.url), "utf8"));

/** The visible texts of the page, by key, so that a change of wording does not break a test. */
export const STRINGS = json("web/strings.en-US.json");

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
