use anyhow::{anyhow, Result};
use ethers::prelude::*;
use ethers::types::TransactionRequest;
use ethers::types::transaction::eip2718::TypedTransaction;
use ethers::core::k256::ecdsa::SigningKey;
use ethers::contract::abigen;

// ERC-20 Token Standard Interface
abigen!(
    ERC20Token,
    r#"[
        function name() external view returns (string)
        function symbol() external view returns (string)
        function decimals() external view returns (uint8)
        function totalSupply() external view returns (uint256)
        function balanceOf(address account) external view returns (uint256)
        function transfer(address recipient, uint256 amount) external returns (bool)
        function allowance(address owner, address spender) external view returns (uint256)
        function approve(address spender, uint256 amount) external returns (bool)
        function transferFrom(address sender, address recipient, uint256 amount) external returns (bool)
    ]"#
);

// ERC-721 NFT Standard Interface
abigen!(
    ERC721Token,
    r#"[
        function name() external view returns (string)
        function symbol() external view returns (string)
        function tokenURI(uint256 tokenId) external view returns (string)
        function balanceOf(address owner) external view returns (uint256)
        function ownerOf(uint256 tokenId) external view returns (address)
        function safeTransferFrom(address from, address to, uint256 tokenId) external
        function transferFrom(address from, address to, uint256 tokenId) external
        function approve(address approved, uint256 tokenId) external
        function getApproved(uint256 tokenId) external view returns (address)
        function setApprovalForAll(address operator, bool approved) external
        function isApprovedForAll(address owner, address operator) external view returns (bool)
        function totalSupply() external view returns (uint256)
        function tokenOfOwnerByIndex(address owner, uint256 index) external view returns (uint256)
        function tokenByIndex(uint256 index) external view returns (uint256)
    ]"#
);

// Popular Token Contract Addresses (Sepolia Testnet)
pub mod token_addresses {
    pub const USDC_SEPOLIA: &str = "0x1c7D4B196Cb0C7B01d743Fbc6116a902379C7238";
    pub const DAI_SEPOLIA: &str = "0xFF34B3d4Aee8ddCd6F9AFFFB6Fe49bD371b8a357";
    // Add more testnet token addresses as needed
}

// Token Information Structure
#[derive(Clone, Debug)]
pub struct TokenInfo {
    #[allow(dead_code)]
    pub address: String,
    pub name: String,
    pub symbol: String,
    #[allow(dead_code)]
    pub decimals: u8,
    pub balance: String,
}

#[derive(Clone, Debug)]
pub struct NFTInfo {
    #[allow(dead_code)]
    pub contract_address: String,
    pub token_id: u64,
    #[allow(dead_code)]
    pub token_uri: String,
    #[allow(dead_code)]
    pub name: String,
    #[allow(dead_code)]
    pub symbol: String,
}

#[derive(Clone)]
pub struct EthWallet {
    pub address: String,
    pub client: Provider<Http>,
    pub wallet: LocalWallet,
}

impl EthWallet {
    /// Create a new Ethereum Sepolia wallet
    #[allow(dead_code)]
    pub fn create_new() -> Result<Self> {
        let wallet = LocalWallet::new(&mut rand::thread_rng()).with_chain_id(11155111_u64);
        let address = format!("{:?}", wallet.address());
        let provider = Provider::<Http>::try_from(
            "https://ethereum-sepolia.publicnode.com",
        )?;
        Ok(Self { address, client: provider, wallet })
    }

    /// Import an Ethereum wallet from private key hex
    #[allow(dead_code)]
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

    /// Get ETH balance with comprehensive error handling
    pub async fn get_balance(address: &str) -> Result<String> {
        eprintln!("🔍 DEBUG: Starting balance check for address: {}", address);

        // Step 1: Validate address format
        if !address.starts_with("0x") {
            eprintln!("❌ DEBUG: Address does not start with 0x: {}", address);
            return Err(anyhow!("Invalid Ethereum address format"));
        }

        if address.len() != 42 {
            eprintln!("❌ DEBUG: Address length is {} (expected 42): {}", address.len(), address);
            return Err(anyhow!("Invalid Ethereum address length"));
        }

        // Step 2: Parse address
        let addr = match address.parse::<Address>() {
            Ok(a) => {
                eprintln!("✅ DEBUG: Address parsed successfully: {:?}", a);
                a
            }
            Err(e) => {
                eprintln!("❌ DEBUG: Address parsing failed: {}", e);
                return Err(anyhow!("Address parsing failed: {}", e));
            }
        };

        // Step 3: Create provider for Sepolia testnet
        let provider = match Provider::<Http>::try_from("https://ethereum-sepolia.publicnode.com") {
            Ok(p) => {
                eprintln!("✅ DEBUG: Connected to Sepolia testnet RPC");
                p
            }
            Err(e) => {
                eprintln!("❌ DEBUG: Failed to connect to Sepolia RPC: {}", e);
                return Err(anyhow!("Cannot connect to Sepolia testnet. Check your internet connection."));
            }
        };

        // Step 4: Test network connectivity
        match provider.get_block_number().await {
            Ok(block) => {
                eprintln!("✅ DEBUG: Network responsive, current block: {}", block);
            }
            Err(e) => {
                eprintln!("❌ DEBUG: Network connectivity test failed: {}", e);
                // Continue anyway, might still work
            }
        }

        // Step 4: Get balance from Sepolia testnet
        eprintln!("🔄 DEBUG: Fetching balance from Sepolia...");
        let balance = match provider.get_balance(addr, None).await {
            Ok(bal) => {
                eprintln!("✅ DEBUG: Balance fetched - Raw wei: {}", bal);
                bal
            }
            Err(e) => {
                eprintln!("❌ DEBUG: Balance fetch failed: {}", e);
                return Err(anyhow!("Failed to get balance from Sepolia testnet: {}", e));
            }
        };

        // Step 6: Format result - manual wei to ETH conversion
        // 1 ETH = 10^18 wei, so divide by 1_000_000_000_000_000_000
        let wei_u128 = balance.as_u128();
        let eth_value = wei_u128 as f64 / 1_000_000_000_000_000_000.0;
        let eth_string = format!("{:.6}", eth_value);
        eprintln!("✅ DEBUG: Manual conversion: {} wei -> {} ETH", wei_u128, eth_string);

        let formatted_balance = format!("{} ETH ({} wei)", eth_string, balance);
        eprintln!("✅ DEBUG: Final result: {}", formatted_balance);

        Ok(formatted_balance)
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

    /// Get ERC-20 token balance
    pub async fn get_token_balance(&self, token_address: &str) -> Result<TokenInfo> {
        let token_addr: Address = token_address.parse()?;
        let client_arc = std::sync::Arc::new(self.client.clone());
        let token = ERC20Token::new(token_addr, client_arc);

        let name = token.name().call().await.unwrap_or("Unknown".to_string());
        let symbol = token.symbol().call().await.unwrap_or("???".to_string());
        let decimals = token.decimals().call().await.unwrap_or(18);
        let balance_raw = token.balance_of(self.wallet.address()).call().await?;
        let balance = ethers::utils::format_units(balance_raw, decimals as u32)?;

        Ok(TokenInfo {
            address: token_address.to_string(),
            name,
            symbol,
            decimals,
            balance,
        })
    }

    /// Transfer ERC-20 tokens
    pub async fn transfer_tokens(&self, token_address: &str, to: &str, amount: f64) -> Result<String> {
        let token_addr: Address = token_address.parse()?;
        let to_addr: Address = to.parse()?;
        let client_arc = std::sync::Arc::new(self.client.clone());
        let token = ERC20Token::new(token_addr, client_arc);

        // Get token decimals for proper amount conversion
        let decimals = token.decimals().call().await?;
        let amount_raw = ethers::utils::parse_units(amount, decimals as u32)?;

        // Create transfer call
        let call = token.transfer(to_addr, amount_raw);
        let _tx = call.tx.clone();

        // Get gas estimate
        let gas_estimate = self.client.estimate_gas(&call.tx).await?;
        let gas_price = self.client.get_gas_price().await?;
        let nonce = self.client.get_transaction_count(self.wallet.address(), None).await?;

        // Build transaction
        let tx_request = TransactionRequest::default()
            .from(self.wallet.address())
            .to(token_addr)
            .data(call.calldata().unwrap_or_default())
            .gas(gas_estimate)
            .gas_price(gas_price)
            .nonce(nonce);

        let typed_tx: TypedTransaction = tx_request.into();
        let sig = self.wallet.sign_transaction(&typed_tx).await?;
        let raw_tx = typed_tx.rlp_signed(&sig);

        let pending = self.client.send_raw_transaction(raw_tx).await?;
        let receipt: Option<ethers::types::TransactionReceipt> = pending.await?;
        let tx_hash = receipt.ok_or_else(|| anyhow!("Failed to get transaction receipt"))?.transaction_hash;

        Ok(format!("{:?}", tx_hash))
    }

    /// Get NFT balance for a collection
    pub async fn get_nft_balance(&self, contract_address: &str) -> Result<u64> {
        let contract_addr: Address = contract_address.parse()?;
        let client_arc = std::sync::Arc::new(self.client.clone());
        let nft = ERC721Token::new(contract_addr, client_arc);

        let balance = nft.balance_of(self.wallet.address()).call().await?;
        Ok(balance.as_u64())
    }

    /// Get all NFTs owned by this wallet in a collection
    pub async fn get_owned_nfts(&self, contract_address: &str) -> Result<Vec<NFTInfo>> {
        let contract_addr: Address = contract_address.parse()?;
        let client_arc = std::sync::Arc::new(self.client.clone());
        let nft = ERC721Token::new(contract_addr, client_arc);

        let balance = self.get_nft_balance(contract_address).await?;
        let name = nft.name().call().await.unwrap_or("Unknown".to_string());
        let symbol = nft.symbol().call().await.unwrap_or("???".to_string());

        let mut owned_nfts = Vec::new();

        for i in 0..balance {
            if let Ok(token_id) = nft.token_of_owner_by_index(self.wallet.address(), i.into()).call().await {
                let token_id_u64 = token_id.as_u64();
                let token_uri = nft.token_uri(token_id).call().await.unwrap_or("".to_string());

                owned_nfts.push(NFTInfo {
                    contract_address: contract_address.to_string(),
                    token_id: token_id_u64,
                    token_uri,
                    name: name.clone(),
                    symbol: symbol.clone(),
                });
            }
        }

        Ok(owned_nfts)
    }

    /// Transfer NFT
    pub async fn transfer_nft(&self, contract_address: &str, to: &str, token_id: u64) -> Result<String> {
        let contract_addr: Address = contract_address.parse()?;
        let to_addr: Address = to.parse()?;
        let client_arc = std::sync::Arc::new(self.client.clone());
        let nft = ERC721Token::new(contract_addr, client_arc);

        // Create transfer call
        let call = nft.safe_transfer_from(self.wallet.address(), to_addr, token_id.into());
        let _tx = call.tx.clone();

        // Get gas estimate
        let gas_estimate = self.client.estimate_gas(&call.tx).await?;
        let gas_price = self.client.get_gas_price().await?;
        let nonce = self.client.get_transaction_count(self.wallet.address(), None).await?;

        // Build transaction
        let tx_request = TransactionRequest::default()
            .to(contract_addr)
            .data(call.calldata().unwrap_or_default())
            .gas(gas_estimate)
            .gas_price(gas_price)
            .nonce(nonce);

        let typed_tx: TypedTransaction = tx_request.into();
        let sig = self.wallet.sign_transaction(&typed_tx).await?;
        let raw_tx = typed_tx.rlp_signed(&sig);

        let pending = self.client.send_raw_transaction(raw_tx).await?;
        let receipt: Option<ethers::types::TransactionReceipt> = pending.await?;
        let tx_hash = receipt.ok_or_else(|| anyhow!("Failed to get transaction receipt"))?.transaction_hash;

        Ok(format!("{:?}", tx_hash))
    }

    /// Get popular token balances (USDC, DAI, etc.)
    pub async fn get_popular_token_balances(&self) -> Result<Vec<TokenInfo>> {
        let mut tokens = Vec::new();

        // Check USDC balance
        if let Ok(token_info) = self.get_token_balance(token_addresses::USDC_SEPOLIA).await {
            tokens.push(token_info);
        }

        // Check DAI balance
        if let Ok(token_info) = self.get_token_balance(token_addresses::DAI_SEPOLIA).await {
            tokens.push(token_info);
        }

        Ok(tokens)
    }
}


