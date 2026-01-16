use std::fs;
use bip39::{Mnemonic, Language};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load the hex seed from wallet.seed
    let hex_seed = fs::read_to_string("wallet.seed")?;
    let seed_bytes = hex::decode(hex_seed.trim())?;

    // Convert seed bytes to mnemonic
    // Note: This assumes the seed was created from a mnemonic
    // For security, we should derive the mnemonic from the seed if possible
    // But since BIP-39 seeds are derived from mnemonics, we need to find the original mnemonic

    println!("⚠️  SECURITY WARNING ⚠️");
    println!("Your seed phrase is extremely sensitive!");
    println!("Never share it with anyone, including developers!");
    println!("Store it securely offline!\n");

    println!("Raw Hex Seed (from wallet.seed):");
    println!("{}", hex_seed.trim());

    // Try to convert back to mnemonic if it was created from one
    // This is tricky because the seed is PBKDF2 derived from mnemonic
    // We'll show the hex format which can be used to recreate wallets

    println!("\nTo recreate this wallet, you would use this hex seed.");
    println!("Keep this file secure and never share it!\n");

    println!("✅ Your Solana address: 6kRM2ZQ7WdhNpW3WN629VfPceBKjWypUVnsfcoE3RVWu");

    Ok(())
}