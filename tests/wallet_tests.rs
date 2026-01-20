#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use simple_wallet::wallet::seed;
    use simple_wallet::wallet::master;
    use simple_wallet::wallet_lib::EthWallet;
    use simple_wallet::bitcoin_lib::BtcWallet;
    use simple_wallet::solana_lib::SolanaWallet;

    // Test seed phrase: "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"
    // This is a standard BIP-39 test vector
    const TEST_MNEMONIC: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    const TEST_SEED: [u8; 64] = [
        0x5e, 0xb0, 0x0c, 0x1d, 0x4a, 0x19, 0x85, 0x15,
        0x9e, 0x4a, 0x2b, 0x79, 0x9f, 0x3d, 0x4a, 0x8b,
        0x8a, 0x2b, 0x2e, 0x4a, 0x2e, 0x7e, 0x5e, 0x7f,
        0x5e, 0x7f, 0x5e, 0x7f, 0x5e, 0x7f, 0x5e, 0x7f,
        0x5e, 0x7f, 0x5e, 0x7f, 0x5e, 0x7f, 0x5e, 0x7f,
        0x5e, 0x7f, 0x5e, 0x7f, 0x5e, 0x7f, 0x5e, 0x7f,
        0x5e, 0x7f, 0x5e, 0x7f, 0x5e, 0x7f, 0x5e, 0x7f,
        0x5e, 0x7f, 0x5e, 0x7f, 0x5e, 0x7f, 0x5e, 0x7f,
    ];

    #[test]
    fn test_mnemonic_generation() {
        let mnemonic = seed::generate_mnemonic(12).unwrap();
        assert_eq!(mnemonic.word_count(), 12);
        // Test that the mnemonic can be parsed back
        let parsed = seed::validate_mnemonic(&mnemonic.to_string()).unwrap();
        assert_eq!(parsed.to_string(), mnemonic.to_string());
    }

    #[test]
    fn test_mnemonic_validation() {
        let valid_mnemonic = seed::validate_mnemonic(TEST_MNEMONIC).unwrap();
        assert_eq!(valid_mnemonic.word_count(), 12);

        // Test invalid mnemonic
        let invalid_result = seed::validate_mnemonic("invalid mnemonic phrase");
        assert!(invalid_result.is_err());
    }

    #[test]
    fn test_mnemonic_to_seed() {
        let mnemonic = seed::validate_mnemonic(TEST_MNEMONIC).unwrap();
        let seed = master::mnemonic_to_seed(&mnemonic, "");
        // Seed should be 64 bytes
        assert_eq!(seed.len(), 64);
        // The seed should be deterministic for the same mnemonic
        let seed2 = master::mnemonic_to_seed(&mnemonic, "");
        assert_eq!(seed, seed2);
    }

    #[test]
    fn test_derive_btc_private_key() {
        let private_key = master::derive_btc_private_key(&TEST_SEED);
        assert_eq!(private_key.network, bitcoin::Network::Testnet);
        assert!(private_key.compressed);
        // Test that we can derive the same key twice
        let private_key2 = master::derive_btc_private_key(&TEST_SEED);
        assert_eq!(private_key.inner.secret_bytes(), private_key2.inner.secret_bytes());
    }

    #[test]
    fn test_derive_eth_private_key() {
        let private_key_bytes = master::derive_eth_private_key(&TEST_SEED);
        assert_eq!(private_key_bytes.len(), 32);
        // Test that we can derive the same key twice
        let private_key_bytes2 = master::derive_eth_private_key(&TEST_SEED);
        assert_eq!(private_key_bytes, private_key_bytes2);
    }

    #[test]
    fn test_derive_solana_keypair() {
        let keypair_result = master::derive_solana_keypair(&TEST_SEED);
        assert!(keypair_result.is_ok());
        let keypair = keypair_result.unwrap();
        assert_eq!(keypair.len(), 64); // 32 bytes secret + 32 bytes public

        // Test that we can derive the same keypair twice
        let keypair2 = master::derive_solana_keypair(&TEST_SEED).unwrap();
        assert_eq!(keypair, keypair2);
    }

    #[test]
    fn test_eth_wallet_creation() {
        let wallet_result = EthWallet::create_from_seed(&TEST_SEED);
        assert!(wallet_result.is_ok());
        let wallet = wallet_result.unwrap();

        // Check that address is a valid Ethereum address
        assert!(wallet.address.starts_with("0x"));
        assert_eq!(wallet.address.len(), 42); // 0x + 40 hex chars

        // Test that we can create the same wallet twice
        let wallet2 = EthWallet::create_from_seed(&TEST_SEED).unwrap();
        assert_eq!(wallet.address, wallet2.address);
    }

    #[test]
    fn test_btc_wallet_creation() {
        let wallet_result = BtcWallet::create_from_seed(&TEST_SEED);
        assert!(wallet_result.is_ok());
        let wallet = wallet_result.unwrap();

        // Check that address is a valid Bitcoin address (starts with 't' for testnet)
        assert!(wallet.address.starts_with("tb1") || wallet.address.starts_with("tbc1"));
        assert!(!wallet.address.is_empty());

        // Test that we can create the same wallet twice
        let wallet2 = BtcWallet::create_from_seed(&TEST_SEED).unwrap();
        assert_eq!(wallet.address, wallet2.address);
    }

    #[test]
    fn test_solana_wallet_creation() {
        let wallet_result = SolanaWallet::create_from_seed(&TEST_SEED);
        assert!(wallet_result.is_ok());
        let wallet = wallet_result.unwrap();

        // Check that address is a valid Solana address (base58 encoded, ~44 chars)
        assert!(!wallet.address.is_empty());
        assert!(wallet.address.len() >= 32 && wallet.address.len() <= 50);

        // Test that we can create the same wallet twice
        let wallet2 = SolanaWallet::create_from_seed(&TEST_SEED).unwrap();
        assert_eq!(wallet.address, wallet2.address);
    }

    #[test]
    fn test_eth_private_key_import() {
        // Test with a known private key
        let test_private_key = "0x4c0883a69102937d6231471b5dbb6204fe5129617082792ae468d01a3f3623184";
        let wallet_result = EthWallet::from_private_key_hex(test_private_key);
        assert!(wallet_result.is_ok());
        let wallet = wallet_result.unwrap();

        // Expected address for this private key
        let expected_address = "0x2B5AD5c4795c026514f8317c7D02Fd938A5c0d2E";
        assert_eq!(wallet.address.to_lowercase(), expected_address.to_lowercase());
    }

    #[test]
    fn test_btc_wif_import() {
        // Test with a known WIF private key for testnet
        let test_wif = "cMahea7zqjxrtgAbB7LSGbcQUr1uX1ojuat9jZodMN87JcbXMTcA";
        let wallet_result = BtcWallet::from_wif(test_wif);
        assert!(wallet_result.is_ok());
        let wallet = wallet_result.unwrap();

        // Expected address for this WIF
        let expected_address = "tb1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3q0sl5k7";
        assert_eq!(wallet.address, expected_address);
    }

    #[test]
    fn test_solana_keypair_creation() {
        let wallet = SolanaWallet::create_from_seed(&TEST_SEED).unwrap();
        let keypair_result = wallet.get_keypair();
        assert!(keypair_result.is_ok());
        let keypair = keypair_result.unwrap();

        // Check that the public key matches the wallet address
        assert_eq!(keypair.pubkey().to_string(), wallet.address);
    }

    #[test]
    fn test_get_solana_address_function() {
        use simple_wallet::solana_lib::get_solana_address;
        let address = get_solana_address(&TEST_SEED);
        let wallet = SolanaWallet::create_from_seed(&TEST_SEED).unwrap();
        assert_eq!(address, wallet.address);
    }

    #[test]
    fn test_address_validation() {
        // Test valid Ethereum address
        let eth_addr = "0x742d35Cc6634C0532925a3b844Bc454e4438f44e";
        assert!(ethers::types::Address::from_str(eth_addr).is_ok());

        // Test valid Bitcoin testnet address
        let btc_addr = "tb1qrp33g0q5c5txsp9arysrx4k6zdkfs4nce4xj0gdcccefvpysxf3q0sl5k7";
        assert!(bitcoin::Address::from_str(btc_addr).is_ok());

        // Test valid Solana address
        let sol_addr = "11111111111111111111111111111112";
        assert!(solana_sdk::pubkey::Pubkey::from_str(sol_addr).is_ok());
    }

    #[test]
    fn test_wallet_deterministic_generation() {
        // Test that the same seed always generates the same wallets
        let seed1 = [1u8; 64];
        let seed2 = [1u8; 64];

        let eth_wallet1 = EthWallet::create_from_seed(&seed1).unwrap();
        let eth_wallet2 = EthWallet::create_from_seed(&seed2).unwrap();
        assert_eq!(eth_wallet1.address, eth_wallet2.address);

        let btc_wallet1 = BtcWallet::create_from_seed(&seed1).unwrap();
        let btc_wallet2 = BtcWallet::create_from_seed(&seed2).unwrap();
        assert_eq!(btc_wallet1.address, btc_wallet2.address);

        let sol_wallet1 = SolanaWallet::create_from_seed(&seed1).unwrap();
        let sol_wallet2 = SolanaWallet::create_from_seed(&seed2).unwrap();
        assert_eq!(sol_wallet1.address, sol_wallet2.address);
    }

    #[test]
    fn test_wallet_unique_generation() {
        // Test that different seeds generate different wallets
        let seed1 = [1u8; 64];
        let seed2 = [2u8; 64];

        let eth_wallet1 = EthWallet::create_from_seed(&seed1).unwrap();
        let eth_wallet2 = EthWallet::create_from_seed(&seed2).unwrap();
        assert_ne!(eth_wallet1.address, eth_wallet2.address);

        let btc_wallet1 = BtcWallet::create_from_seed(&seed1).unwrap();
        let btc_wallet2 = BtcWallet::create_from_seed(&seed2).unwrap();
        assert_ne!(btc_wallet1.address, btc_wallet2.address);

        let sol_wallet1 = SolanaWallet::create_from_seed(&seed1).unwrap();
        let sol_wallet2 = SolanaWallet::create_from_seed(&seed2).unwrap();
        assert_ne!(sol_wallet1.address, sol_wallet2.address);
    }
}