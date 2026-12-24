// Screenshots of the user guide, apart from the tests: `npm run shots`.
import { defineConfig, devices } from "@playwright/test";
import tests from "./playwright.config.js";

export default defineConfig({
  ...tests,
  testDir: "./guide",
  // The story is played on each device; images stay light enough for a web page.
  projects: [
    { name: "phone", use: { ...devices["Galaxy S8"], deviceScaleFactor: 2 } },
    { name: "computer", use: { ...devices["Desktop Chrome"], viewport: { width: 720, height: 650 }, deviceScaleFactor: 1.5 } },
  ],
});
