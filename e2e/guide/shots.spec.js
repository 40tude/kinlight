// Takes the screenshots of the user guide: `npm run shots`. Not a test of the page. It plays the story of
// Mary and Bob on a phone, with fake data. No image may show a passphrase.
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";
import { button, openVault, savedFile, writeDownPassphrase } from "../tests/kinlight.js";

const PLACEHOLDER = "WORD-WORD-WORD-WORD-WORD-WORD";
const ENTRY = "Bank - Main account";

const guide = (path) => fileURLToPath(new URL(`../../guide/${path}`, import.meta.url));

/** Saves the screen as images/auto/<name>.png, from the top of `target` when given. */
async function shot(page, name, target) {
  if (target) await page.locator(target).evaluate((node) => node.scrollIntoView({ block: "start" }));
  else await page.evaluate(() => window.scrollTo(0, 0));
  // Nothing focused: no keyboard outline in the pictures.
  await page.evaluate(() => document.activeElement?.blur());
  await page.screenshot({ path: guide(`images/auto/${name}.png`) });
}

test("screenshots of the user guide", async ({ page }) => {
  let maryPassphrase;
  let bobPassphrase;
  let invitationCode;
  let maryFile;

  await page.goto(process.env.KINLIGHT_BLANK_PAGE);
  const version = await page.locator("#about").getAttribute("data-version");
  await shot(page, "owner-1-start");
  await page.locator("#first-name").fill("Mary");
  await page.locator("#last-name").fill("Poppins");
  await button(page, "create.continue").click();

  // The words are replaced before the picture, then drawn again by going back and forth.
  const drawn = page.locator("#drawn-passphrase");
  await drawn.waitFor({ state: "visible" });
  const real = await drawn.evaluateHandle((node, placeholder) => {
    const words = node.textContent;
    node.textContent = placeholder;
    return words;
  }, PLACEHOLDER);
  await shot(page, "owner-2-passphrase");
  await drawn.evaluate((node, words) => (node.textContent = words), real);
  await real.dispose();

  maryPassphrase = await writeDownPassphrase(page);
  maryFile = await savedFile(page, () => button(page, "vault.create").click());

  await openVault(page, maryFile, maryPassphrase);
  await button(page, "entry.add").click();
  await page.locator("#entry-title").fill(ENTRY);
  await page.locator("#entry-login").fill("mary.poppins");
  await page.locator("#entry-procedure").fill("Call the bank\nAsk for the estate department");
  await shot(page, "owner-3-entry");
  await page.locator("#entry-apply").click();
  maryFile = await savedFile(page, () => button(page, "vault.save").click());

  await page.goto(maryFile);
  await shot(page, "beneficiary-1-start");
  await button(page, "invite.send_code").click();
  bobPassphrase = await writeDownPassphrase(page);
  await button(page, "invite.submit").click();
  await expect(page.locator("#invitation-code")).toHaveText(/^KL1-/);
  invitationCode = await page.locator("#invitation-code").textContent();
  await shot(page, "beneficiary-2-code");

  await page.goto(maryFile);
  await button(page, "invite.prove").click();
  await page.locator("#copy").fill(bobPassphrase);
  await button(page, "invite.prove_submit").click();
  await expect(page.locator("#guest-words li")).toHaveCount(4);
  await shot(page, "beneficiary-3-words");

  await openVault(page, maryFile, maryPassphrase);
  await button(page, "person.add").click();
  await page.locator("#received-code").fill(invitationCode);
  await button(page, "create.continue").click();
  await expect(page.locator("#owner-words li")).toHaveCount(4);
  await shot(page, "owner-4-beneficiary");
  await button(page, "person.words_same").click();
  await page.locator("#person-first-name").fill("Bob");
  await page.locator("#person-last-name").fill("Razowski");
  await page.getByRole("checkbox", { name: ENTRY }).check();
  await button(page, "person.add_this").click();
  maryFile = await savedFile(page, () => button(page, "vault.save").click());
  await shot(page, "owner-5-saved", ".save-status");

  await openVault(page, maryFile, bobPassphrase);
  await page.locator("#vault-screen details[data-id] > summary").click();
  await shot(page, "beneficiary-4-vault");

  writeFileSync(guide("_data/version.yml"), `# Written by e2e/guide/shots.spec.js.\nkinlight: "${version}"\n`);
});
