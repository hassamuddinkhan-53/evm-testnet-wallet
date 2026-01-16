use bip39::Mnemonic;
use hmac::Hmac;
use pbkdf2::pbkdf2;
use sha2::Sha512;
use solana_sdk::signature::{Keypair, Signer};
use ed25519_dalek::{SecretKey, PublicKey};

// Copy the functions we need from the main code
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

fn main() {
    println!("Testing Solana keypair derivation...");

    // Use the same mnemonic from the error
    let mnemonic_str = "report kitchen hire meadow athlete glue result tomato pudding amazing weekend dragon";
    let mnemonic = Mnemonic::parse_normalized(mnemonic_str).unwrap();
    let seed = mnemonic_to_seed(&mnemonic, "");

    println!("Seed generated successfully");

    match derive_solana_keypair(&seed) {
        Ok(keypair_bytes) => {
            println!("✓ Solana keypair derivation successful!");
            println!("Keypair length: {} bytes", keypair_bytes.len());

            // Try to create a Solana Keypair from the bytes
            match Keypair::from_bytes(&keypair_bytes) {
                Ok(keypair) => {
                    println!("✓ Solana Keypair creation successful!");
                    println!("Public key: {}", keypair.pubkey());
                }
                Err(e) => {
                    println!("✗ Solana Keypair creation failed: {:?}", e);
                }
            }
        }
        Err(e) => {
            println!("✗ Solana keypair derivation failed: {}", e);
        }
    }
}