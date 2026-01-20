use anyhow::{anyhow, Result};
use bitcoin::{
    Address, Network, PrivateKey, PublicKey, Transaction, TxIn, TxOut, ScriptBuf, OutPoint,
    sighash::{SighashCache, EcdsaSighashType}, witness::Witness, Amount, Sequence, absolute::LockTime, transaction::Version, hashes::Hash,
};
use bitcoin::secp256k1::{Secp256k1, SecretKey, Message};
use bitcoin::consensus::encode::serialize;
use rand::rngs::OsRng;
use rand::RngCore;
use reqwest::Client;
use serde_json::Value;
use std::str::FromStr;

#[derive(Clone)]
pub struct BtcWallet {
    pub private_key: PrivateKey,
    pub address: String,
}

impl BtcWallet {
    /// Create a new Bitcoin Testnet wallet
    #[allow(dead_code)]
    pub fn create_new() -> Result<Self>     {
        let secp = Secp256k1::new();
        let mut rng = OsRng;
        let mut key_bytes = [0u8; 32];
        rng.fill_bytes(&mut key_bytes);
        let secret_key = SecretKey::from_slice(&key_bytes)?;
        let private_key = PrivateKey {
            compressed: true,
            network: Network::Testnet,
            inner: secret_key,
        };
        let public_key = PublicKey::from_private_key(&secp, &private_key);
        let address = Address::p2wpkh(&public_key, Network::Testnet)?.to_string();

        Ok(Self { private_key, address })
    }

    /// Import a Bitcoin Testnet wallet from WIF private key
    #[allow(dead_code)]
    pub fn from_wif(wif: &str) -> Result<Self> {
        let private_key = PrivateKey::from_wif(wif)?;
        if private_key.network != Network::Testnet {
            return Err(anyhow!("Private key is not for Testnet"));
        }
        let secp = Secp256k1::new();
        let public_key = PublicKey::from_private_key(&secp, &private_key);
        let address = Address::p2wpkh(&public_key, Network::Testnet)?.to_string();

        Ok(Self { private_key, address })
    }

    /// Create a new Bitcoin Testnet wallet from BIP-39 seed.
    pub fn create_from_seed(seed: &[u8]) -> Result<Self> {
        use crate::wallet::master;
        let private_key = master::derive_btc_private_key(seed);
        let secp = Secp256k1::new();
        let public_key = PublicKey::from_private_key(&secp, &private_key);
        let address = Address::p2wpkh(&public_key, Network::Testnet)?.to_string();
        Ok(Self { private_key, address })
    }

    /// Fully implemented BTC send (requires UTXO input)
    pub async fn send_btc(
        &self,
        to_address: &str,
        amount_sat: u64,
        utxos: Vec<(String, u32, u64)>, // vec of (txid, vout, value)
    ) -> Result<String> {
        let secp = Secp256k1::new();

        let to_addr = Address::from_str(to_address)?.assume_checked();
        let from_addr = Address::from_str(&self.address)?.assume_checked();

        let mut txins = vec![];
        let mut total_input = 0u64;

        for (txid_hex, vout, value) in utxos.iter() {
            let txid = bitcoin::Txid::from_str(txid_hex)?;
            txins.push(TxIn {
                previous_output: OutPoint { txid, vout: *vout },
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::default(),
            });
            total_input += *value;
        }

        if total_input < amount_sat {
            return Err(anyhow!("Insufficient funds"));
        }

        let fee = 5000u64; // increased fee for testnet
        if total_input < amount_sat + fee {
            return Err(anyhow!("Insufficient funds (including fee)"));
        }
        let change = total_input - amount_sat - fee;

        let mut txouts = vec![
            TxOut {
                value: Amount::from_sat(amount_sat),
                script_pubkey: to_addr.script_pubkey(),
            },
        ];
        if change > 0 {
            txouts.push(TxOut {
                value: Amount::from_sat(change),
                script_pubkey: from_addr.script_pubkey(),
            });
        }

        let mut tx = Transaction {
            version: Version::TWO,
            lock_time: LockTime::ZERO,
            input: txins,
            output: txouts,
        };

        // Sign each input
        for i in 0..tx.input.len() {
            let script_pubkey = from_addr.script_pubkey();
            let mut cache = SighashCache::new(&tx);
            let sighash = cache.p2wpkh_signature_hash(
                i,
                &script_pubkey,
                Amount::from_sat(utxos[i].2),
                EcdsaSighashType::All,
            )?;
            let msg = Message::from_digest_slice(sighash.as_byte_array())?;
            let sig = secp.sign_ecdsa(&msg, &self.private_key.inner);
            let mut final_sig = sig.serialize_der().to_vec();
            final_sig.push(EcdsaSighashType::All as u32 as u8);

            let pubkey = PublicKey::from_private_key(&secp, &self.private_key);
            tx.input[i].witness.push(final_sig);
            tx.input[i].witness.push(pubkey.inner.serialize().to_vec());
        }

        let tx_hex = hex::encode(serialize(&tx));
        // Broadcast the transaction
        let broadcast_url = "https://api.blockcypher.com/v1/btc/test3/txs/push";
        let payload = serde_json::json!({"tx": tx_hex});
        let resp = Client::new()
            .post(broadcast_url)
            .header("Content-Type", "application/json")
            .json(&payload)
            .send()
            .await?;
        if resp.status().is_success() {
            let resp_json: Value = resp.json().await?;
            let txid = resp_json["tx"]["hash"].as_str().unwrap_or("unknown");
            Ok(txid.to_string())
        } else {
            Err(anyhow!("Failed to broadcast transaction"))
        }
    }

    /// Send BTC (fetches UTXOs automatically)
    pub async fn send_transaction(&self, to_address: &str, amount: f64) -> Result<String> {
        let amount_sat = (amount * 100_000_000.0) as u64;
        let utxos = self.fetch_utxos().await?;
        if utxos.is_empty() {
            return Err(anyhow!("No UTXOs available"));
        }
        let to_addr = Address::from_str(to_address)?.assume_checked();
        if *to_addr.network() != Network::Testnet {
            return Err(anyhow!("Recipient address is not for Bitcoin Testnet"));
        }
        self.send_btc(to_address, amount_sat, utxos).await
    }

    /// Fetch UTXOs for the wallet address
    async fn fetch_utxos(&self) -> Result<Vec<(String, u32, u64)>> {
        let client = Client::builder()
            .user_agent("simple-wallet/1.0")
            .build()?;
        let url = format!("https://mempool.space/testnet/api/address/{}/utxo", self.address);
        let response = client.get(&url).send().await?;
        if !response.status().is_success() {
            return Ok(vec![]); // No UTXOs if error
        }
        let resp: Vec<Value> = response.json().await?;
        let mut utxos = vec![];
        for utxo in resp {
            let txid = utxo["txid"].as_str().unwrap().to_string();
            let vout = utxo["vout"].as_u64().unwrap() as u32;
            let value = utxo["value"].as_u64().unwrap();
            // For sending, use all UTXOs, but ideally confirmed; testnet allows unconfirmed
            utxos.push((txid, vout, value));
        }
        Ok(utxos)
    }
}

/// Get BTC balance from Mempool Testnet API using address stats
pub async fn get_btc_balance(address: &str) -> Result<f64> {
    let client = Client::builder()
        .user_agent("simple-wallet/1.0")
        .build()?;
    let url = format!("https://mempool.space/testnet/api/address/{}", address);
    let response = client.get(&url).send().await?;
    if !response.status().is_success() {
        return Ok(0.0); // Assume 0 balance for non-existent or error addresses
    }
    let resp: Value = response.json().await?;
    let chain_funded = resp["chain_stats"]["funded_txo_sum"].as_u64().unwrap_or(0);
    let chain_spent = resp["chain_stats"]["spent_txo_sum"].as_u64().unwrap_or(0);
    let mempool_funded = resp["mempool_stats"]["funded_txo_sum"].as_u64().unwrap_or(0);
    let mempool_spent = resp["mempool_stats"]["spent_txo_sum"].as_u64().unwrap_or(0);
    let balance_sat = (chain_funded + mempool_funded).saturating_sub(chain_spent + mempool_spent);
    Ok(balance_sat as f64 / 100_000_000.0)
}
