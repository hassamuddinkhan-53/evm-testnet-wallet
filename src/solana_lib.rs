use anyhow::{anyhow, Result};
use solana_sdk::{
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_instruction,
    transaction::Transaction,
    native_token::LAMPORTS_PER_SOL,
};
use solana_client::rpc_client::RpcClient;
use std::str::FromStr;

#[derive(Clone)]
pub struct SolanaWallet {
    pub address: String,
    pub keypair_bytes: Vec<u8>,
    pub rpc_url: String,
}

impl SolanaWallet {
    /// Create a new Solana Testnet wallet from BIP-39 seed.
    /// Derives Ed25519 keypair using BIP-44 path m/44'/501'/0'/0'.
    pub fn create_from_seed(seed: &[u8]) -> Result<Self> {
        use crate::wallet::master;

        // Derive Solana Ed25519 keypair from seed using BIP-44 path m/44'/501'/0'/0'
        let keypair_bytes = master::derive_solana_keypair(seed)
            .map_err(|e| anyhow!("Failed to derive Solana keypair: {}", e))?;

        // Solana Keypair::from_bytes expects 64 bytes: [secret_key (32 bytes), public_key (32 bytes)]
        // The derivation function returns secret key in first 32 bytes
        // We need to compute the public key from the secret key
        // Create keypair from secret key bytes - Solana SDK will handle public key derivation
        // Note: Solana's from_bytes requires full 64 bytes, so we use the secret bytes
        // and let Solana compute/validate the public key internally
        let keypair = Keypair::from_bytes(&keypair_bytes)
            .map_err(|e| anyhow!("Failed to create keypair from bytes: {}", e))?;

        let address = keypair.pubkey().to_string();

        // Connect to Solana testnet RPC
        let rpc_url = "https://api.testnet.solana.com";

        Ok(Self {
            address,
            keypair_bytes: keypair_bytes.to_vec(),
            rpc_url: rpc_url.to_string(),
        })
    }

    /// Get SOL balance for an address from Solana testnet.
    /// Returns balance in SOL (converted from lamports).
    pub async fn get_balance(address: &str) -> Result<f64> {
        let rpc_url = "https://api.testnet.solana.com".to_string();
        let address = address.to_string();

        tokio::task::spawn_blocking(move || {
            let client = RpcClient::new(rpc_url);
            let pubkey = Pubkey::from_str(&address)
                .map_err(|e| anyhow!("Invalid Solana address: {}", e))?;

            let balance = client.get_balance(&pubkey)
                .map_err(|e| anyhow!("Failed to fetch balance: {}", e))?;

            // Convert lamports to SOL (1 SOL = 1_000_000_000 lamports)
            Ok(balance as f64 / LAMPORTS_PER_SOL as f64)
        }).await
        .map_err(|e| anyhow!("Task join error: {}", e))?
    }

    /// Get the keypair for this wallet
    #[allow(dead_code)]
    fn get_keypair(&self) -> Result<Keypair> {
        Keypair::from_bytes(&self.keypair_bytes)
            .map_err(|e| anyhow!("Failed to recreate keypair: {}", e))
    }

    /// Get the RPC client for this wallet
    #[allow(dead_code)]
    fn get_client(&self) -> RpcClient {
        RpcClient::new(self.rpc_url.clone())
    }

    /// Send SOL transaction on Solana testnet.
    /// Creates, signs, and broadcasts a system transfer transaction.
    pub async fn send_transaction(&self, to_address: &str, amount: f64) -> Result<String> {
        let keypair_bytes = self.keypair_bytes.clone();
        let rpc_url = self.rpc_url.clone();
        let to_address = to_address.to_string();
        let amount = amount;

        tokio::task::spawn_blocking(move || {
            let client = RpcClient::new(rpc_url);
            let keypair = Keypair::from_bytes(&keypair_bytes)
                .map_err(|e| anyhow!("Failed to recreate keypair: {}", e))?;

            let to_pubkey = Pubkey::from_str(&to_address)
                .map_err(|e| anyhow!("Invalid recipient address: {}", e))?;

            // Convert SOL to lamports
            let lamports = (amount * LAMPORTS_PER_SOL as f64) as u64;

            // Check if recipient account exists and has minimum balance
            let min_rent = client.get_minimum_balance_for_rent_exemption(0)
                .map_err(|e| anyhow!("Failed to get rent exemption: {}", e))?;

            let recipient_balance = client.get_balance(&to_pubkey)
                .unwrap_or(0); // Default to 0 if account doesn't exist

            // If recipient account doesn't exist or has insufficient balance, ensure we send enough
            if recipient_balance < min_rent && lamports < min_rent {
                return Err(anyhow!("Recipient account needs at least {:.6} SOL for rent exemption. Send at least that amount.",
                    min_rent as f64 / LAMPORTS_PER_SOL as f64));
            }

            // Get recent blockhash with retry logic
            let mut recent_blockhash = None;
            for _ in 0..3 {
                match client.get_latest_blockhash() {
                    Ok(blockhash) => {
                        recent_blockhash = Some(blockhash);
                        break;
                    }
                    Err(e) => {
                        eprintln!("Failed to get blockhash, retrying: {}", e);
                        std::thread::sleep(std::time::Duration::from_millis(500));
                    }
                }
            }

            let recent_blockhash = recent_blockhash
                .ok_or_else(|| anyhow!("Failed to get recent blockhash after retries"))?;

            // Create system transfer instruction
            let instruction = system_instruction::transfer(
                &keypair.pubkey(),
                &to_pubkey,
                lamports,
            );

            // Create and sign transaction
            let mut transaction = Transaction::new_with_payer(
                &[instruction],
                Some(&keypair.pubkey()),
            );

            transaction.sign(&[&keypair], recent_blockhash);

            // Send transaction with timeout handling
            let signature = client.send_transaction(&transaction)
                .map_err(|e| anyhow!("Failed to send transaction: {}", e))?;

            // Wait for confirmation with timeout
            let commitment_config = solana_sdk::commitment_config::CommitmentConfig::confirmed();
            let mut confirmed = false;
            for _ in 0..30 { // Wait up to 30 seconds
                match client.confirm_transaction_with_commitment(&signature, commitment_config) {
                    Ok(response) => {
                        if response.value {
                            confirmed = true;
                            break;
                        } else {
                            std::thread::sleep(std::time::Duration::from_millis(1000));
                            continue;
                        }
                    }
                    Err(e) => {
                        eprintln!("Confirmation check failed: {}", e);
                        std::thread::sleep(std::time::Duration::from_millis(1000));
                    }
                }
            }

            if !confirmed {
                return Err(anyhow!("Transaction sent but confirmation timed out. Check explorer for status."));
            }

            Ok(signature.to_string())
        }).await
        .map_err(|e| anyhow!("Task join error: {}", e))?
    }
}

/// Get Solana address from seed (public key only, no RPC connection).
/// Derives keypair and returns the public address.
#[allow(dead_code)]
pub fn get_solana_address(seed: &[u8]) -> String {
    match SolanaWallet::create_from_seed(seed) {
        Ok(wallet) => wallet.address,
        Err(_) => "Derivation failed".to_string(),
    }
}

/// Get SOL balance for an address (static function).
/// Returns balance in SOL (converted from lamports).
pub async fn get_solana_balance(address: &str) -> Result<f64, String> {
    SolanaWallet::get_balance(address).await
        .map_err(|e| format!("{}", e))
}

/// Send SOL transaction (static function).
/// Derives wallet from seed and sends transaction.
pub async fn send_sol(seed: &[u8], to_address: &str, amount: f64) -> Result<String, String> {
    let wallet = SolanaWallet::create_from_seed(seed)
        .map_err(|e| format!("Failed to create wallet: {}", e))?;
    
    wallet.send_transaction(to_address, amount).await
        .map_err(|e| format!("Failed to send transaction: {}", e))
}
