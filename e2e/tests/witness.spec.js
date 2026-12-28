// Scenario 9: today's page updates each file made by an earlier version, and nothing is lost.
// A failure means that today's code is wrong: a witness is never changed. See "The witness vaults"
// in docs/DEVELOPERS.md.
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";
import { button, openVault, savedFile, typePassphrase } from "./kinlight.js";

const root = new URL("../../test-vectors/witness/", import.meta.url);
const versions = readdirSync(root, { withFileTypes: true })
  .filter((found) => found.isDirectory())
  .map((found) => found.name);

const summaries = (page) => page.locator("#vault-screen details[data-id] > summary");

/** Checks the entries of the opened vault: their titles, then their notes. */
async function expectEntries(page, entries) {
  await expect(summaries(page)).toHaveText(entries.map(({ title }) => title));
  for (const [index, { notes }] of entries.entries()) {
    if (!notes) continue;
    await summaries(page).nth(index).click();
    await expect(page.locator("#vault-screen details[data-id]").nth(index)).toContainText(notes);
  }
}

test("there is a witness to check", () => {
  expect(versions.length).toBeGreaterThan(0);
});

for (const version of versions) {
  test(`the vault of ${version} is updated without loss`, async ({ page }) => {
    const folder = new URL(`${version}/`, root);
    const { people } = JSON.parse(readFileSync(new URL("witness.expected.json", folder), "utf8"));
    const owner = people.find(({ kind }) => kind === "owner");

    // Mary gives her old file to today's creator page.
    await page.goto(process.env.KINLIGHT_BLANK_PAGE);
    await page.locator("#update-file").setInputFiles(fileURLToPath(new URL("witness.html", folder)));
    await typePassphrase(page.locator("#passphrase"), owner.passphrase);
    await button(page, "unlock.open").click();
    await expectEntries(page, owner.entries);

    const updated = await savedFile(page, () => button(page, "vault.save").click());

    // Everybody opens the new file and finds what they had.
    for (const person of people) {
      await test.step(person.firstName, async () => {
        await openVault(page, updated, person.passphrase);
        await expect(page.locator("#vault-screen h1")).toBeVisible();
        await expectEntries(page, person.entries);
      });
    }
  });
}
