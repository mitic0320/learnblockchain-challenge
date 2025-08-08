use tiny_keccak::{Hasher, Keccak};

pub fn calculate_hash_with_prefix(prefix: &str, diffculty: usize) -> (String, String) {
    let mut nonce = 0;
    let target = "0".repeat(diffculty);

    loop {
        let input = format!("{}{}", prefix, nonce);
        let mut hasher = Keccak::v256();
        let mut hash = [0u8; 32];
        hasher.update(input.as_bytes());
        hasher.finalize(&mut hash);
        let hash_hex = hex::encode(hash);

        if hash_hex.starts_with(&target) {
            return (input, hash_hex);
        }

        nonce += 1;
    }
}

