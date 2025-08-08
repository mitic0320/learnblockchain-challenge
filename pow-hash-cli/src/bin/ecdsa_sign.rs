use k256::ecdsa::{SigningKey, VerifyingKey};
use k256::ecdsa::signature::Verifier;
use pow_hash_cli::calculate_hash_with_prefix;
use rand_core::OsRng;

fn main() {
  let signing_key = SigningKey::random(&mut OsRng);
  let verifying_key = VerifyingKey::from(&signing_key);
  println!("Private key: {:?}", signing_key.to_bytes());
  println!("Public key: {:?}", verifying_key.to_sec1_bytes());
  let (input, hash_str) = calculate_hash_with_prefix("Mitic", 4);
  
  println!("POW Input: {}", input);
  println!("POW Hash: {}", hash_str);

  let (signature, recover_id) = signing_key.sign_recoverable(input.as_bytes())
    .expect("Failed to sign message");
  println!("Signature: {}, {}, {}", signature.r(), signature.s(), recover_id.to_byte());

  let is_ok = verifying_key.verify(input.as_bytes(), &signature).is_ok();
  println!("Signature is valid: {}", is_ok);
}