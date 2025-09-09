//! yk-crypto: gestion des clés/identités (Ed25519)

use ed25519_dalek::{Signer, SigningKey, VerifyingKey, Signature};
use rand::rngs::OsRng;
use zeroize::Zeroize;

pub struct Keypair {
    sk: SigningKey,
}

impl Keypair {
    pub fn generate() -> Self {
        let mut rng = OsRng;
        let sk = SigningKey::generate(&mut rng);
        Self { sk }
    }

    pub fn public_key_bytes(&self) -> [u8; 32] {
        self.sk.verifying_key().to_bytes()
    }

    pub fn sign(&self, msg: &[u8]) -> [u8; 64] {
        let sig: Signature = self.sk.sign(msg);
        sig.to_bytes()
    }

    pub fn verify(&self, msg: &[u8], sig: &[u8; 64]) -> bool {
        let vk: VerifyingKey = self.sk.verifying_key();
        let sig = Signature::from_bytes(sig);
        vk.verify_strict(msg, &sig).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_and_verify() {
        let kp = Keypair::generate();
        let msg = b"hello";
        let sig = kp.sign(msg);
        assert!(kp.verify(msg, &sig));
        assert!(!kp.verify(b"bye", &sig));
    }
}

impl Drop for Keypair {
    fn drop(&mut self) {
        // Best-effort wipe
        let mut sk_bytes = self.sk.to_bytes();
        sk_bytes.zeroize();
    }
}
