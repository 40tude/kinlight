// Builds the pages that the tests open, and gives their addresses to the tests.
import { execFileSync } from "node:child_process";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));

/** Runs `xtask dist` and returns the address of the file that it wrote. */
function dist(...vault) {
  const output = execFileSync("cargo", ["run", "--quiet", "--locked", "-p", "xtask", "--", "dist", ...vault], {
    cwd: root,
    encoding: "utf8",
    // The path comes on the standard output. The messages of cargo stay on the screen.
    stdio: ["ignore", "pipe", "inherit"],
  });
  return pathToFileURL(output.trim()).href;
}

export default function buildPages() {
  process.env.KINLIGHT_BLANK_PAGE = dist();
  process.env.KINLIGHT_SAMPLE_PAGE = dist("test-vectors/v1/family.vault.json");
}
