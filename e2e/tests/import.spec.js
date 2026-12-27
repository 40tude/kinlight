// Scenario 6: the import of a CSV file, through its screens (spec F-45, docs/archive/csv_import.md). The
// rules are checked by the Rust tests. The files are made here, with sample passwords only.
import { expect, test } from "@playwright/test";
import { button, openVault, samplePerson, savedFile, STRINGS } from "./kinlight.js";

const HEADER = "name,url,username,password,note,favorite";
const FILE = [
  HEADER,
  "Netflix (SAMPLE),netflix.example,mary@example.com,SAMPLE-1,,1",
  "Insurance (SAMPLE),maif.example,mary@example.com,SAMPLE-2,bike,0",
  "Insurance (SAMPLE),maif.example,mary@example.com,SAMPLE-2,bike,0",
  ",,,,,",
  ",,lost,,,",
].join("\r\n");

const csvFile = (content) => ({ name: "passwords.csv", mimeType: "text/csv", buffer: Buffer.from(content) });
const summaries = (page) => page.locator("#vault-screen details[data-id] > summary");
const filled = (key, values) => Object.entries(values).reduce((s, [k, v]) => s.replace(`{${k}}`, v), STRINGS[key]);

/** Mary opens the sample vault, then picks a file. */
async function chooseFile(page, content) {
  await openVault(page, process.env.KINLIGHT_SAMPLE_PAGE, samplePerson("Mary").passphrase);
  await expect(button(page, "import.button")).toBeVisible();
  await page.locator("#csv-file").setInputFiles(csvFile(content));
}

const addButton = (page, count) =>
  page.getByRole("button", { name: filled(count === 1 ? "import.add_one" : "import.add", { count }), exact: true });

test("only the owner can import", async ({ page }) => {
  await openVault(page, process.env.KINLIGHT_SAMPLE_PAGE, samplePerson("Bob").passphrase);
  await expect(summaries(page)).toHaveCount(2);
  await expect(button(page, "import.button")).toHaveCount(0);
});

test("Mary imports a file, saves, and Bob sees what she gave him", async ({ page }) => {
  const requests = [];
  let file;

  await test.step("the columns are guessed, the preview hides the passwords", async () => {
    await chooseFile(page, FILE);
    page.on("request", (request) => {
      if (/^https?:/.test(request.url())) requests.push(request.url());
    });
    await expect(page.locator("#import-password")).toHaveValue("3");
    await button(page, "import.preview").click();
    await expect(page.locator("#import-body")).toContainText(filled("import.lines", { count: 4 }));
    await expect(page.locator("#import-body")).toContainText(filled("import.to_add", { count: 2 }));
    await expect(page.locator("#import-body")).toContainText(filled("import.no_title", { line: 6 }));
    await expect(page.locator("#import-body")).toContainText(filled("import.columns_left_out", { names: "favorite" }));
    await expect(page.locator("#import-body")).not.toContainText("SAMPLE-1");
    await page.locator(".preview summary").first().click();
    await button(page, "entry.show_password").click();
    await expect(page.locator(".preview")).toContainText("SAMPLE-1");
  });

  await test.step("back and cancel leave the vault as it was", async () => {
    await button(page, "import.back").click();
    await button(page, "import.cancel").click();
    await expect(summaries(page)).toHaveCount(3);
    await expect(page.locator("#unsaved")).toBeHidden();
  });

  await test.step("she imports for Bob, and is told to save then delete the file", async () => {
    await page.locator("#csv-file").setInputFiles(csvFile(FILE));
    await button(page, "import.preview").click();
    await expect(page.getByText(STRINGS["import.who_nobody"])).toBeVisible();
    await page.getByRole("checkbox", { name: "RAZOWSKI, Bob" }).check();
    await expect(page.getByText(STRINGS["import.who_nobody"])).toBeHidden();
    await addButton(page, 2).click();
    await expect(page.locator("#imported")).toContainText(STRINGS["import.then_delete"]);
    await expect(page.locator("#unsaved")).toBeVisible();
    file = await savedFile(page, () => button(page, "vault.save").click());
    await expect(page.locator("#imported")).toHaveCount(0);
  });

  await test.step("Bob opens the new file", async () => {
    await openVault(page, file, samplePerson("Bob").passphrase);
    await expect(summaries(page).filter({ hasText: "Netflix (SAMPLE)" })).toHaveCount(1);
    await expect(summaries(page).filter({ hasText: "Insurance (SAMPLE)" })).toHaveCount(1);
  });

  expect(requests).toEqual([]);
});

test("locking after an import gives it up", async ({ page }) => {
  await chooseFile(page, FILE);
  await button(page, "import.preview").click();
  await addButton(page, 2).click();
  await button(page, "vault.lock").click();
  await button(page, "vault.lock_anyway").click();
  await openVault(page, process.env.KINLIGHT_SAMPLE_PAGE, samplePerson("Mary").passphrase);
  await expect(summaries(page)).toHaveCount(3);
});

test("a long preview scrolls in its own box", async ({ page }) => {
  const lines = Array.from({ length: 512 }, (_, index) => `Entry ${index}`);
  await chooseFile(page, ["title", ...lines].join("\n"));
  await button(page, "import.preview").click();
  const box = page.locator(".preview");
  expect(await box.evaluate((node) => node.clientHeight)).toBeLessThan(300);
  expect(await box.evaluate((node) => node.scrollHeight > node.clientHeight)).toBe(true);
  await expect(addButton(page, 512)).toBeEnabled();
});

test("more entries than free places cannot be added", async ({ page }) => {
  const lines = Array.from({ length: 1000 }, (_, index) => `Entry ${index}`);
  await chooseFile(page, ["title", ...lines].join("\n"));
  await button(page, "import.preview").click();
  await expect(page.locator("#import-body")).toContainText(filled("import.over_limit", { count: "1,000", free: 996 }));
  await expect(addButton(page, "1,000")).toBeDisabled();
});

test("HTML in every column stays text", async ({ page }) => {
  const RUN = "<img src=x onerror=window.injected=1>";
  await chooseFile(page, `title,url,login,password,notes,${RUN}\n${RUN},${RUN},${RUN},${RUN},${RUN},${RUN}`);
  await page.getByRole("checkbox", { name: RUN }).check();
  await button(page, "import.preview").click();
  await page.locator(".preview summary").click();
  await expect(page.locator(".preview")).toContainText(`${RUN}: ${RUN}`);
  await addButton(page, 1).click();
  await expect(page.locator("img")).toHaveCount(0);
  expect(await page.evaluate(() => window.injected)).toBeUndefined();
});

test("a file that is not UTF-8 is refused, with a link to the guide", async ({ page }) => {
  await chooseFile(page, Buffer.from("title\nCaf\xe9", "latin1"));
  await expect(page.locator("#vault-screen")).toContainText(STRINGS["import.not_utf8"]);
  await expect(page.getByRole("link", { name: STRINGS["import.how"] })).toHaveAttribute(
    "href", "https://40tude.github.io/kinlight/prepare_csv.html");
});
