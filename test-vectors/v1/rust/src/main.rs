//! Independent `kinlight-v1` decoder, written from `docs/FORMAT-v1.md` only. It shares no code
//! with the crates of Kinlight. HPKE is written by hand, the primitives come from known libraries.
//!
//! ```text
//! cargo run                     checks the sample vault
//! cargo run -- <vault file>     decrypts a vault (HTML or JSON), passphrase asked
//! ```

use std::error::Error;
use std::io::{self, IsTerminal};
use std::process::ExitCode;
use std::{env, fs};

use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use base64ct::{Base64, Encoding};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use x25519_dalek::{X25519_BASEPOINT_BYTES, x25519};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const SAMPLE_VAULT: &str = include_str!("../family.vault.json");
const SAMPLE_EXPECTED: &str = include_str!("../family.expected.json");
/// The 2048 words of BIP-39, part of the format (section 4).
const WORDS: &str = include_str!("../bip39_english.txt");

fn main() -> Result<ExitCode> {
    match env::args_os().nth(1) {
        None => check_sample().map(|()| ExitCode::SUCCESS),
        Some(path) => {
            // Damaged bytes elsewhere in the page must not prevent from reading the vault.
            let bytes = fs::read(path)?;
            let vault = read_vault(&String::from_utf8_lossy(&bytes))?;
            let Some(opened) = open_vault(&vault, &ask_passphrase()?)? else {
                println!("Wrong passphrase.");
                return Ok(ExitCode::FAILURE);
            };
            println!("{}", serde_json::to_string_pretty(&opened)?);
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Reads the passphrase without showing it, or from the first line of a redirected input.
fn ask_passphrase() -> io::Result<String> {
    if io::stdin().is_terminal() {
        return rpassword::prompt_password("Passphrase (nothing appears while you type): ");
    }
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line.trim_end_matches(['\r', '\n']).to_owned())
}

// ---------- section 1: container ----------

/// Accepts the whole page or its JSON block alone.
fn read_vault(text: &str) -> Result<Value> {
    let block = text
        .split_once(r#"<script id="kinlight-vault""#)
        .and_then(|(_, rest)| rest.split_once('>'))
        .and_then(|(_, rest)| rest.split_once('<'))
        .map_or(text, |(block, _)| block);
    Ok(serde_json::from_str(block)?)
}

fn text(value: &Value) -> Result<&str> {
    Ok(value.as_str().ok_or("damaged vault: a text is missing")?)
}

fn bytes(value: &Value) -> Result<Vec<u8>> {
    Ok(Base64::decode_vec(text(value)?).map_err(|error| error.to_string())?)
}

// ---------- section 3: standard algorithms ----------

fn argon2id(message: &[u8], kdf: &Value) -> Result<[u8; 32]> {
    let number = |name: &str| kdf[name].as_u64().and_then(|n| u32::try_from(n).ok());
    // The bounds of section 2: without the lower ones, a forged file could weaken a passphrase.
    let (Some(memory @ 65_536..=1_048_576), Some(passes @ 3..=16), Some(1)) = (
        number("memKiB"),
        number("iterations"),
        number("parallelism"),
    ) else {
        return Err("key derivation parameters out of bounds".into());
    };
    let params = Params::new(memory, passes, 1, Some(32)).map_err(|error| error.to_string())?;
    let mut output = [0; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(message, &bytes(&kdf["salt"])?, &mut output)
        .map_err(|error| error.to_string())?;
    Ok(output)
}

fn aes_gcm_open(key: &[u8], iv: &[u8], aad: &[u8], ct: &[u8]) -> Result<Vec<u8>> {
    let cipher = Aes256Gcm::new_from_slice(key)?;
    let payload = Payload { msg: ct, aad };
    Ok(cipher.decrypt(&Nonce::try_from(iv)?, payload)?)
}

fn sha256(parts: &[&[u8]]) -> Vec<u8> {
    Sha256::digest(parts.concat()).to_vec()
}

// ---------- section 4: HPKE in detail ----------

const KEM: &[u8] = b"KEM\x00\x20";
const HPKE: &[u8] = b"HPKE\x00\x20\x00\x01\x00\x02";

/// HMAC-SHA256, which is also HKDF-Extract.
fn hmac(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(data);
    mac.finalize().into_bytes().into()
}

fn labeled_extract(suite: &[u8], salt: &[u8], label: &str, ikm: &[u8]) -> [u8; 32] {
    hmac(salt, &[b"HPKE-v1", suite, label.as_bytes(), ikm].concat())
}

/// Every output is at most 32 bytes, so HKDF-Expand needs a single block.
fn labeled_expand(suite: &[u8], prk: &[u8], label: &str, info: &[u8], length: u8) -> Vec<u8> {
    let size = [0, length];
    let block = [
        &size,
        b"HPKE-v1".as_slice(),
        suite,
        label.as_bytes(),
        info,
        &[1],
    ]
    .concat();
    hmac(prk, &block)[..usize::from(length)].to_vec()
}

struct KeyPair {
    sk: [u8; 32],
    pk: [u8; 32],
}

fn derive_key_pair(seed: &[u8]) -> Result<KeyPair> {
    let prk = labeled_extract(KEM, b"", "dkp_prk", seed);
    let sk: [u8; 32] = labeled_expand(KEM, &prk, "sk", b"", 32)
        .as_slice()
        .try_into()?;
    Ok(KeyPair {
        sk,
        pk: x25519(sk, X25519_BASEPOINT_BYTES),
    })
}

fn open_base(enc: &[u8], keys: &KeyPair, info: &[u8], aad: &[u8], ct: &[u8]) -> Result<Vec<u8>> {
    let dh = x25519(keys.sk, enc.try_into()?);
    let prk = labeled_extract(KEM, b"", "eae_prk", &dh);
    let shared = labeled_expand(KEM, &prk, "shared_secret", &[enc, &keys.pk].concat(), 32);
    let context = [
        [0].as_slice(),
        &labeled_extract(HPKE, b"", "psk_id_hash", b""),
        &labeled_extract(HPKE, b"", "info_hash", info),
    ]
    .concat();
    let secret = labeled_extract(HPKE, &shared, "secret", b"");
    let key = labeled_expand(HPKE, &secret, "key", &context, 32);
    let nonce = labeled_expand(HPKE, &secret, "base_nonce", &context, 12);
    aes_gcm_open(&key, &nonce, aad, ct)
}

// ---------- section 4: opening a vault ----------

fn person_keys(vault: &Value, passphrase: &str) -> Result<KeyPair> {
    let upper = passphrase.to_ascii_uppercase();
    derive_key_pair(&argon2id(upper.as_bytes(), &vault["kdf"])?)
}

/// Returns `None` when the passphrase is wrong.
fn open_vault(vault: &Value, passphrase: &str) -> Result<Option<Value>> {
    if vault["format"] != "kinlight-v1" {
        return Err("unknown format".into());
    }
    let person = person_keys(vault, passphrase)?;
    let version = text(&vault["version"])?;
    let slots = vault["slots"].as_array().ok_or("damaged vault: no slot")?;
    // Only the slot of this person opens, the others belong to someone else.
    let Some(plain) = slots.iter().find_map(|slot| {
        let (enc, ct) = (bytes(&slot["enc"]).ok()?, bytes(&slot["ct"]).ok()?);
        open_base(&enc, &person, b"kinlight-v1/slot", version.as_bytes(), &ct).ok()
    }) else {
        return Ok(None);
    };
    let body: Value = serde_json::from_slice(&plain)?;
    let mut entries = Vec::new();
    for (id, key) in body["keys"].as_object().ok_or("damaged slot: no key")? {
        match open_entry(vault, version, id, key) {
            Ok(entry) => entries.push(entry),
            Err(_) => eprintln!("WARNING: a damaged entry cannot be shown. Try another copy."),
        }
    }
    Ok(Some(json!({
        "kind": body["kind"],
        "firstName": body["firstName"],
        "lastName": body["lastName"],
        "entries": entries,
    })))
}

fn open_entry(vault: &Value, version: &str, id: &str, key: &Value) -> Result<Value> {
    let entry = vault["entries"]
        .as_array()
        .and_then(|entries| entries.iter().find(|entry| entry["id"] == id))
        .ok_or("missing entry")?;
    let aad = format!("kinlight-v1/entry/{version}/{id}");
    let (iv, ct) = (bytes(&entry["iv"])?, bytes(&entry["ct"])?);
    let plain = aes_gcm_open(&bytes(key)?, &iv, aad.as_bytes(), &ct)?;
    Ok(serde_json::from_slice(&plain)?)
}

// ---------- section 7: invitation ----------

/// The `count` bits of `data` that start at bit `first`, most significant first.
/// Bits past the end are zeros.
fn bits(data: &[u8], first: usize, count: usize) -> usize {
    (first..first + count).fold(0, |number, i| {
        let byte = data.get(i / 8).copied().unwrap_or(0);
        number << 1 | usize::from(byte >> (7 - i % 8) & 1)
    })
}

/// Standard Base32 (RFC 4648, section 6), without padding.
fn base32(data: &[u8]) -> String {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    (0..(data.len() * 8).div_ceil(5))
        .map(|i| char::from(ALPHABET[bits(data, 5 * i, 5)]))
        .collect()
}

/// The invitation code and the 4 control words of one person.
fn invitation(vault: &Value, passphrase: &str) -> Result<Value> {
    let pk = person_keys(vault, passphrase)?.pk;
    let salt = bytes(&vault["kdf"]["salt"])?;
    let tag = &sha256(&[b"kinlight-v1/vault-tag", &salt])[..4];
    let checksum = &sha256(&[b"kinlight-v1/code-checksum", tag, &pk])[..4];
    let letters = base32(&[tag, &pk, checksum].concat());
    let mut code = String::from("KL1");
    for (i, letter) in letters.chars().enumerate() {
        if i % 4 == 0 {
            code.push('-');
        }
        code.push(letter);
    }
    let message = [b"kinlight-v1/control-words".as_slice(), &pk].concat();
    let digest = argon2id(&message, &vault["kdf"])?;
    let words: Vec<&str> = WORDS.lines().collect();
    let control_words: Vec<&str> = (0..4).map(|i| words[bits(&digest, 11 * i, 11)]).collect();
    Ok(json!({ "code": code, "controlWords": control_words }))
}

// ---------- check of the sample vault ----------

fn sort_by_title(view: &mut Value) {
    if let Some(entries) = view["entries"].as_array_mut() {
        entries.sort_by(|a, b| a["title"].as_str().cmp(&b["title"].as_str()));
    }
}

fn check_sample() -> Result<()> {
    let vault = read_vault(SAMPLE_VAULT)?;
    let expected: Value = serde_json::from_str(SAMPLE_EXPECTED)?;
    for person in expected["people"].as_array().ok_or("no people")? {
        let mut view = person.as_object().ok_or("not a person")?.clone();
        let passphrase = view.remove("passphrase").ok_or("no passphrase")?;
        let passphrase = text(&passphrase)?;
        let invited = view.remove("invitation");
        let mut view = Value::Object(view);

        let mut opened = open_vault(&vault, passphrase)?.ok_or("no slot opens")?;
        sort_by_title(&mut opened);
        sort_by_title(&mut view);
        // No `assert_eq!`: it would print the entries, and passwords are never printed by a check.
        if opened != view {
            return Err(format!("unexpected content for the {}", view["kind"]).into());
        }
        if let Some(invited) = &invited
            && invitation(&vault, passphrase)? != *invited
        {
            return Err("unexpected invitation code or control words".into());
        }
        println!(
            "ok: {}, {} entries{}",
            text(&view["kind"])?,
            view["entries"].as_array().map_or(0, Vec::len),
            if invited.is_some() {
                ", invitation"
            } else {
                ""
            },
        );
    }
    let wrong = expected["wrongPassphrases"]
        .as_array()
        .ok_or("no wrong passphrase")?;
    for passphrase in wrong {
        if open_vault(&vault, text(passphrase)?)?.is_some() {
            return Err("a wrong passphrase opens the vault".into());
        }
    }
    println!("ok: {} wrong passphrases refused", wrong.len());
    Ok(())
}
