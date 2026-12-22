// Scenario 3: with 5 entries, Mary edits then removes Bob. It ends in two ways: she gives the
// entries that nobody else would see to Han, or she gives them to nobody (spec V-03, S-08).
import { expect, test } from "@playwright/test";
import { button, openVault, savedFile, samplePerson, STRINGS } from "./kinlight.js";

// The sample vault has 3 entries: Bob and Han share the first, each of the others is for one of them.
const SHARED = "Microsoft account (SAMPLE)";
const BOB_BANK = "Sample bank (BOB ONLY)";
const HAN_WALLET = "Ledger wallet (HAN ONLY)";
// The 2 entries that Mary adds. From 5, the page lists entries in another way.
const BOB_EMAIL = "Email (SAMPLE)";
const HAN_PHONE = "Phone (SAMPLE)";

// A sentence writes a name "First LAST", a list "LAST, First" (spec V-08).
const BOB = "Bob RAZOWSKI";

/** A text of the page with its values, such as the name of a person. */
const filled = (key, values) =>
  Object.entries(values).reduce((result, [name, value]) => result.replace(`{${name}}`, value), STRINGS[key]);

/** The row of a beneficiary, with its buttons. Entries have buttons with the same names. */
const beneficiary = (page, name) => page.locator("#vault-screen .person").filter({ hasText: name });

const checkbox = (within, name) => within.getByRole("checkbox", { name });

/** Opens the sample vault as Mary, adds 2 entries, edits Bob, then asks to remove him. */
async function askToRemoveBob(page) {
  await test.step("Mary adds 2 entries", async () => {
    await openVault(page, process.env.KINLIGHT_SAMPLE_PAGE, samplePerson("Mary").passphrase);
    for (const [title, reader] of [[BOB_EMAIL, "RAZOWSKI, Bob"], [HAN_PHONE, "SOLO, Han"]]) {
      await button(page, "entry.add").click();
      await page.locator("#entry-title").fill(title);
      await checkbox(page.locator("#entry-screen"), reader).check();
      await page.locator("#entry-apply").click();
    }
    await expect(page.getByText(filled("entry.count", { count: 5 }), { exact: true })).toBeVisible();
  });

  await test.step("Mary edits Bob and lets him see one more entry", async () => {
    await beneficiary(page, "RAZOWSKI, Bob").getByRole("button", { name: STRINGS["person.edit"] }).click();
    // With 5 entries, this form once did not show.
    const form = page.locator("#edit-person");
    await expect(form).toBeVisible();
    await checkbox(form, HAN_PHONE).check();
    await form.getByRole("button", { name: STRINGS["entry.apply"] }).click();
    await expect(page.getByText(filled("person.edited", { name: BOB }))).toBeVisible();
  });

  await test.step("Mary asks to remove Bob, and the page says what it means", async () => {
    await beneficiary(page, "RAZOWSKI, Bob").getByRole("button", { name: STRINGS["person.remove"] }).click();
    const question = page.getByRole("group").filter({ hasText: filled("person.remove_question", { name: BOB }) });
    // The page sorts entries by title. The phone is in the first list since the edit, and not in
    // the second, because Han sees it.
    await expect(question.locator("> p")).toHaveText([
      filled("person.remove_question", { name: BOB }),
      filled("person.remove_seen", { name: BOB }),
      [BOB_EMAIL, SHARED, HAN_PHONE, BOB_BANK].join(", "),
      STRINGS["person.remove_advice"],
      STRINGS["person.remove_orphans"],
      [BOB_EMAIL, BOB_BANK].join(", "),
      STRINGS["person.remove_orphans_fix"],
    ]);
  });

  return page.getByRole("group").filter({ hasText: STRINGS["person.remove_orphans"] });
}

/** Presses "Remove" in the question, and checks that Bob is gone from the opened vault. */
async function confirmRemoval(page, question) {
  await question.getByRole("button", { name: STRINGS["person.remove"], exact: true }).click();
  await expect(page.getByText(filled("person.removed", { name: BOB }))).toBeVisible();
  await expect(beneficiary(page, "RAZOWSKI, Bob")).toHaveCount(0);
}

test("Mary removes Bob and gives to Han what nobody else would see", async ({ page }) => {
  const question = await askToRemoveBob(page);
  let newFile;

  await test.step("Mary gives the entries to Han and saves", async () => {
    await checkbox(question, "SOLO, Han").check();
    await confirmRemoval(page, question);
    newFile = await savedFile(page, () => button(page, "vault.save").click());
  });

  await test.step("Han sees the 5 entries in the new file", async () => {
    await openVault(page, newFile, samplePerson("Han").passphrase);
    await expect(page.locator("#vault-screen [data-entry]")).toHaveText([
      BOB_EMAIL, HAN_WALLET, SHARED, HAN_PHONE, BOB_BANK,
    ]);
  });

  await test.step("Bob cannot open the new file", async () => {
    await openVault(page, newFile, samplePerson("Bob").passphrase);
    await expect(page.getByText(STRINGS["unlock.wrong_passphrase"])).toBeVisible();
    await expect(page.locator("#vault-screen")).toBeHidden();
  });
});

test("Mary removes Bob, gives the entries to nobody, and cannot save", async ({ page }) => {
  const question = await askToRemoveBob(page);
  await confirmRemoval(page, question);

  const downloads = [];
  page.on("download", (download) => downloads.push(download.suggestedFilename()));
  await button(page, "vault.save").click();

  const refusal = page.locator(".save-status");
  await expect(refusal).toContainText(STRINGS["vault.save_orphans"]);
  await expect(refusal.locator("li")).toHaveText([BOB_EMAIL, BOB_BANK]);
  await expect(page.getByText(STRINGS["vault.unsaved"])).toBeVisible();
  expect(downloads).toEqual([]);
});
