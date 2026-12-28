// Scenario 8: a file with several languages (spec F-44, docs/open/localization.md). The second language
// is added to the built page here, with a few texts only: the other ones must show in English. What
// the build accepts in a translation is checked by the Rust tests.
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import { expect, test } from "@playwright/test";
import { samplePerson, savedFile, STRINGS, typePassphrase } from "./kinlight.js";

const FRENCH = {
  "language.name": "Français",
  "unlock.title": "Ouvrir le coffre",
  "create.first_name": "Votre prénom",
  "create.missing_name": "Tapez votre prénom et votre nom.",
  "import.lines": { one: "{count} ligne lue", other: "{count} lignes lues" },
};

/**
 * Returns the address of a copy of a built page whose other languages are those of `others`: the real
 * translations are left out, so that a change of wording does not break a test.
 */
function withLanguages(address, others) {
  const page = readFileSync(fileURLToPath(address), "utf8");
  const element = /(<script id="kinlight-strings" type="application\/json">)([\s\S]*?)(<\/script>)/;
  const changed = page.replace(element, (_, open, json, close) =>
    `${open}${JSON.stringify({ "en-US": JSON.parse(json)["en-US"], ...others })}${close}`);
  const path = test.info().outputPath("languages.html");
  writeFileSync(path, changed);
  return pathToFileURL(path).href;
}

const withFrench = (address) => withLanguages(address, { "fr-FR": FRENCH });

const title = (page) => page.locator("#unlock-title");
const picker = (page) => page.locator("#language");

test.describe("with a browser set to the French of Canada", () => {
  test.use({ locale: "fr-CA" });

  test("the page speaks French, says the rest in English, and can be changed", async ({ page }) => {
    await page.goto(withFrench(process.env.KINLIGHT_SAMPLE_PAGE));
    await expect(title(page)).toHaveText(FRENCH["unlock.title"]);
    await expect(page.locator("html")).toHaveAttribute("lang", "fr-FR");
    // Not translated in this page.
    await expect(page.locator("#unlock-button")).toHaveText(STRINGS["unlock.open"]);

    await picker(page).selectOption({ label: "English" });
    await expect(title(page)).toHaveText(STRINGS["unlock.title"]);
    await picker(page).selectOption({ label: "Français" });
    await expect(title(page)).toHaveText(FRENCH["unlock.title"]);
  });

  test("a count takes the form of its language, and the saved file keeps every language", async ({ page }) => {
    await page.goto(withFrench(process.env.KINLIGHT_SAMPLE_PAGE));
    await typePassphrase(page.locator("#passphrase"), samplePerson("Mary").passphrase);
    await page.locator("#unlock-button").click();
    await expect(page.locator("#vault-screen")).toBeVisible();
    await expect(picker(page)).toBeHidden();

    const csv = "name,password\r\nNetflix (SAMPLE),SAMPLE-1";
    await page.locator("#csv-file").setInputFiles({ name: "one.csv", mimeType: "text/csv", buffer: Buffer.from(csv) });
    await page.getByRole("button", { name: STRINGS["import.preview"] }).click();
    await expect(page.locator("#import-body")).toContainText("1 ligne lue");

    await page.getByRole("button", { name: STRINGS["import.cancel"] }).click();
    const file = await savedFile(page, () => page.getByRole("button", { name: STRINGS["vault.save"], exact: true }).click());
    await page.goto(file);
    await expect(title(page)).toHaveText(FRENCH["unlock.title"]);
    await expect(picker(page).locator("option")).toHaveText(["English", "Français"]);
  });

  test("a new owner can change the language, without losing the name typed", async ({ page }) => {
    await page.goto(withFrench(process.env.KINLIGHT_BLANK_PAGE));
    await expect(page.locator('label[for="first-name"]')).toHaveText(FRENCH["create.first_name"]);
    await page.locator("#first-name").fill("Mary");
    await picker(page).selectOption({ label: "English" });
    await expect(page.locator('label[for="first-name"]')).toHaveText(STRINGS["create.first_name"]);
    await expect(page.locator("#first-name")).toHaveValue("Mary");
  });
});

test("a file with one language shows no list", async ({ page }) => {
  await page.goto(withLanguages(process.env.KINLIGHT_SAMPLE_PAGE, {}));
  await expect(title(page)).toHaveText(STRINGS["unlock.title"]);
  await expect(picker(page)).toBeHidden();
});
