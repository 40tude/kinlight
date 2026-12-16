// Independent Kinlight V0 decoder, written from FORMAT.md only (no code shared with the page).
// Proves the file stays readable without the HTML page.
// Usage:  node tools/decrypt.mjs coffre_demo.html            (asks for the passphrase)
//         node tools/decrypt.mjs coffre_demo.html --json     (prints raw JSON)
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { webcrypto as crypto } from "node:crypto";
import { createInterface } from "node:readline/promises";

const here = dirname(fileURLToPath(import.meta.url));
const hashwasm = createRequire(import.meta.url)(join(here, "vendor", "hash-wasm-4.13.0-argon2.umd.min.js"));
const unb64 = (s) => new Uint8Array(Buffer.from(s, "base64"));
const enc = new TextEncoder();

async function aesGcmOpen(rawKey, box, aad) {
  const key = await crypto.subtle.importKey("raw", rawKey, { name: "AES-GCM" }, false, ["decrypt"]);
  const pt = await crypto.subtle.decrypt({ name: "AES-GCM", iv: unb64(box.iv), additionalData: aad }, key, unb64(box.ct));
  return JSON.parse(new TextDecoder().decode(pt));
}

async function main() {
  const [file, flag] = process.argv.slice(2);
  if (!file) { console.error("Usage: node tools/decrypt.mjs <coffre.html> [--json]"); process.exit(2); }
  const html = readFileSync(file, "utf8");
  const m = html.match(/<script id="kinlight-vault" type="application\/json">([\s\S]*?)<\/script>/);
  if (!m) throw new Error("No kinlight-vault block found");
  const vault = JSON.parse(m[1]);
  if (vault.format !== "kinlight-v0") throw new Error("Unknown format " + vault.format);

  const passphrase = process.env.KINLIGHT_PASSPHRASE ??
    (await createInterface({ input: process.stdin, output: process.stderr }).question("Passphrase: "));
  const k = vault.kdf;
  const kek = await hashwasm.argon2id({
    password: passphrase.normalize("NFC"), salt: unb64(k.salt), parallelism: k.parallelism,
    iterations: k.iterations, memorySize: k.memKiB, hashLength: k.hashLen, outputType: "binary",
  });

  let slot = null;
  for (const s of vault.slots) {
    try { slot = await aesGcmOpen(kek, s, enc.encode("kinlight-v0/slot")); break; } catch { /* next slot */ }
  }
  if (!slot) { console.error("Wrong passphrase."); process.exit(1); }

  const fiches = [];
  for (const f of vault.fiches) {
    if (!slot.keys[f.id]) continue;
    fiches.push(await aesGcmOpen(unb64(slot.keys[f.id]), f, enc.encode(f.id)));
  }
  if (flag === "--json") { console.log(JSON.stringify({ kind: slot.kind, firstName: slot.firstName ?? slot.name, lastName: slot.lastName ?? "", fiches }, null, 2)); return; }
  console.log(`Version ${vault.version} — ${slot.kind} "${slot.firstName ?? slot.name} ${slot.lastName ?? ""}" — ${fiches.length} fiche(s):`);
  for (const f of fiches) console.log(`  - ${f.title}  [login: ${f.login || "-"} / password: ${f.password || "-"}]`);
}

main().catch((e) => { console.error(e.message); process.exit(1); });
