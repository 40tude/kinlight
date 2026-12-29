// Scenario 1: Bob opens the sample vault and sees his entries, and no other.
import { expect, test } from "@playwright/test";
import { samplePerson, STRINGS, typePassphrase } from "./kinlight.js";

test("Bob opens the sample vault and sees only his entries", async ({ page }) => {
  // Set up: the built file, on its lock screen.
  await page.goto(process.env.KINLIGHT_SAMPLE_PAGE);

  // The link to a newer version carries the version of the program, and nothing else.
  const version = await page.locator("#about").getAttribute("data-version");
  await expect(page.getByRole("link", { name: STRINGS["footer.newer"] })).toHaveAttribute(
    "href",
    `https://40tude.github.io/kinlight/guide/en/version.html?v=${version}`,
  );

  // Act: Bob types his passphrase and opens.
  await typePassphrase(page.locator("#passphrase"), samplePerson("Bob").passphrase);
  await page.getByRole("button", { name: STRINGS["unlock.open"], exact: true }).click();

  // State: his two entries, and only them. Han has a third one.
  await expect(page.locator("#vault-screen details[data-id] > summary")).toHaveText([
    "Microsoft account (SAMPLE)",
    "Sample bank (BOB ONLY)",
  ]);
  // When a browser refuses the Web Worker, the page goes on without it and nothing shows: check it.
  expect(page.workers()).toHaveLength(1);
});
