use rsa::sha2::Sha256;
use rsa::signature::{Keypair, RandomizedSigner, SignatureEncoding, Verifier};
use rsa::{Pss, RsaPrivateKey, RsaPublicKey};

fn main() {
    let mut rng = rand::thread_rng();
    let bits = 2048;
    let private_key = RsaPrivateKey::new(&mut rng, bits).expect("Failed to generate key");

    let message = b"hello world";

    // 使用默认 salt_len（等于哈希输出长度）：
    let padding = Pss::new::<Sha256>();

    let signature = private_key
        .sign(padding, message)
        .expect("Failed to sign message");

    println!("Signature: {:?}", signature);
}