// Screenshots of the user guide, apart from the tests: `npm run shots`.
import { defineConfig, devices } from "@playwright/test";
import tests from "./playwright.config.js";

export default defineConfig({
  ...tests,
  testDir: "./guide",
  // A phone, with images light enough for a web page.
  projects: [{ name: "guide", use: { ...devices["Galaxy S8"], deviceScaleFactor: 2 } }],
});
