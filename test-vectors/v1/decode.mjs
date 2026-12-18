// Independent kinlight-v1 decoder, written from docs/FORMAT-v1.md only. It shares no code with
// the Rust crates and uses nothing but the modules built into Node.js (24.7 or later, for Argon2).
//
//   node test-vectors/v1/decode.mjs                  checks the sample vault
//   node test-vectors/v1/decode.mjs <vault file>     decrypts a vault (HTML or JSON), passphrase asked on stdin
import assert from "node:assert/strict";
import * as crypto from "node:crypto";
import { readFileSync } from "node:fs";
import { createInterface } from "node:readline/promises";

const utf8 = (text) => Buffer.from(text, "utf8");
const b64 = (text) => Buffer.from(text, "base64");
const u16 = (n) => Buffer.from([n >> 8, n & 255]);
const sha256 = (...parts) => crypto.createHash("sha256").update(Buffer.concat(parts)).digest();
const hmac = (key, data) => crypto.createHmac("sha256", key).update(data).digest();

// ---------- section 1: container ----------

// Accepts the whole page or its JSON block alone.
function readVault(path) {
  const text = readFileSync(path, "utf8");
  const block = /<script id="kinlight-vault"[^>]*>([^<]*)<\/script>/.exec(text);
  return JSON.parse(block ? block[1] : text);
}

// ---------- section 3: standard algorithms ----------

function argon2id(message, kdf) {
  return crypto.argon2Sync("argon2id", {
    message, nonce: b64(kdf.salt), memory: kdf.memKiB, passes: kdf.iterations,
    parallelism: kdf.parallelism, tagLength: 32,
  });
}

function aesGcmOpen(key, iv, aad, ct) {
  const decipher = crypto.createDecipheriv("aes-256-gcm", key, iv);
  decipher.setAAD(aad);
  decipher.setAuthTag(ct.subarray(-16));
  return Buffer.concat([decipher.update(ct.subarray(0, -16)), decipher.final()]);
}

// Raw X25519 keys need a fixed DER header before Node accepts them.
const privateKey = (raw) => crypto.createPrivateKey({
  key: Buffer.concat([Buffer.from("302e020100300506032b656e04220420", "hex"), raw]), format: "der", type: "pkcs8",
});
const publicKey = (raw) => crypto.createPublicKey({
  key: Buffer.concat([Buffer.from("302a300506032b656e032100", "hex"), raw]), format: "der", type: "spki",
});
const x25519 = (sk, pk) => crypto.diffieHellman({ privateKey: privateKey(sk), publicKey: publicKey(pk) });
const x25519Public = (sk) =>
  crypto.createPublicKey(privateKey(sk)).export({ format: "der", type: "spki" }).subarray(-32);

// ---------- section 4: HPKE in detail ----------

const KEM = Buffer.concat([utf8("KEM"), u16(0x0020)]);
const HPKE = Buffer.concat([utf8("HPKE"), u16(0x0020), u16(0x0001), u16(0x0002)]);
const NONE = Buffer.alloc(0);

function labeledExtract(suite, salt, label, ikm) {
  return hmac(salt, Buffer.concat([utf8("HPKE-v1"), suite, utf8(label), ikm]));
}

// Every output is at most 32 bytes, so HKDF-Expand needs a single block.
function labeledExpand(suite, prk, label, info, length) {
  const full = Buffer.concat([u16(length), utf8("HPKE-v1"), suite, utf8(label), info]);
  return hmac(prk, Buffer.concat([full, Buffer.from([1])])).subarray(0, length);
}

function deriveKeyPair(seed) {
  const prk = labeledExtract(KEM, NONE, "dkp_prk", seed);
  const sk = labeledExpand(KEM, prk, "sk", NONE, 32);
  return { sk, pk: x25519Public(sk) };
}

function openBase(enc, { sk, pk }, info, aad, ct) {
  const prk = labeledExtract(KEM, NONE, "eae_prk", x25519(sk, enc));
  const shared = labeledExpand(KEM, prk, "shared_secret", Buffer.concat([enc, pk]), 32);
  const context = Buffer.concat([
    Buffer.from([0]),
    labeledExtract(HPKE, NONE, "psk_id_hash", NONE),
    labeledExtract(HPKE, NONE, "info_hash", info),
  ]);
  const secret = labeledExtract(HPKE, shared, "secret", NONE);
  const key = labeledExpand(HPKE, secret, "key", context, 32);
  const nonce = labeledExpand(HPKE, secret, "base_nonce", context, 12);
  return aesGcmOpen(key, nonce, aad, ct);
}

// ---------- section 4: opening a vault ----------

function personKeys(vault, passphrase) {
  const upper = passphrase.replace(/[a-z]/g, (c) => c.toUpperCase());
  return deriveKeyPair(argon2id(utf8(upper), vault.kdf));
}

// Returns null when the passphrase is wrong.
function openVault(vault, passphrase) {
  assert.equal(vault.format, "kinlight-v1", "unknown format");
  const person = personKeys(vault, passphrase);
  for (const slot of vault.slots) {
    let plain;
    try {
      plain = openBase(b64(slot.enc), person, utf8("kinlight-v1/slot"), utf8(vault.version), b64(slot.ct));
    } catch {
      continue; // slot of someone else
    }
    const body = JSON.parse(plain.toString("utf8"));
    const entries = Object.entries(body.keys).map(([id, key]) => {
      const entry = vault.entries.find((f) => f.id === id);
      const aad = utf8(`kinlight-v1/entry/${vault.version}/${id}`);
      return JSON.parse(aesGcmOpen(b64(key), b64(entry.iv), aad, b64(entry.ct)).toString("utf8"));
    });
    return { kind: body.kind, firstName: body.firstName, lastName: body.lastName, entries };
  }
  return null;
}

// ---------- section 7: invitation ----------

function base32(bytes) {
  const bits = [...bytes].map((b) => b.toString(2).padStart(8, "0")).join("");
  return bits.match(/.{5}/g).map((five) => "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"[parseInt(five, 2)]).join("");
}

function invitation(vault, passphrase, words) {
  const { pk } = personKeys(vault, passphrase);
  const tag = sha256(utf8("kinlight-v1/vault-tag"), b64(vault.kdf.salt)).subarray(0, 4);
  const checksum = sha256(utf8("kinlight-v1/code-checksum"), tag, pk).subarray(0, 4);
  const code = ["KL1", ...base32(Buffer.concat([tag, pk, checksum])).match(/.{4}/g)].join("-");
  const digest = argon2id(Buffer.concat([utf8("kinlight-v1/control-words"), pk]), vault.kdf);
  const bits = [...digest].map((b) => b.toString(2).padStart(8, "0")).join("");
  const controlWords = [0, 1, 2, 3].map((i) => words[parseInt(bits.slice(11 * i, 11 * i + 11), 2)]);
  return { code, controlWords };
}

// ---------- command line ----------

const here = (path) => new URL(path, import.meta.url);
const readJson = (path) => JSON.parse(readFileSync(path, "utf8"));

function checkSample() {
  const vault = readJson(here("family.vault.json"));
  const expected = readJson(here("family.expected.json"));
  const list = readFileSync(here("../../crates/kinlight-core/src/bip39_english.txt"), "utf8").trim().split(/\r?\n/);
  const byTitle = (a, b) => (a.title < b.title ? -1 : 1);
  for (const { passphrase, invitation: invited, ...view } of expected.people) {
    const opened = openVault(vault, passphrase);
    assert.ok(opened, `no slot opens for ${view.kind} ${view.firstName}`);
    opened.entries.sort(byTitle);
    view.entries.sort(byTitle);
    assert.deepEqual(opened, view);
    if (invited) assert.deepEqual(invitation(vault, passphrase, list), invited);
    console.log(`ok: ${view.kind}, ${view.entries.length} entries${invited ? ", invitation" : ""}`);
  }
  for (const wrong of expected.wrongPassphrases) assert.equal(openVault(vault, wrong), null);
  console.log(`ok: ${expected.wrongPassphrases.length} wrong passphrases refused`);
}

const [file] = process.argv.slice(2);
if (file) {
  const input = createInterface({ input: process.stdin, output: process.stderr });
  const opened = openVault(readVault(file), await input.question("Passphrase: "));
  input.close();
  console.log(opened ? JSON.stringify(opened, null, 2) : "Wrong passphrase.");
  process.exitCode = opened ? 0 : 1;
} else {
  checkSample();
}
