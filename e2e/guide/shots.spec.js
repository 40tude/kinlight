// Takes the screenshots of the user guide: `npm run shots`. Not a test of the page. It plays the story of
// Mary and Bob, with fake data, once on a phone and once on a computer, in each language of the guide (see
// languages.js). No image may show a passphrase.
import { mkdirSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";
import { button, openVault, savedFile, STRINGS, writeDownPassphrase } from "../tests/kinlight.js";
import { screenTexts, words } from "./languages.js";

const PLACEHOLDER = "WORD-WORD-WORD-WORD-WORD-WORD";
/** The pictures taken on a computer, the recommended device. All the others are taken on a phone. */
const ON_A_COMPUTER = new Set(["owner-1-start", "owner-2a-check", "owner-3-entry", "owner-3a-send-invite", "owner-4-add", "owner-5-saved", "beneficiary-2-code", "beneficiary-4-vault"]);

const guide = (path) => fileURLToPath(new URL(`../../website/guide/${path}`, import.meta.url));
const website = (path) => fileURLToPath(new URL(`../../website/${path}`, import.meta.url));

/** Saves the screen as <language>/images/auto/<name>.png. `circled`, when given, is brought in view and circled in yellow. */
async function shot(page, name, circled) {
  const { device, language } = test.info().project.metadata;
  if (ON_A_COMPUTER.has(name) !== (device === "computer")) return;
  // Nothing focused: no keyboard outline in the pictures.
  await page.evaluate(() => {
    document.activeElement?.blur();
    window.scrollTo(0, 0);
  });
  const computer = device === "computer";
  await circled?.evaluate((node, block) => {
    // A computer screen stays at the top when it can, so that no line is cut there.
    node.scrollIntoView({ block });
    node.style.outline = "5px solid #f5c842";
    node.style.outlineOffset = "0px";
  }, computer ? "nearest" : "center");
  await page.screenshot({ path: guide(`${language}/images/auto/${name}.png`) });
  await circled?.evaluate((node) => (node.style.outline = node.style.outlineOffset = ""));
}

/** A picture of the screen that shows the 6 words. They are replaced for the picture, then put back. */
async function shotOfWords(page, name) {
  const drawn = page.locator("#drawn-passphrase");
  await drawn.waitFor({ state: "visible" });
  const real = await drawn.evaluateHandle((node, placeholder) => {
    const words = node.textContent;
    node.textContent = placeholder;
    return words;
  }, PLACEHOLDER);
  await shot(page, name, drawn);
  await drawn.evaluate((node, words) => (node.textContent = words), real);
  await real.dispose();
}

test("screenshots of the user guide", async ({ page }) => {
  let maryPassphrase;
  let bobPassphrase;
  let invitationCode;
  let maryFile;

  const { language } = test.info().project.metadata;
  // The helpers of the tests find a button by its English text: give them the texts of this language instead.
  // Each project runs in a worker of its own.
  Object.assign(STRINGS, screenTexts(language));
  const example = words(language);
  const entry = example.shot_title; // The practice entry of the guide.
  mkdirSync(guide(`${language}/images/auto`), { recursive: true });

  await page.goto(process.env.KINLIGHT_BLANK_PAGE);
  const version = await page.locator("#about").getAttribute("data-version");
  await shot(page, "owner-1-start", button(page, "create.continue"));
  await page.locator("#first-name").fill("Mary");
  await page.locator("#last-name").fill("Poppins");
  await button(page, "create.continue").click();

  await shotOfWords(page, "owner-2-passphrase");

  maryPassphrase = await writeDownPassphrase(page);
  await shot(page, "owner-2a-check", button(page, "vault.create"));
  maryFile = await savedFile(page, () => button(page, "vault.create").click());

  await openVault(page, maryFile, maryPassphrase);
  await shot(page, "owner-3-entry", button(page, "entry.add"));
  await button(page, "entry.add").click();
  await page.locator("#entry-title").fill(entry);
  await page.locator("#entry-password").fill(example.shot_password);
  await page.locator("#entry-procedure").fill(example.shot_procedure);
  await page.locator("#entry-notes").fill(example.shot_notes);
  await page.locator("#entry-apply").click();
  maryFile = await savedFile(page, () => button(page, "vault.save").click());

  await openVault(page, maryFile, maryPassphrase);
  await shot(page, "owner-4-add", button(page, "person.add"));

  await page.goto(maryFile);
  await shot(page, "owner-3a-send-invite", button(page, "invite.send_code"));
  await button(page, "invite.send_code").click();
  await shotOfWords(page, "beneficiary-1-words");
  bobPassphrase = await writeDownPassphrase(page);
  await button(page, "invite.submit").click();
  await expect(page.locator("#invitation-code")).toHaveText(/^KL1-/);
  invitationCode = await page.locator("#invitation-code").textContent();
  await shot(page, "beneficiary-2-code", button(page, "invite.copy_code"));

  await page.goto(maryFile);
  await shot(page, "beneficiary-2a-prove", button(page, "invite.prove"));
  await button(page, "invite.prove").click();
  await page.locator("#copy").fill(bobPassphrase);
  await button(page, "invite.prove_submit").click();
  await expect(page.locator("#guest-words li")).toHaveCount(4);
  await shot(page, "beneficiary-3-words", page.locator("#guest-words"));

  await openVault(page, maryFile, maryPassphrase);
  await button(page, "person.add").click();
  await page.locator("#received-code").fill(invitationCode);
  await button(page, "create.continue").click();
  await expect(page.locator("#owner-words li")).toHaveCount(4);
  await shot(page, "owner-4-beneficiary", button(page, "person.words_same"));
  await button(page, "person.words_same").click();
  await page.locator("#person-first-name").fill("Bob");
  await page.locator("#person-last-name").fill("Razowski");
  await page.getByRole("checkbox", { name: entry }).check();
  await button(page, "person.add_this").click();
  maryFile = await savedFile(page, () => button(page, "vault.save").click());
  await shot(page, "owner-5-saved", page.locator(".save-status ul"));

  await openVault(page, maryFile, bobPassphrase);
  await page.locator("#vault-screen details[data-id] > summary").click();
  await shot(page, "beneficiary-4-vault");

  writeFileSync(website("_data/version.yml"), `# Written by e2e/guide/shots.spec.js.\nkinlight: "${version}"\n`);
});
