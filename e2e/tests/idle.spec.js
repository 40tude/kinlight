// Scenario 7: the automatic lock (spec E-07). The clock of the page is moved forward, nobody waits.
import { expect, test } from "@playwright/test";
import { button, openVault, samplePerson, STRINGS, typePassphrase, writeDownPassphrase } from "./kinlight.js";

// Longer than the idle time of the page.
const LONG_IDLE = "05:10";
const SHORT_IDLE = "04:00";

test.beforeEach(async ({ page }) => {
  await page.clock.install();
});

const open = (page, firstName) =>
  openVault(page, process.env.KINLIGHT_SAMPLE_PAGE, samplePerson(firstName).passphrase);

test("a vault with nothing to lose locks, and says why", async ({ page }) => {
  await open(page, "Bob");
  await expect(page.locator("#vault-screen")).toBeVisible();

  await page.clock.fastForward(SHORT_IDLE);
  await page.locator("#vault-screen h1").click();
  await page.clock.fastForward(SHORT_IDLE);
  await expect(page.locator("#vault-screen")).toBeVisible();

  await page.clock.fastForward(LONG_IDLE);
  await expect(page.locator("#lock-screen")).toBeVisible();
  await expect(page.getByText(STRINGS["lock.idle"])).toBeVisible();
  await expect(page.locator("#vault-screen")).toBeEmpty();
});

test("a vault with changes is hidden, and comes back as it was", async ({ page }) => {
  const title = page.locator("#entry-title");
  const hidden = page.locator("#hidden-screen");
  const show = async (firstName) => {
    await typePassphrase(page.locator("#hidden-passphrase"), samplePerson(firstName).passphrase);
    await button(page, "hidden.show").click();
  };

  await test.step("Mary leaves a half filled entry", async () => {
    await open(page, "Mary");
    await button(page, "entry.add").click();
    await title.fill("Half typed (SAMPLE)");
    await page.clock.fastForward(LONG_IDLE);
    await expect(hidden).toBeVisible();
    await expect(title).toBeHidden();
  });

  await test.step("Bob cannot show the vault of Mary", async () => {
    await show("Bob");
    await expect(page.getByText(STRINGS["unlock.wrong_passphrase_update"])).toBeVisible();
    await expect(title).toBeHidden();
  });

  await test.step("Mary finds her entry as she left it", async () => {
    await show("Mary");
    await expect(hidden).toBeHidden();
    await expect(title).toHaveValue("Half typed (SAMPLE)");
  });

  await test.step("The next time, she gives up her changes", async () => {
    await page.clock.fastForward(LONG_IDLE);
    await button(page, "vault.lock_anyway").click();
    await button(page, "vault.lock_anyway").click();
    await expect(page.locator("#lock-screen")).toBeVisible();
    await expect(hidden).toBeHidden();
    await expect(page.getByText(STRINGS["lock.idle"])).toBeHidden();
  });
});

test("the words of a new owner are removed, and new ones are drawn", async ({ page }) => {
  await page.goto(process.env.KINLIGHT_BLANK_PAGE);
  await page.locator("#first-name").fill("Mary");
  await page.locator("#last-name").fill("Poppins");
  await button(page, "create.continue").click();
  await writeDownPassphrase(page);

  await page.clock.fastForward(LONG_IDLE);
  await expect(page.locator("#name-notice")).toHaveText(STRINGS["lock.words_removed"]);
  await expect(page.locator("#first-name")).toHaveValue("Mary");
  await expect(page.locator("#drawn-passphrase")).toBeEmpty();
  expect(await page.locator("#copy").evaluate((field) => field.value === "")).toBe(true);

  await button(page, "create.continue").click();
  await expect(page.locator("#drawn-passphrase")).toBeVisible();
});

test("the words of a guest are removed, and so is what was typed on the lock screen", async ({ page }) => {
  await page.goto(process.env.KINLIGHT_SAMPLE_PAGE);
  await button(page, "invite.send_code").click();
  await expect(page.locator("#drawn-passphrase")).toBeVisible();

  await page.clock.fastForward(LONG_IDLE);
  await expect(page.locator("#lock-screen")).toBeVisible();
  await expect(page.locator("#idle-notice")).toHaveText(STRINGS["lock.words_removed"]);
  await expect(page.locator("#drawn-passphrase")).toBeEmpty();

  const field = page.locator("#passphrase");
  await typePassphrase(field, samplePerson("Bob").passphrase);
  await page.locator("#show-passphrase").check();
  await page.clock.fastForward(LONG_IDLE);
  await expect(page.locator("#show-passphrase")).not.toBeChecked();
  // Never assert the value of a secret field: a failure would print it.
  await expect.poll(() => field.evaluate((input) => input.value === "")).toBe(true);
});
