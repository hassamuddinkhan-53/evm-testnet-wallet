use std::fs;
use bip39::Mnemonic;
use hmac::Hmac;
use pbkdf2::pbkdf2;
use sha2::Sha512;
use ed25519_dalek::{SecretKey, PublicKey};
use solana_sdk::signature::Signer;

fn mnemonic_to_seed(mnemonic: &Mnemonic, passphrase: &str) -> [u8; 64] {
    let mut seed = [0u8; 64];
    let _ = pbkdf2::<Hmac<Sha512>>(
        mnemonic.to_string().as_bytes(),
        format!("mnemonic{}", passphrase).as_bytes(),
        2048,
        &mut seed,
    );
    seed
}

fn derive_solana_keypair(seed: &[u8]) -> Result<[u8; 64], String> {
    use hmac::{Hmac, Mac};
    use sha2::{Sha512, Digest};
    type HmacSha512 = Hmac<Sha512>;

    let mut derived_key = [0u8; 32];
    let mut chain_code = [0u8; 32];

    // Initial HMAC key: "ed25519 seed"
    let mut mac = HmacSha512::new_from_slice(b"ed25519 seed")
        .map_err(|e| format!("HMAC initialization failed: {}", e))?;
    mac.update(seed);
    let result = mac.finalize().into_bytes();
    derived_key.copy_from_slice(&result[..32]);
    chain_code.copy_from_slice(&result[32..]);

    // Derive m/44' (hardened)
    let mut mac = HmacSha512::new_from_slice(&chain_code)
        .map_err(|e| format!("HMAC initialization failed: {}", e))?;
    mac.update(&derived_key);
    mac.update(&[0u8; 1]); // 0x00 for hardened
    mac.update(&(44u32 + 0x80000000u32).to_be_bytes());
    let result = mac.finalize().into_bytes();
    derived_key.copy_from_slice(&result[..32]);
    chain_code.copy_from_slice(&result[32..]);

    // Derive m/44'/501' (hardened)
    let mut mac = HmacSha512::new_from_slice(&chain_code)
        .map_err(|e| format!("HMAC initialization failed: {}", e))?;
    mac.update(&derived_key);
    mac.update(&[0u8; 1]); // 0x00 for hardened
    mac.update(&(501u32 + 0x80000000u32).to_be_bytes());
    let result = mac.finalize().into_bytes();
    derived_key.copy_from_slice(&result[..32]);
    chain_code.copy_from_slice(&result[32..]);

    // Derive m/44'/501'/0' (hardened)
    let mut mac = HmacSha512::new_from_slice(&chain_code)
        .map_err(|e| format!("HMAC initialization failed: {}", e))?;
    mac.update(&derived_key);
    mac.update(&[0u8; 1]); // 0x00 for hardened
    mac.update(&(0u32 + 0x80000000u32).to_be_bytes());
    let result = mac.finalize().into_bytes();
    derived_key.copy_from_slice(&result[..32]);
    chain_code.copy_from_slice(&result[32..]);

    // Derive m/44'/501'/0'/0' (hardened)
    let mut mac = HmacSha512::new_from_slice(&chain_code)
        .map_err(|e| format!("HMAC initialization failed: {}", e))?;
    mac.update(&derived_key);
    mac.update(&[0u8; 1]); // 0x00 for hardened
    mac.update(&(0u32 + 0x80000000u32).to_be_bytes());
    let result = mac.finalize().into_bytes();
    derived_key.copy_from_slice(&result[..32]);

    // Expand the 32-byte derived key using SHA512 (Ed25519 key expansion)
    let mut hasher = Sha512::new();
    hasher.update(&derived_key[..32]);
    let expanded = hasher.finalize();

    // Clamp for Ed25519 (set bits as per Ed25519 spec)
    let mut secret_bytes = [0u8; 32];
    secret_bytes.copy_from_slice(&expanded[..32]);
    secret_bytes[0] &= 248;
    secret_bytes[31] &= 127;
    secret_bytes[31] |= 64;

    // Compute the public key from the secret key using ed25519-dalek
    let secret_key = SecretKey::from_bytes(&secret_bytes)
        .map_err(|e| format!("Failed to create Ed25519 secret key: {:?}", e))?;
    let public_key: PublicKey = (&secret_key).into();

    let mut keypair = [0u8; 64];
    keypair[..32].copy_from_slice(&secret_bytes);
    keypair[32..].copy_from_slice(public_key.as_bytes());

    Ok(keypair)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load the seed from wallet.seed
    let hex_seed = fs::read_to_string("wallet.seed")?;
    let seed_bytes = hex::decode(hex_seed)?;

    // Derive Solana keypair
    let keypair_bytes = derive_solana_keypair(&seed_bytes)?;
    let solana_keypair = solana_sdk::signature::Keypair::from_bytes(&keypair_bytes)?;

    println!("Solana Wallet Address: {}", solana_keypair.pubkey());

    Ok(())
}