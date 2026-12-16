// Rust guideline compliant 2026-11-30
//! Thin layer over the standard algorithms: Argon2id, AES-256-GCM and HPKE.
//!
//! No algorithm is implemented here; this module only fixes parameters and labels.

use std::fmt::{self, Debug, Formatter};

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use argon2::{Algorithm, Argon2, Params, Version as ArgonVersion};
use hpke::aead::AesGcm256;
use hpke::kdf::HkdfSha256;
use hpke::kem::X25519HkdfSha256;
use hpke::{Deserializable, Kem, OpModeR, OpModeS, Serializable};
use zeroize::Zeroizing;

use crate::error::{Kind, Result};

/// Size of every symmetric key, public key and Argon2id output.
pub(crate) const KEY_LEN: usize = 32;
/// Size of the Argon2id salt, the value recommended by RFC 9106.
pub(crate) const SALT_LEN: usize = 16;
/// Size of an AES-GCM nonce; 96 bits is the only size GCM uses without extra hashing.
pub(crate) const IV_LEN: usize = 12;

/// Plaintexts are padded to a multiple of this size, so that a ciphertext length says little.
///
/// Part of the format: 1 KiB hides short fields while adding a negligible amount to the file.
const PAD_BLOCK: usize = 1024;

/// HPKE `info` of a slot.
const SLOT_INFO: &[u8] = b"kinlight-v1/slot";

pub(crate) type SymKey = Zeroizing<[u8; KEY_LEN]>;

/// Fills an array with bytes from the system random number generator.
pub(crate) fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes)?;
    Ok(bytes)
}

/// Argon2id parameters and salt, common to the whole vault.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Kdf {
    pub(crate) salt: [u8; SALT_LEN],
    pub(crate) mem_kib: u32,
    pub(crate) iterations: u32,
    pub(crate) parallelism: u32,
}

impl Kdf {
    /// Default and minimum memory: 64 MiB, the memory-constrained profile of RFC 9106.
    ///
    /// Also the floor when reading a file: a lower value would let a forged file weaken the
    /// invitation code computed from it.
    pub(crate) const MEM_KIB: u32 = 64 * 1024;
    /// Default and minimum number of passes, from the same RFC 9106 profile.
    pub(crate) const ITERATIONS: u32 = 3;
    /// One lane: browsers run the code on a single thread.
    pub(crate) const PARALLELISM: u32 = 1;

    /// Upper bound accepted from a file, so that a forged file cannot exhaust memory (1 GiB).
    const MAX_MEM_KIB: u32 = 1024 * 1024;
    /// Upper bound accepted from a file, so that a forged file cannot freeze the page.
    const MAX_ITERATIONS: u32 = 16;

    /// Draws a fresh salt with the default parameters.
    pub(crate) fn generate() -> Result<Self> {
        Ok(Self {
            salt: random()?,
            mem_kib: Self::MEM_KIB,
            iterations: Self::ITERATIONS,
            parallelism: Self::PARALLELISM,
        })
    }

    /// Checks parameters read from a file against the accepted bounds.
    pub(crate) fn check(&self) -> Result<()> {
        let ok = (Self::MEM_KIB..=Self::MAX_MEM_KIB).contains(&self.mem_kib)
            && (Self::ITERATIONS..=Self::MAX_ITERATIONS).contains(&self.iterations)
            && self.parallelism == Self::PARALLELISM;
        if ok {
            Ok(())
        } else {
            Err(Kind::InvalidVault("key derivation parameters out of range").into())
        }
    }

    /// Runs Argon2id on `input`. Slow on purpose.
    pub(crate) fn derive(&self, input: &[u8]) -> SymKey {
        let params = Params::new(
            self.mem_kib,
            self.iterations,
            self.parallelism,
            Some(KEY_LEN),
        )
        .expect("parameters are checked when the vault is read");
        let mut out = SymKey::default();
        Argon2::new(Algorithm::Argon2id, ArgonVersion::V0x13, params)
            .hash_password_into(input, &self.salt, out.as_mut_slice())
            .expect("salt and output sizes are constants accepted by Argon2");
        out
    }
}

/// X25519 public key of a person. Not a secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PublicKey(pub(crate) [u8; KEY_LEN]);

/// X25519 key pair of a person, recomputed from the passphrase at each opening.
pub(crate) struct Identity {
    secret: <X25519HkdfSha256 as Kem>::PrivateKey,
    public: PublicKey,
}

impl Identity {
    /// Turns an Argon2id output into a key pair with HPKE `DeriveKeyPair` (RFC 9180, 7.1.3).
    pub(crate) fn from_seed(seed: &SymKey) -> Self {
        let (secret, public) = X25519HkdfSha256::derive_keypair(seed.as_slice());
        Self {
            secret,
            public: PublicKey(public.to_bytes().into()),
        }
    }

    pub(crate) fn public(&self) -> PublicKey {
        self.public
    }
}

impl Debug for Identity {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Identity")
            .field("public", &self.public)
            .finish_non_exhaustive()
    }
}

/// A slot encrypted to one person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SealedSlot {
    /// HPKE encapsulated key.
    pub(crate) enc: [u8; KEY_LEN],
    pub(crate) ct: Vec<u8>,
}

impl SealedSlot {
    /// Encrypts `plaintext` to `recipient`. The vault `version` is authenticated with it.
    pub(crate) fn seal(recipient: PublicKey, version: &str, plaintext: &[u8]) -> Result<Self> {
        type Public = <X25519HkdfSha256 as Kem>::PublicKey;
        // Fails only for a degenerate public key, which no honest page can produce.
        let sealed = Public::from_bytes(&recipient.0).and_then(|key| {
            hpke::single_shot_seal::<AesGcm256, HkdfSha256, X25519HkdfSha256>(
                &OpModeS::Base,
                &key,
                SLOT_INFO,
                plaintext,
                version.as_bytes(),
            )
        });
        let Ok((enc, ct)) = sealed else {
            return Err(Kind::Encryption.into());
        };
        Ok(Self {
            enc: enc.to_bytes().into(),
            ct,
        })
    }

    /// Decrypts the slot, or returns `None` when it belongs to someone else.
    pub(crate) fn open(&self, person: &Identity, version: &str) -> Option<Zeroizing<Vec<u8>>> {
        type Encapped = <X25519HkdfSha256 as Kem>::EncappedKey;
        let enc = Encapped::from_bytes(&self.enc).ok()?;
        hpke::single_shot_open::<AesGcm256, HkdfSha256, X25519HkdfSha256>(
            &OpModeR::Base,
            &person.secret,
            &enc,
            SLOT_INFO,
            &self.ct,
            version.as_bytes(),
        )
        .ok()
        .map(Zeroizing::new)
    }
}

/// A fiche encrypted with its own random key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SealedBody {
    pub(crate) iv: [u8; IV_LEN],
    pub(crate) ct: Vec<u8>,
}

impl SealedBody {
    /// Encrypts `plaintext` with a fresh key, which is returned next to the ciphertext.
    ///
    /// The vault `version` and the fiche `id` are authenticated with it, so a fiche can be neither
    /// swapped with another one nor taken from an older copy.
    pub(crate) fn seal(version: &str, id: &str, plaintext: &[u8]) -> Result<(SymKey, Self)> {
        let key: SymKey = Zeroizing::new(random()?);
        let iv = random()?;
        let payload = Payload {
            msg: plaintext,
            aad: &fiche_aad(version, id),
        };
        match cipher(&key).encrypt(&Nonce::from(iv), payload) {
            Ok(ct) => Ok((key, Self { iv, ct })),
            Err(aes_gcm::Error) => Err(Kind::Encryption.into()),
        }
    }

    /// Decrypts the fiche, or returns `None` when key, id, version or content do not match.
    pub(crate) fn open(&self, key: &SymKey, version: &str, id: &str) -> Option<Zeroizing<Vec<u8>>> {
        let payload = Payload {
            msg: &self.ct,
            aad: &fiche_aad(version, id),
        };
        cipher(key)
            .decrypt(&Nonce::from(self.iv), payload)
            .ok()
            .map(Zeroizing::new)
    }
}

fn cipher(key: &SymKey) -> Aes256Gcm {
    Aes256Gcm::new(&Key::<Aes256Gcm>::from(**key))
}

fn fiche_aad(version: &str, id: &str) -> Vec<u8> {
    format!("kinlight-v1/fiche/{version}/{id}").into_bytes()
}

/// Pads JSON text with trailing spaces, which every JSON parser ignores.
pub(crate) fn pad(json: &mut Zeroizing<Vec<u8>>) {
    let padded = json.len().next_multiple_of(PAD_BLOCK);
    json.resize(padded, b' ');
}

#[cfg(test)]
mod tests {
    use super::*;

    const VERSION: &str = "20261216_112543";

    fn hex<const N: usize>(text: &str) -> [u8; N] {
        assert_eq!(text.len(), 2 * N);
        std::array::from_fn(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
    }

    fn identity(seed: u8) -> Identity {
        Identity::from_seed(&Zeroizing::new([seed; KEY_LEN]))
    }

    /// RFC 9106, section 5.3.
    #[test]
    fn argon2id_matches_rfc_9106() {
        let params = argon2::ParamsBuilder::new()
            .m_cost(32)
            .t_cost(3)
            .p_cost(4)
            .data(argon2::AssociatedData::new(&[4; 12]).unwrap())
            .build()
            .unwrap();
        let mut tag = [0; 32];
        Argon2::new_with_secret(&[3; 8], Algorithm::Argon2id, ArgonVersion::V0x13, params)
            .unwrap()
            .hash_password_into(&[1; 32], &[2; 16], &mut tag)
            .unwrap();
        let expected = "0d640df58d78766c08c037a34a8b53c9d01ef0452d75b65eb52520e96b01e659";
        assert_eq!(tag, hex(expected));
    }

    /// GCM specification (McGrew and Viega), test case 14.
    #[test]
    fn aes_256_gcm_matches_the_gcm_specification() {
        let ct: [u8; 32] = hex("cea7403d4d606b6e074ec5d3baf39d18d0d1c8a799996bf0265b98b5d48ab919");
        let plain = cipher(&SymKey::default())
            .decrypt(&Nonce::from([0; IV_LEN]), ct.as_slice())
            .unwrap();
        assert_eq!(plain, [0; 16]);
    }

    /// RFC 9180, appendix A.1.1 (`ikmR`, `pkRm`).
    #[test]
    fn key_pair_matches_rfc_9180() {
        let seed = hex("6db9df30aa07dd42ee5e8181afdb977e538f5e1fec8a06223f33f7013e525037");
        let expected = hex("3948cfe0ad1ddb695d780e59077195da6c56506b027329794ab02bca80815c4d");
        let person = Identity::from_seed(&Zeroizing::new(seed));
        assert_eq!(person.public(), PublicKey(expected));
    }

    #[test]
    fn derivation_depends_on_the_salt() {
        let one = Kdf::generate().unwrap();
        let two = Kdf::generate().unwrap();
        assert_eq!(one.derive(b"FAKE"), one.derive(b"FAKE"));
        assert_ne!(one.derive(b"FAKE"), two.derive(b"FAKE"));
    }

    #[test]
    fn weakened_or_excessive_parameters_are_rejected() {
        let good = Kdf::generate().unwrap();
        assert!(good.check().is_ok());
        let mut weak_memory = good;
        weak_memory.mem_kib = Kdf::MEM_KIB - 1;
        let mut huge_memory = good;
        huge_memory.mem_kib = u32::MAX;
        let mut few_passes = good;
        few_passes.iterations = 1;
        let mut many_passes = good;
        many_passes.iterations = u32::MAX;
        let mut no_lane = good;
        no_lane.parallelism = 0;
        for bad in [weak_memory, huge_memory, few_passes, many_passes, no_lane] {
            assert!(bad.check().unwrap_err().is_invalid_vault());
        }
    }

    #[test]
    fn fiche_opens_only_with_matching_key_version_id_and_content() {
        let (key, body) = SealedBody::seal(VERSION, "f_1", b"fake").unwrap();
        assert_eq!(body.open(&key, VERSION, "f_1").unwrap().as_slice(), b"fake");

        assert!(body.open(&SymKey::default(), VERSION, "f_1").is_none());
        assert!(body.open(&key, "20991231_235959", "f_1").is_none());
        assert!(body.open(&key, VERSION, "f_2").is_none());
        for i in 0..body.ct.len() {
            let mut damaged = body.clone();
            damaged.ct[i] ^= 1;
            assert!(damaged.open(&key, VERSION, "f_1").is_none());
        }
    }

    #[test]
    fn each_fiche_gets_a_fresh_key_and_iv() {
        let (key_a, a) = SealedBody::seal(VERSION, "f_1", b"fake").unwrap();
        let (key_b, b) = SealedBody::seal(VERSION, "f_1", b"fake").unwrap();
        assert_ne!(key_a, key_b);
        assert_ne!(a.iv, b.iv);
    }

    #[test]
    fn slot_opens_only_for_its_owner_and_version() {
        let (pierre, paul) = (identity(1), identity(2));
        let slot = SealedSlot::seal(pierre.public(), VERSION, b"fake").unwrap();
        assert_eq!(slot.open(&pierre, VERSION).unwrap().as_slice(), b"fake");
        assert!(slot.open(&paul, VERSION).is_none());
        assert!(slot.open(&pierre, "20991231_235959").is_none());
    }

    #[test]
    fn degenerate_public_key_is_refused() {
        assert!(SealedSlot::seal(PublicKey([0; KEY_LEN]), VERSION, b"fake").is_err());
    }

    #[test]
    fn padding_is_ignored_by_json_and_hides_the_length() {
        let mut short = Zeroizing::new(br#"{"a":1}"#.to_vec());
        let mut long = Zeroizing::new(format!(r#"{{"a":"{}"}}"#, "x".repeat(900)).into_bytes());
        pad(&mut short);
        pad(&mut long);
        assert_eq!(short.len(), long.len());
        let value: serde_json::Value = serde_json::from_slice(&short).unwrap();
        assert_eq!(value["a"], 1);
    }

    #[test]
    fn debug_hides_the_secret_key() {
        let person = identity(7);
        let secret = format!("{:?}", person.secret.to_bytes());
        assert!(!format!("{person:?}").contains(&secret));
    }
}
