// Writes the safety texts of a language beside the English ones, one box to tick per text.
// The list of keys is read from docs/LOCALIZATION.md, "Safety texts".
// Usage (from anywhere): node docs/assets/safety_sheet.mjs fr-FR
import { readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const code = process.argv[2];
if (!code) {
  console.error("Usage: node docs/assets/safety_sheet.mjs <language code, such as fr-FR>");
  process.exit(2);
}

const read = (path) => readFileSync(fileURLToPath(new URL(`../../${path}`, import.meta.url)), "utf8");
const texts = JSON.parse(read(`web/strings.${code}.json`));
const table = read("docs/LOCALIZATION.md").split(/^#### Safety texts/m)[1].split(/^#{2,3} /m)[0];
// A text that counts something has one sentence per plural form.
const show = (value) => (typeof value === "string" ? value : Object.values(value).join(" / "));

let sheet = `# Safety texts, ${code}\n`;
let count = 0;
for (const row of table.split("\n").filter((line) => line.startsWith("| "))) {
  const keys = [...row.matchAll(/`([a-z]+\.[a-z0-9_]+)`/g)].map((match) => match[1]);
  if (keys.length === 0) continue;
  sheet += `\n## ${row.split("|")[1].trim()}\n`;
  for (const key of keys) {
    count += 1;
    sheet += `\n- [ ] ${key}\n  - EN: ${show(texts[key].en)}\n  - ${code}: ${show(texts[key].text)}\n`;
  }
}

const file = join(tmpdir(), `kinlight_safety_${code}.md`);
try {
  // Never over a sheet that a reviewer may have written in.
  writeFileSync(file, sheet, { flag: "wx" });
} catch (error) {
  if (error.code !== "EEXIST") throw error;
  console.error(`${file} exists: keep what you need from it, delete it, and run again.`);
  process.exit(1);
}
console.log(`${count} texts in ${file}`);
