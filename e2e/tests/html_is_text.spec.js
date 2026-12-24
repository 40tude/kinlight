// Scenario 4: HTML pasted in every field stays text (spec F-47). One page plays Mary and Bob, as in
// scenario 2.
import { expect, test } from "@playwright/test";
import { button, openVault, savedFile, STRINGS, writeDownPassphrase } from "./kinlight.js";

// Read as HTML, each of these would show something else, add an element or run code. The code only
// leaves a mark, `window.injected`.
const RUN = "<img src=x onerror=window.injected=1>";
const BREAK_OUT = "</script><script>window.injected=1</script>";

// The page writes a last name in capitals.
const MARY = { first: RUN, last: "</script><b>Poppins</b>" };
const BOB = { first: `<i>Bob</i>${RUN}`, last: "<a href=x>Razowski</a>" };
const sentenceName = ({ first, last }) => `${first} ${last.toUpperCase()}`;

const ENTRY = {
  title: `Bank ${RUN}`,
  url: `https://bank.example/${BREAK_OUT}`,
  login: `&lt;mary&gt; ${RUN}`,
  password: `${BREAK_OUT} Fake-Pass-77`,
  procedure: [`Open ${RUN}`, `Then ${BREAK_OUT}`],
  notes: `**bold** $$x^2$$ [link](https://bank.example) ${RUN}`,
};

const withValue = (key, name) => STRINGS[key].replace("{name}", () => name);

/** States that nothing pasted became an element of the page, or ran. */
async function expectNothingInterpreted(page) {
  await expect(page.locator("img, a:not(#guide-link, #newer-link), b, i")).toHaveCount(0);
  expect(await page.evaluate(() => window.injected)).toBeUndefined();
}

/** Opens the card of the only entry and states that each field shows the characters typed. */
async function expectEntryShownAsTyped(page) {
  const card = page.locator("#vault-screen details[data-id]");
  await expect(card.locator("> summary")).toHaveText(ENTRY.title);
  await card.locator("> summary").click();
  // Address, login and notes, in the order of the card. The password has its own line.
  await expect(card.locator("> p.value")).toHaveText([ENTRY.url, ENTRY.login, ENTRY.notes]);
  await button(page, "entry.show_password").click();
  await expect(card.locator(".password .value")).toHaveText(ENTRY.password);
  await expect(card.locator("ol > li")).toHaveText(ENTRY.procedure);
}

test("HTML pasted in every field stays text, also after a save", async ({ page }) => {
  let maryPassphrase;
  let bobPassphrase;
  let invitationCode;
  let maryFile;

  await test.step("Mary creates a vault with HTML in her names", async () => {
    await page.goto(process.env.KINLIGHT_BLANK_PAGE);
    await page.locator("#first-name").fill(MARY.first);
    await page.locator("#last-name").fill(MARY.last);
    await button(page, "create.continue").click();
    maryPassphrase = await writeDownPassphrase(page);
    maryFile = await savedFile(page, () => button(page, "vault.create").click());
  });

  await test.step("Mary adds an entry with HTML in its 6 fields", async () => {
    await openVault(page, maryFile, maryPassphrase);
    await button(page, "entry.add").click();
    for (const [field, value] of Object.entries(ENTRY)) {
      await page.locator(`#entry-${field}`).fill([value].flat().join("\n"));
    }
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

  await test.step("Mary adds Bob with HTML in his names, and saves", async () => {
    await openVault(page, maryFile, maryPassphrase);
    await button(page, "person.add").click();
    await page.locator("#received-code").fill(invitationCode);
    await button(page, "create.continue").click();
    await button(page, "person.words_same").click();
    await page.locator("#person-first-name").fill(BOB.first);
    await page.locator("#person-last-name").fill(BOB.last);
    await page.getByRole("checkbox", { name: ENTRY.title }).check();
    await button(page, "person.add_this").click();
    await expect(page.getByText(withValue("person.added", sentenceName(BOB)))).toBeVisible();
    maryFile = await savedFile(page, () => button(page, "vault.save").click());
    await expectNothingInterpreted(page);
  });

  await test.step("Mary reads the new file", async () => {
    await page.goto(maryFile);
    // The name of the owner is readable in the file, before any passphrase.
    await expect(page.locator("#vault-owner")).toHaveText(withValue("footer.vault_of", sentenceName(MARY)));
    await openVault(page, maryFile, maryPassphrase);
    await expect(page.locator("#vault-screen h1")).toHaveText(withValue("vault.opened_as", sentenceName(MARY)));
    await expect(page.locator("#vault-screen .person > span")).toHaveText(`${BOB.last.toUpperCase()}, ${BOB.first}`);
    await expectEntryShownAsTyped(page);
    await expectNothingInterpreted(page);
  });

  await test.step("Bob reads the new file", async () => {
    await openVault(page, maryFile, bobPassphrase);
    await expect(page.locator("#vault-screen h1")).toHaveText(withValue("vault.opened_as", sentenceName(BOB)));
    await expectEntryShownAsTyped(page);
    await expectNothingInterpreted(page);
  });
});
