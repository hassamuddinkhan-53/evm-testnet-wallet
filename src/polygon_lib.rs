use anyhow::{anyhow, Result};
use ethers::prelude::*;
use ethers::types::TransactionRequest;
use ethers::types::transaction::eip2718::TypedTransaction;
use ethers::core::k256::ecdsa::SigningKey;

#[derive(Clone)]
pub struct PolygonWallet {
    pub address: String,
    #[allow(dead_code)]
    pub client: Provider<Http>,
    #[allow(dead_code)]
    pub wallet: LocalWallet,
}

impl PolygonWallet {
    /// Create a new Polygon Amoy wallet from BIP-39 seed.
    pub fn create_from_seed(seed: &[u8]) -> Result<Self> {
        use crate::wallet::master;
        let private_key_bytes = master::derive_polygon_private_key(seed);
        let signing_key = SigningKey::from_bytes(&private_key_bytes)?;
        let wallet = LocalWallet::from(signing_key).with_chain_id(80002_u64); // Amoy testnet chain ID
        let address = format!("{:?}", wallet.address());

        let provider = Provider::<Http>::try_from(
            "https://rpc-amoy.polygon.technology",
        )?;

        Ok(Self { address, client: provider, wallet })
    }

    /// Get MATIC balance
    pub async fn get_balance(address: &str) -> Result<String> {
        let provider = Provider::<Http>::try_from(
            "https://rpc-amoy.polygon.technology",
        )?;
        let addr: Address = address.parse()?;
        let balance = provider.get_balance(addr, None).await?;

        // Convert wei to MATIC (Polygon uses 18 decimals like Ethereum)
        let wei_u128 = balance.as_u128();
        let matic_value = wei_u128 as f64 / 1_000_000_000_000_000_000.0;
        let matic_string = format!("{:.6}", matic_value);

        Ok(format!("{} MATIC ({} wei)", matic_string, balance))
    }

    /// Send MATIC
    #[allow(dead_code)]
    pub async fn send_transaction(&self, to: &str, amount: f64) -> Result<String> {
        let addr: Address = to.parse()?;
        let nonce = self.client.get_transaction_count(self.wallet.address(), None).await?;

        // Get current network gas price and add 20% buffer for faster mining
        let base_gas_price = self.client.get_gas_price().await?;
        let gas_price = (base_gas_price * 120) / 100; // 20% above current price

        let tx = TransactionRequest::pay(addr, ethers::utils::parse_ether(format!("{:.18}", amount))?)
            .from(self.wallet.address())
            .gas(21000_u64)
            .gas_price(gas_price)
            .nonce(nonce);

        let typed_tx: TypedTransaction = tx.into();
        let sig = self.wallet.sign_transaction(&typed_tx).await?;
        let raw_tx = typed_tx.rlp_signed(&sig);
        let pending = self.client.send_raw_transaction(raw_tx).await?;
        let receipt: Option<ethers::types::TransactionReceipt> = pending.await?;
        let tx_hash = receipt.ok_or_else(|| anyhow!("Failed to get transaction receipt"))?.transaction_hash;
        Ok(format!("{:?}", tx_hash))
    }
}