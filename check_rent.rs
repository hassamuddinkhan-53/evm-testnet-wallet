use solana_client::rpc_client::RpcClient;
use solana_sdk::commitment_config::CommitmentConfig;
use std::str::FromStr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = RpcClient::new_with_commitment(
        "https://api.testnet.solana.com".to_string(),
        CommitmentConfig::confirmed()
    );

    // Get minimum balance for rent exemption (0 bytes of data)
    let rent_exempt_minimum = client.get_minimum_balance_for_rent_exemption(0)?;
    println!("Rent-exempt minimum: {} lamports ({:.6} SOL)",
             rent_exempt_minimum,
             rent_exempt_minimum as f64 / 1_000_000_000.0);

    // Check a specific account
    let address = "13qpQJYskzuCVL6GNbCYg8zqGshihgwVNHrGMckZDXvJ";
    let pubkey = solana_sdk::pubkey::Pubkey::from_str(address)?;

    match client.get_account(&pubkey) {
        Ok(account) => {
            println!("Account exists:");
            println!("  Balance: {} lamports ({:.6} SOL)",
                     account.lamports,
                     account.lamports as f64 / 1_000_000_000.0);
            println!("  Rent-exempt: {}", account.lamports >= rent_exempt_minimum);
        }
        Err(_) => {
            println!("Account does not exist or has 0 balance");
        }
    }

    Ok(())
}