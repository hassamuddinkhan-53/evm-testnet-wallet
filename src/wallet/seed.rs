// src/wallet/seed.rs
use bip39::Mnemonic;
use rand::RngCore;

/// Generate a new BIP-39 mnemonic phrase.
/// Supports 12, 15, 18, 21, or 24 words.
/// Uses secure OS randomness for entropy.
pub fn generate_mnemonic(word_count: usize) -> Result<Mnemonic, bip39::Error> {
    let entropy_bits = match word_count {
        12 => 128,
        15 => 160,
        18 => 192,
        21 => 224,
        24 => 256,
        _ => return Err(bip39::Error::BadWordCount(word_count)),
    };
    let entropy_bytes = entropy_bits / 8;
    let mut entropy = vec![0u8; entropy_bytes];
    rand::thread_rng().fill_bytes(&mut entropy);
    Mnemonic::from_entropy(&entropy)
}

/// Validate and parse a BIP-39 mnemonic phrase.
/// Returns the Mnemonic if valid, error otherwise.
pub fn validate_mnemonic(phrase: &str) -> Result<Mnemonic, bip39::Error> {
    Mnemonic::parse_normalized(phrase)
}