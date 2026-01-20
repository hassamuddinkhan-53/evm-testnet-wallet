// src/wallet/master.rs
use hmac::Hmac;
use pbkdf2::pbkdf2;
use sha2::Sha512;
use bip39::Mnemonic;

/// Convert BIP-39 mnemonic to 64-byte seed using PBKDF2.
/// Follows BIP-39 standard with optional passphrase.
pub fn mnemonic_to_seed(mnemonic: &Mnemonic, passphrase: &str) -> [u8; 64] {
    let mut seed = [0u8; 64];
    let _ = pbkdf2::<Hmac<Sha512>>(
        mnemonic.to_string().as_bytes(),
        format!("mnemonic{}", passphrase).as_bytes(),
        2048,
        &mut seed,
    );
    seed
}

/// Derive Bitcoin Testnet private key from seed using BIP-84 path m/84'/1'/0'/0/0 (Native SegWit).
pub fn derive_btc_private_key(seed: &[u8]) -> bitcoin::PrivateKey {
    use bitcoin::bip32::{Xpriv, DerivationPath};
    use bitcoin::secp256k1::Secp256k1;
    use bitcoin::Network;

    let secp = Secp256k1::new();
    let master = Xpriv::new_master(Network::Bitcoin, seed).unwrap();
    let path: DerivationPath = "m/84'/1'/0'/0/0".parse().unwrap();
    let derived = master.derive_priv(&secp, &path).unwrap();
    bitcoin::PrivateKey {
        inner: derived.private_key,
        compressed: true,
        network: Network::Testnet,
    }
}

/// Derive Ethereum private key from seed using BIP-44 path m/44'/60'/0'/0/0.
pub fn derive_eth_private_key(seed: &[u8]) -> [u8; 32] {
    use bitcoin::bip32::{Xpriv, DerivationPath};
    use bitcoin::secp256k1::Secp256k1;

    let secp = Secp256k1::new();
    let master = Xpriv::new_master(bitcoin::Network::Bitcoin, seed).unwrap();
    let path: DerivationPath = "m/44'/60'/0'/0/0".parse().unwrap();
    let derived = master.derive_priv(&secp, &path).unwrap();
    derived.private_key.secret_bytes()
}

/// Derive Polygon private key from seed using BIP-44 path m/44'/60'/0'/0/0 (same as Ethereum).
pub fn derive_polygon_private_key(seed: &[u8]) -> [u8; 32] {
    // Polygon uses the same derivation path as Ethereum (BIP-44 with coin type 60)
    derive_eth_private_key(seed)
}

/// Derive Avalanche private key from seed using BIP-44 path m/44'/60'/0'/0/0 (same as Ethereum).
pub fn derive_avalanche_private_key(seed: &[u8]) -> [u8; 32] {
    // Avalanche uses the same derivation path as Ethereum (BIP-44 with coin type 60)
    derive_eth_private_key(seed)
}

/// Derive Solana Ed25519 keypair from seed using BIP-44 path m/44'/501'/0'/0'.
/// Returns the 64-byte keypair (32-byte secret key + 32-byte public key concatenated).
    /// Uses HMAC-SHA512 for Ed25519 derivation as per common Solana wallet implementations.
pub fn derive_solana_keypair(seed: &[u8]) -> Result<[u8; 64], String> {
    use hmac::{Hmac, Mac};
    use sha2::{Sha512, Digest}; // Import Digest trait for Sha512

    // Derive key using BIP-44 path m/44'/501'/0'/0' for Ed25519
    // Use HMAC-SHA512 for each level of derivation (SLIP-0010 style for Ed25519)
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
    use ed25519_dalek::{SecretKey, PublicKey};
    let secret_key = SecretKey::from_bytes(&secret_bytes)
        .map_err(|e| format!("Failed to create Ed25519 secret key: {:?}", e))?;
    let public_key: PublicKey = (&secret_key).into();

    let mut keypair = [0u8; 64];
    keypair[..32].copy_from_slice(&secret_bytes);
    keypair[32..].copy_from_slice(public_key.as_bytes());

    Ok(keypair)
}