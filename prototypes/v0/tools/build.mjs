// Kinlight V0 mockup generator.
// Usage (from the v0 folder):  node tools/build.mjs [tools/demo.json] [coffre_demo.html]
// Zero npm dependency: Argon2id comes from the vendored hash-wasm file, AES-256-GCM from Node's WebCrypto.
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { webcrypto as crypto } from "node:crypto";

const here = dirname(fileURLToPath(import.meta.url));
const require = createRequire(import.meta.url);
const ARGON2_LIB_PATH = join(here, "vendor", "hash-wasm-4.13.0-argon2.umd.min.js");
const hashwasm = require(ARGON2_LIB_PATH);

const dataPath = process.argv[2] || join(here, "demo.json");
const outPath = process.argv[3] || join(here, "..", "coffre_demo.html");

const enc = new TextEncoder();
const b64 = (bytes) => Buffer.from(bytes).toString("base64");
const randomBytes = (n) => crypto.getRandomValues(new Uint8Array(n));
const randomId = (prefix) => prefix + b64(randomBytes(9)).replace(/[+/=]/g, "x");

async function seal(rawKey, plain, aad) {
  const key = await crypto.subtle.importKey("raw", rawKey, { name: "AES-GCM" }, false, ["encrypt"]);
  const iv = randomBytes(12);
  const ct = await crypto.subtle.encrypt({ name: "AES-GCM", iv, additionalData: aad }, key, plain);
  return { iv: b64(iv), ct: b64(new Uint8Array(ct)) };
}

function deriveKek(passphrase, kdf, salt) {
  return hashwasm.argon2id({
    password: passphrase.normalize("NFC"),
    salt,
    parallelism: kdf.parallelism,
    iterations: kdf.iterations,
    memorySize: kdf.memKiB,
    hashLength: kdf.hashLen,
    outputType: "binary",
  });
}

function shuffle(arr) {
  for (let i = arr.length - 1; i > 0; i--) {
    const j = crypto.getRandomValues(new Uint32Array(1))[0] % (i + 1);
    [arr[i], arr[j]] = [arr[j], arr[i]];
  }
  return arr;
}

function utcVersion() {
  const d = new Date(), p = (n) => String(n).padStart(2, "0");
  return `${d.getUTCFullYear()}${p(d.getUTCMonth() + 1)}${p(d.getUTCDate())}_${p(d.getUTCHours())}${p(d.getUTCMinutes())}${p(d.getUTCSeconds())}`;
}

async function main() {
  const demo = JSON.parse(readFileSync(dataPath, "utf8"));
  const MAX_BENEFICIARIES = 999; // keep in sync with tools/app.html
  if (demo.beneficiaries.length > MAX_BENEFICIARIES) throw new Error(`More than ${MAX_BENEFICIARIES} beneficiaries`);
  const salt = randomBytes(16);
  const kdf = { ...demo.kdf, salt: b64(salt) };

  // Map persona ids to random opaque ids so nothing readable leaks into the file.
  const benIds = Object.fromEntries(demo.beneficiaries.map((b) => [b.id, randomId("b_")]));

  // 1. Encrypt each fiche with its own random key.
  const fiches = [];
  const keyOf = {};
  const visibility = {};
  for (const f of demo.fiches) {
    const id = randomId("f_");
    const key = randomBytes(32);
    keyOf[id] = b64(key);
    visibility[id] = f.visibleTo.map((p) => benIds[p]);
    const data = { title: f.title, url: f.url, login: f.login, password: f.password, procedure: f.procedure, notes: f.notes };
    fiches.push({ id, ...(await seal(key, enc.encode(JSON.stringify(data)), enc.encode(id))) });
  }

  // 2. One slot per person: the fiche keys they may read, wrapped with their Argon2id-derived key.
  const slotAad = enc.encode("kinlight-v0/slot");
  const slots = [];
  const ownerKek = await deriveKek(demo.owner.passphrase, demo.kdf, salt);
  const beneficiaries = [];
  for (const b of demo.beneficiaries) {
    const kek = await deriveKek(b.passphrase, demo.kdf, salt);
    beneficiaries.push({ id: benIds[b.id], firstName: b.firstName, lastName: b.lastName, kek: b64(kek) });
    const keys = {};
    for (const [fid, who] of Object.entries(visibility)) if (who.includes(benIds[b.id])) keys[fid] = keyOf[fid];
    slots.push(await seal(kek, enc.encode(JSON.stringify({ kind: "beneficiary", firstName: b.firstName, lastName: b.lastName, keys })), slotAad));
  }
  const ownerSlot = { kind: "owner", firstName: demo.owner.firstName, lastName: demo.owner.lastName, keys: keyOf, beneficiaries, visibility };
  slots.push(await seal(ownerKek, enc.encode(JSON.stringify(ownerSlot)), slotAad));

  const vault = { format: "kinlight-v0", version: utcVersion(), kdf, slots: shuffle(slots), fiches: shuffle(fiches) };

  // 3. Inline everything into the HTML template.
  const template = readFileSync(join(here, "app.html"), "utf8");
  const lib = readFileSync(ARGON2_LIB_PATH, "utf8");
  if (lib.includes("</script")) throw new Error("vendored lib contains a closing script tag");
  const html = template
    .replace("__VAULT_JSON__", () => JSON.stringify(vault))
    .replace("/*__ARGON2_LIB__*/", () => lib);
  writeFileSync(outPath, html);
  console.log(`Written ${outPath} (version ${vault.version}, ${fiches.length} fiches, ${slots.length} slots)`);
}

main().catch((e) => { console.error(e); process.exit(1); });
