// Screenshots of the user guide, apart from the tests: `npm run shots`.
import { defineConfig, devices } from "@playwright/test";
import { languages, localeOf } from "./guide/languages.js";
import tests from "./playwright.config.js";

const DEVICES = {
  phone: { ...devices["Galaxy S8"], deviceScaleFactor: 2 },
  computer: { ...devices["Desktop Chrome"], viewport: { width: 720, height: 690 }, deviceScaleFactor: 1.5 },
};

export default defineConfig({
  ...tests,
  testDir: "./guide",
  // The story is played on each device, in each language; images stay light enough for a web page.
  projects: languages().flatMap((language) =>
    Object.entries(DEVICES).map(([device, use]) => ({
      name: `${language}-${device}`,
      metadata: { language, device },
      // The page follows the language of the browser.
      use: { ...use, locale: localeOf(language) },
    })),
  ),
});
