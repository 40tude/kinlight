// Scenario 5: a text above its limit is refused and never cut (spec F-50). The values come from the
// core; the Rust tests check each of them.
import { expect, test } from "@playwright/test";
import { button, openVault, savedFile, STRINGS, writeDownPassphrase } from "./kinlight.js";

// One above the limits of the first name and of the notes.
const LONG_NAME = "M".repeat(101);
const LONG_NOTES = "n".repeat(10_001);

test("a text above its limit is refused, and is not cut", async ({ page }) => {
  let passphrase;
  let file;

  await test.step("Mary creates a vault, after shortening a name that is too long", async () => {
    await page.goto(process.env.KINLIGHT_BLANK_PAGE);
    await page.locator("#first-name").fill(LONG_NAME);
    await page.locator("#last-name").fill("Poppins");
    await button(page, "create.continue").click();
    await expect(page.locator("#name-status")).toHaveText(STRINGS["limit.refused"]);
    await expect(page.locator("#first-name")).toHaveValue(LONG_NAME);
    await page.locator("#first-name").fill("Mary");
    await button(page, "create.continue").click();
    passphrase = await writeDownPassphrase(page);
    file = await savedFile(page, () => button(page, "vault.create").click());
  });

  await test.step("Mary pastes notes that are too long, then shortens them", async () => {
    await openVault(page, file, passphrase);
    await button(page, "entry.add").click();
    await page.locator("#entry-title").fill("Bank (SAMPLE)");
    await page.locator("#entry-notes").fill(LONG_NOTES);
    await expect(page.locator("#entry-notes-count")).toContainText("10,001 / 10,000");
    await page.locator("#entry-apply").click();
    await expect(page.locator("#entry-status")).toHaveText(STRINGS["limit.refused"]);
    await expect(page.locator("#entry-notes")).toHaveValue(LONG_NOTES);
    await page.locator("#entry-notes").fill(LONG_NOTES.slice(1));
    await page.locator("#entry-apply").click();
    await expect(page.locator("#vault-screen details[data-id]")).toHaveCount(1);
  });
});
