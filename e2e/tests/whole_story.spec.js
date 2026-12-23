// Scenario 2: from the blank page to the new file that Bob opens. One page plays both people, who
// only share files and an invitation code.
import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { button, openVault, savedFile, STRINGS, writeDownPassphrase } from "./kinlight.js";

const ENTRY = "Bank (SAMPLE)";

test("Mary creates a vault, invites Bob, and Bob opens the new file", async ({ page }) => {
  let maryPassphrase;
  let bobPassphrase;
  let invitationCode;
  let maryFile;

  await test.step("Mary creates her vault", async () => {
    await page.goto(process.env.KINLIGHT_BLANK_PAGE);
    await page.locator("#first-name").fill("Mary");
    await page.locator("#last-name").fill("Poppins");
    await button(page, "create.continue").click();
    maryPassphrase = await writeDownPassphrase(page);
    maryFile = await savedFile(page, () => button(page, "vault.create").click());
  });

  await test.step("Mary adds an entry and saves", async () => {
    await openVault(page, maryFile, maryPassphrase);
    await button(page, "entry.add").click();
    await page.locator("#entry-title").fill(ENTRY);
    await page.locator("#entry-password").fill("Fake-Cloud-Train-77");
    await page.locator("#entry-apply").click();
    maryFile = await savedFile(page, () => button(page, "vault.save").click());
  });

  await test.step("Bob asks for his invitation code", async () => {
    await page.goto(maryFile);
    await button(page, "invite.send_code").click();
    bobPassphrase = await writeDownPassphrase(page);
    await button(page, "invite.submit").click();
    await expect(page.locator("#invitation-code")).toHaveText(/^KL1-/);
    invitationCode = await page.locator("#invitation-code").textContent();
  });

  await test.step("Mary adds Bob, who sees the entry, and saves", async () => {
    await openVault(page, maryFile, maryPassphrase);
    await button(page, "person.add").click();
    await page.locator("#received-code").fill(invitationCode);
    await button(page, "create.continue").click();
    await button(page, "person.words_same").click();
    await page.locator("#person-first-name").fill("Bob");
    await page.locator("#person-last-name").fill("Razowski");
    await page.getByRole("checkbox", { name: ENTRY }).check();
    await button(page, "person.add_this").click();
    maryFile = await savedFile(page, () => button(page, "vault.save").click());

    // If the download failed, the same file comes again, and the message still says whom to send it to.
    const first = readFileSync(new URL(maryFile));
    const again = await savedFile(page, () => button(page, "vault.save_again").click());
    expect(again).toBe(maryFile);
    expect(readFileSync(new URL(again)).equals(first)).toBe(true);
    await expect(page.locator(".save-status")).toContainText(STRINGS["vault.saved_send"]);
  });

  await test.step("Bob opens the new file and reads the entry", async () => {
    await openVault(page, maryFile, bobPassphrase);
    await expect(page.locator("#vault-screen details[data-id] > summary")).toHaveText([ENTRY]);
    // A beneficiary reads only.
    await expect(button(page, "vault.save")).toHaveCount(0);
  });
});
