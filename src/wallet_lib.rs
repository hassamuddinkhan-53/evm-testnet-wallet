use anyhow::{anyhow, Result};
use ethers::prelude::*;
use ethers::types::TransactionRequest;
use ethers::types::transaction::eip2718::TypedTransaction;
use ethers::core::k256::ecdsa::SigningKey;

#[derive(Clone)]
pub struct EthWallet {
    pub address: String,
    pub client: Provider<Http>,
    pub wallet: LocalWallet,
}

impl EthWallet {
    /// Create a new Ethereum Sepolia wallet
    pub fn create_new() -> Result<Self> {
        let wallet = LocalWallet::new(&mut rand::thread_rng()).with_chain_id(11155111_u64);
        let address = format!("{:?}", wallet.address());
        let provider = Provider::<Http>::try_from(
            "https://ethereum-sepolia.publicnode.com",
        )?;
        Ok(Self { address, client: provider, wallet })
    }

    /// Import an Ethereum wallet from private key hex
    pub fn from_private_key_hex(hex_key: &str) -> Result<Self> {
        let hex_key = hex_key.strip_prefix("0x").unwrap_or(hex_key);
        let bytes = hex::decode(hex_key)?;
        if bytes.len() != 32 {
            return Err(anyhow!("Invalid private key length"));
        }
        let signing_key = SigningKey::from_bytes(&bytes)?;
        let wallet = LocalWallet::from(signing_key).with_chain_id(11155111_u64);
        let address = format!("{:?}", wallet.address());
        let provider = Provider::<Http>::try_from(
            "https://ethereum-sepolia.publicnode.com",
        )?;
        Ok(Self { address, client: provider, wallet })
    }

    /// Create a new Ethereum Sepolia wallet from BIP-39 seed.
    pub fn create_from_seed(seed: &[u8]) -> Result<Self> {
        use crate::wallet::master;
        let private_key_bytes = master::derive_eth_private_key(seed);
        let signing_key = SigningKey::from_bytes(&private_key_bytes)?;
        let wallet = LocalWallet::from(signing_key).with_chain_id(11155111_u64);
        let address = format!("{:?}", wallet.address());
        let provider = Provider::<Http>::try_from(
            "https://ethereum-sepolia.publicnode.com",
        )?;
        Ok(Self { address, client: provider, wallet })
    }

    /// Get ETH balance
    pub async fn get_balance(address: &str) -> Result<String> {
        let provider = Provider::<Http>::try_from(
            "https://ethereum-sepolia.publicnode.com",
        )?;
        let addr: Address = address.parse()?;
        let balance = provider.get_balance(addr, None).await?;
        Ok(format!("{} ETH", ethers::utils::format_ether(balance)))
    }

    /// Send ETH
    pub async fn send_transaction(&self, to: &str, amount: f64) -> Result<String> {
        let addr: Address = to.parse()?;
        let nonce = self.client.get_transaction_count(self.wallet.address(), None).await?;
        let tx = TransactionRequest::pay(addr, ethers::utils::parse_ether(format!("{:.18}", amount))?)
            .from(self.wallet.address())
            .gas(21000_u64)
            .gas_price(1000000000_u64) // 1 gwei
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


