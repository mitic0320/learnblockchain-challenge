use pow_hash_cli::calculate_hash_with_prefix;
use rsa::sha2::Sha256;
use rsa::signature::{Keypair, RandomizedSigner, SignatureEncoding, Verifier};
use rsa::{Pss, RsaPrivateKey, RsaPublicKey};
use tiny_keccak::{Hasher, Keccak};

pub fn generate_rsa_keys() -> (RsaPrivateKey, RsaPublicKey) {
  let mut rng = rand::thread_rng();
  let bits = 2048;
  let private_key = RsaPrivateKey::new(&mut rng, bits).expect("failed to generate a private key");
  let public_key = RsaPublicKey::from(&private_key);

  (private_key, public_key)
}

pub fn sign_message(message: &str, private_key: &RsaPrivateKey) -> Vec<u8> {
  let mut rng = rand::thread_rng();
  let padding = Pss::new::<Sha256>();
  let mut hasher = Keccak::v256();
  let mut hash = [0u8; 32];
  hasher.update(message.as_bytes());
  hasher.finalize(&mut hash);
  let signature = private_key.sign_with_rng(&mut rng, padding, &hash).expect("Failed to sign message");
  
  signature.to_vec()
}

pub fn verify_signature(message: &str, signature: &[u8], public_key: &RsaPublicKey) -> bool {
  let padding = Pss::new_with_salt::<Sha256>(32);
  let mut hasher = Keccak::v256();
  let mut hash = [0u8; 32];
  hasher.update(message.as_bytes());
  hasher.finalize(&mut hash);
  public_key.verify(padding, &hash, signature).is_ok()
}

fn main() {
  let prefix = "Mitic";
  let (input, hash_str) = calculate_hash_with_prefix(prefix, 4);
  let (private_key, public_key) = generate_rsa_keys();

  let signature = sign_message(&input, &private_key);

  let is_ok = verify_signature(&input, signature.as_slice(), &public_key);

  println!("Is valid: {}", is_ok);
}