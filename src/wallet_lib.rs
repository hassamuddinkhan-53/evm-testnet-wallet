use anyhow::{anyhow, Result};
use ethers::prelude::*;
use rand::rngs::OsRng;
use reqwest::Client;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use ethers::utils::hex;

const RPC_URL: &str = "https://ethereum-sepolia.publicnode.com";
const WALLET_FILE: &str = "wallet.key";
const SEPOLIA_CHAIN_ID: u64 = 11155111;

pub struct Wallet {
    pub wallet: LocalWallet,
    pub address: String,
}

impl Wallet {
    /// Create a new random wallet
    pub fn create_new() -> Result<Self> {
        let wallet = if Path::new(WALLET_FILE).exists() {
            // LOAD existing private key
            let key_hex = fs::read_to_string(WALLET_FILE)?;
            let wallet: LocalWallet = key_hex
                .trim()
                .parse::<LocalWallet>()?
                .with_chain_id(SEPOLIA_CHAIN_ID);
            wallet
        } else {
            // CREATE new wallet
            let wallet = LocalWallet::new(&mut OsRng).with_chain_id(SEPOLIA_CHAIN_ID);
            fs::write(WALLET_FILE, hex::encode(wallet.signer().to_bytes()))?;
            wallet
        };

        let address = format!("{:?}", wallet.address());

        Ok(Self { wallet, address })
    }

    /// Get balance for any address (JSON-RPC)
    pub async fn get_balance(address: &str) -> Result<String> {
        let client = Client::new();

        let payload = json!({
            "jsonrpc": "2.0",
            "method": "eth_getBalance",
            "params": [address, "latest"],
            "id": 1
        });

        let response = client
            .post(RPC_URL)
            .json(&payload)
            .send()
            .await?
            .json::<Value>()
            .await?;

        if let Some(result) = response["result"].as_str() {
            let wei = u128::from_str_radix(result.trim_start_matches("0x"), 16)?;
            let eth = wei as f64 / 1_000_000_000_000_000_000.0;
            Ok(format!("{:.6} SEP", eth))
        } else {
            Err(anyhow!("Failed to fetch balance"))
        }
    }

    /// Send signed transaction (ethers handles nonce + gas)
    pub async fn send_transaction(&self, to: &str, amount_eth: f64) -> Result<String> {
        let provider = Provider::<Http>::try_from(RPC_URL)?;

        let client = SignerMiddleware::new(provider, self.wallet.clone());

        let amount_wei = U256::from_dec_str(&format!("{:.0}", amount_eth * 1e18))?;

        let tx = TransactionRequest::pay(to, amount_wei);

        let pending_tx = client.send_transaction(tx, None).await?;
        let receipt = pending_tx
            .await?
            .ok_or_else(|| anyhow!("Transaction dropped"))?;

        Ok(format!("{:?}", receipt.transaction_hash))
    }
}

/// Basic address validation
pub fn validate_address(addr: &str) -> bool {
    addr.starts_with("0x") && addr.len() == 42
}
