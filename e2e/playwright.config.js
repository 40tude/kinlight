// Decisions and rejected options: docs/archive/page_tests.md.
import { tmpdir } from "node:os";
import { join } from "node:path";
import { defineConfig, devices } from "@playwright/test";

const computer = { viewport: { width: 1280, height: 800 } };

export default defineConfig({
  testDir: "./tests",
  // Builds the two pages before the tests, so that an old file is never tested.
  globalSetup: "./build-pages.js",
  // Outside of the repository, which is synced by OneDrive.
  outputDir: join(tmpdir(), "kinlight_e2e", "results"),
  // After a failure, Playwright writes a copy of the screen there, with what was typed in its
  // fields, passphrases included. Keep nothing.
  preserveOutput: "never",
  reporter: "list",
  // A test that fails now and then is a bug to fix, never one to run again.
  retries: 0,
  // A forgotten test.only must not pass in the CI.
  forbidOnly: Boolean(process.env.CI),
  // A trace holds what was typed, passphrases included.
  use: { trace: "off" },
  projects: [
    { name: "chromium-computer", use: { ...devices["Desktop Chrome"], ...computer } },
    // 360 px wide, with a finger instead of a mouse.
    { name: "chromium-phone", use: { ...devices["Galaxy S8"] } },
    { name: "firefox-computer", use: { ...devices["Desktop Firefox"], ...computer } },
    { name: "webkit-computer", use: { ...devices["Desktop Safari"], ...computer } },
  ],
});
