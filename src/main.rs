use anyhow::{anyhow, Result};
use fltk::{
    app,
    button::Button,
    enums::{Align, Color, Font, FrameType},
    frame::Frame,
    input::Input,
    menu::Choice,
    prelude::*,
    text::TextEditor,
    window::Window,
};
use std::cell::RefCell;
use std::fs;
use std::rc::Rc;

mod wallet_lib;
mod bitcoin_lib;
mod solana_lib;
mod wallet;

use wallet_lib::EthWallet;
use bitcoin_lib::BtcWallet;
use solana_lib::SolanaWallet;

/* =========================
   File helpers
========================= */
fn save_eth_key(key: &str) -> Result<()> {
    fs::write("wallet_eth.key", key)?;
    Ok(())
}

fn load_eth_key() -> Result<String> {
    Ok(fs::read_to_string("wallet_eth.key")?)
}

fn save_btc_key(key: &str) -> Result<()> {
    fs::write("wallet_btc.key", key)?;
    Ok(())
}

fn load_btc_key() -> Result<String> {
    Ok(fs::read_to_string("wallet_btc.key")?)
}

fn save_seed(seed: &[u8; 64]) -> Result<()> {
    fs::write("wallet.seed", hex::encode(seed))?;
    Ok(())
}

fn load_seed() -> Result<[u8; 64]> {
    let hex = fs::read_to_string("wallet.seed")?;
    let bytes = hex::decode(hex)?;
    if bytes.len() != 64 {
        return Err(anyhow!("Invalid seed length"));
    }
    let mut arr = [0u8; 64];
    arr.copy_from_slice(&bytes);
    Ok(arr)
}

/* =========================
   UI constants
========================= */
const TITLE: &str = "Simple Wallet";
const PRIMARY_COLOR: Color = Color::from_rgb(0, 123, 255);
const BACKGROUND_COLOR: Color = Color::White;
const SURFACE_COLOR: Color = Color::from_rgb(248, 249, 250);
const TEXT_COLOR: Color = Color::Black;
const TEXT_SECONDARY_COLOR: Color = Color::from_rgb(108, 117, 125);

#[derive(Clone, Copy, PartialEq)]
enum NetworkType {
    Ethereum,
    Bitcoin,
    Solana,
}

#[tokio::main]
async fn main() -> Result<()> {
    let app = app::App::default();

    let mut wind = Window::default()
        .with_size(800, 600)
        .with_label(TITLE);
    wind.set_color(BACKGROUND_COLOR);

    /* =========================
       Header
    ========================= */
    let mut header = Frame::new(0, 0, 800, 60, "Simple Wallet");
    header.set_color(PRIMARY_COLOR);
    header.set_label_color(Color::White);
    header.set_label_font(Font::HelveticaBold);
    header.set_label_size(24);
    header.set_frame(FrameType::FlatBox);

    /* =========================
       Network selector
    ========================= */
    let mut network_choice = Choice::new(20, 90, 250, 40, "Network:");
    network_choice.set_align(Align::Top | Align::Left);
    network_choice.add_choice("Ethereum Sepolia|Bitcoin Testnet|Solana Testnet");
    network_choice.set_value(0);

    /* =========================
       Seed Phrase input
    ========================= */
    let mut inp_seed_phrase =
        Input::new(20, 160, 400, 40, "Seed Phrase (leave empty for new wallet):");
    style_input(&mut inp_seed_phrase);
    inp_seed_phrase.set_align(Align::Top | Align::Left);

    /* =========================
       Buttons
    ========================= */
    let mut btn_create = Button::new(20, 220, 150, 45, "Create Wallet");
    let mut btn_import = Button::new(180, 220, 150, 45, "Import Wallet");
    let mut btn_balance = Button::new(340, 220, 150, 45, "Check Balance");
    let mut btn_send = Button::new(500, 220, 150, 45, "Send");

    for b in [&mut btn_create, &mut btn_import, &mut btn_balance, &mut btn_send] {
        style_button(b);
    }

    /* =========================
       Address display
    ========================= */
    let mut frame_address = Frame::new(20, 280, 760, 50, "No wallet loaded");
    frame_address.set_frame(FrameType::BorderBox);
    frame_address.set_color(SURFACE_COLOR);
    frame_address.set_label_font(Font::Courier);
    frame_address.set_label_size(11);

    /* =========================
       Status display
    ========================= */
    let mut frame_status =
        Frame::new(20, 340, 760, 40, "Ready to create or import a wallet");
    frame_status.set_frame(FrameType::BorderBox);
    frame_status.set_color(SURFACE_COLOR);
    frame_status.set_label_color(TEXT_SECONDARY_COLOR);

    /* =========================
       Send fields
    ========================= */
    let mut inp_address =
        Input::new(20, 410, 350, 40, "Recipient Address:");
    style_input(&mut inp_address);
    inp_address.set_align(Align::Top | Align::Left);

    let mut inp_amount =
        Input::new(400, 410, 200, 40, "Send Amount:");
    style_input(&mut inp_amount);
    inp_amount.set_align(Align::Top | Align::Left);
    inp_amount.set_value("0.01");

    /* =========================
       Output log
    ========================= */
    let mut txt_output = TextEditor::new(20, 470, 760, 110, "");
    txt_output.set_buffer(fltk::text::TextBuffer::default());

    /* =========================
       Footer
    ========================= */
    let mut footer =
        Frame::new(0, 570, 800, 30, "Testnet Mode - Sepolia | Bitcoin Testnet | Solana Testnet");
    footer.set_frame(FrameType::FlatBox);
    footer.set_color(SURFACE_COLOR);
    footer.set_label_size(10);
    footer.set_label_color(TEXT_SECONDARY_COLOR);

    wind.end();
    wind.show();

    /* =========================
       State
    ========================= */
    let current_network: Rc<RefCell<NetworkType>> = Rc::new(RefCell::new(NetworkType::Ethereum));
    let frame_status_rc: Rc<RefCell<Frame>> = Rc::new(RefCell::new(frame_status));
    let frame_address_rc: Rc<RefCell<Frame>> = Rc::new(RefCell::new(frame_address));
    let current_eth_wallet_rc: Rc<RefCell<Option<EthWallet>>> = Rc::new(RefCell::new(None));
    let current_btc_wallet_rc: Rc<RefCell<Option<BtcWallet>>> = Rc::new(RefCell::new(None));
    let current_solana_wallet_rc: Rc<RefCell<Option<SolanaWallet>>> = Rc::new(RefCell::new(None));

    // Load existing wallets from seed
    if let Ok(seed) = load_seed() {
        if let Ok(eth_wallet) = EthWallet::create_from_seed(&seed) {
            *current_eth_wallet_rc.borrow_mut() = Some(eth_wallet.clone());
            log_output(&txt_output, &format!("✓ Loaded Ethereum wallet: {}\n", eth_wallet.address));
        }
        if let Ok(btc_wallet) = BtcWallet::create_from_seed(&seed) {
            *current_btc_wallet_rc.borrow_mut() = Some(btc_wallet.clone());
            log_output(&txt_output, &format!("✓ Loaded Bitcoin wallet: {}\n", btc_wallet.address));
        }
        if let Ok(solana_wallet) = SolanaWallet::create_from_seed(&seed) {
            *current_solana_wallet_rc.borrow_mut() = Some(solana_wallet.clone());
            log_output(&txt_output, &format!("✓ Loaded Solana wallet: {}\n", solana_wallet.address));
        }
    }

    // Update UI
    {
        let net = current_network.borrow();
        let status_label = match *net {
            NetworkType::Ethereum => {
                if current_eth_wallet_rc.borrow().is_some() {
                    "✓ Ethereum wallet loaded - Ready to send and receive"
                } else {
                    "Ethereum Sepolia Testnet - Create or import a wallet"
                }
            }
            NetworkType::Bitcoin => {
                if current_btc_wallet_rc.borrow().is_some() {
                    "✓ Bitcoin wallet loaded - Ready to send and receive"
                } else {
                    "Bitcoin Testnet - Create or import a wallet"
                }
            }
            NetworkType::Solana => {
                if current_solana_wallet_rc.borrow().is_some() {
                    "✓ Solana wallet loaded - Ready to send and receive"
                } else {
                    "Solana Testnet - Create or import a wallet"
                }
            }
        };
        frame_status_rc.borrow_mut().set_label(status_label);
        let addr_label = match *net {
            NetworkType::Ethereum => {
                if let Some(wallet) = current_eth_wallet_rc.borrow().as_ref() {
                    format!("Ethereum Address: {}", wallet.address)
                } else {
                    "No Ethereum wallet loaded".to_string()
                }
            }
            NetworkType::Bitcoin => {
                if let Some(wallet) = current_btc_wallet_rc.borrow().as_ref() {
                    format!("Bitcoin Address: {}", wallet.address)
                } else {
                    "No Bitcoin wallet loaded".to_string()
                }
            }
            NetworkType::Solana => {
                if let Some(wallet) = current_solana_wallet_rc.borrow().as_ref() {
                    format!("Solana Address: {}", wallet.address)
                } else {
                    "No Solana wallet loaded".to_string()
                }
            }
        };
        frame_address_rc.borrow_mut().set_label(&addr_label);
    }

    /* =========================
       Channels
    ========================= */
    let (tx, rx) = app::channel::<String>();
    let tx_clone = tx.clone();
    btn_create.emit(tx_clone.clone(), "CREATE".to_string());
    btn_import.emit(tx_clone.clone(), "IMPORT".to_string());
    btn_balance.emit(tx_clone.clone(), "BALANCE".to_string());
    btn_send.emit(tx_clone, "SEND".to_string());
    let mut current_eth_wallet: Option<EthWallet> = (*current_eth_wallet_rc.borrow()).clone();
    let mut current_btc_wallet: Option<BtcWallet> = (*current_btc_wallet_rc.borrow()).clone();
    let mut current_solana_wallet: Option<SolanaWallet> = (*current_solana_wallet_rc.borrow()).clone();
    let mut imported_address: Option<String> = None;

    // Network dropdown callback
    {
        let current_network_cb = Rc::clone(&current_network);
        let frame_status_cb = Rc::clone(&frame_status_rc);
        let frame_address_cb = Rc::clone(&frame_address_rc);
        let current_eth_wallet_cb = Rc::clone(&current_eth_wallet_rc);
        let current_btc_wallet_cb = Rc::clone(&current_btc_wallet_rc);
        let current_solana_wallet_cb = Rc::clone(&current_solana_wallet_rc);

        network_choice.set_callback(move |c| {
            let mut net = current_network_cb.borrow_mut();
            *net = match c.value() {
                0 => NetworkType::Ethereum,
                1 => NetworkType::Bitcoin,
                2 => NetworkType::Solana,
                _ => NetworkType::Ethereum,
            };
            let status_label = match *net {
                NetworkType::Ethereum => {
                    if current_eth_wallet_cb.borrow().is_some() {
                        "✓ Ethereum wallet loaded - Ready to send and receive"
                    } else {
                        "Ethereum Sepolia Testnet - Create or import a wallet"
                    }
                }
                NetworkType::Bitcoin => {
                    if current_btc_wallet_cb.borrow().is_some() {
                        "✓ Bitcoin wallet loaded - Ready to send and receive"
                    } else {
                        "Bitcoin Testnet - Create or import a wallet"
                    }
                }
                NetworkType::Solana => {
                    if current_solana_wallet_cb.borrow().is_some() {
                        "✓ Solana wallet loaded - Ready to send and receive"
                    } else {
                        "Solana Testnet - Create or import a wallet"
                    }
                }
            };
            frame_status_cb.borrow_mut().set_label(status_label);
            let addr_label = match *net {
                NetworkType::Ethereum => {
                    if let Some(wallet) = current_eth_wallet_cb.borrow().as_ref() {
                        format!("Ethereum Address: {}", wallet.address)
                    } else {
                        "No Ethereum wallet loaded".to_string()
                    }
                }
                NetworkType::Bitcoin => {
                    if let Some(wallet) = current_btc_wallet_cb.borrow().as_ref() {
                        format!("Bitcoin Address: {}", wallet.address)
                    } else {
                        "No Bitcoin wallet loaded".to_string()
                    }
                }
                NetworkType::Solana => {
                    if let Some(wallet) = current_solana_wallet_cb.borrow().as_ref() {
                        format!("Solana Address: {}", wallet.address)
                    } else {
                        "No Solana wallet loaded".to_string()
                    }
                }
            };
            frame_address_cb.borrow_mut().set_label(&addr_label);
        });
    }

    while app.wait() {
        if let Some(msg) = rx.recv() {
            match msg.as_str() {
                "CREATE" => {
                    let seed_phrase_input = inp_seed_phrase.value();
    let mnemonic = if seed_phrase_input.is_empty() {
        // Generate new
        match wallet::seed::generate_mnemonic(12) {
            Ok(m) => m,
            Err(e) => {
                log_output(&txt_output, &format!("Failed to generate mnemonic: {}\n", e));
                continue;
            }
        }
    } else {
                        // Import
                        match wallet::seed::validate_mnemonic(&seed_phrase_input) {
                            Ok(m) => m,
                            Err(e) => {
                                log_output(&txt_output, &format!("Invalid seed phrase: {}\n", e));
                                continue;
                            }
                        }
                    };
                    if seed_phrase_input.is_empty() {
                        log_output(&txt_output, &format!("Generated Seed Phrase (SAVE THIS SECURELY, NEVER SHARE):\n{}\n", mnemonic.to_string()));
                    }
                    let seed = wallet::master::mnemonic_to_seed(&mnemonic, "");
                    // Create all wallets
                    let eth_wallet = match EthWallet::create_from_seed(&seed) {
                        Ok(w) => w,
                        Err(e) => {
                            log_output(&txt_output, &format!("Failed to create ETH wallet: {}\n", e));
                            continue;
                        }
                    };
                    let btc_wallet = match BtcWallet::create_from_seed(&seed) {
                        Ok(w) => w,
                        Err(e) => {
                            log_output(&txt_output, &format!("Failed to create BTC wallet: {}\n", e));
                            continue;
                        }
                    };
                    let solana_wallet = match SolanaWallet::create_from_seed(&seed) {
                        Ok(w) => w,
                        Err(e) => {
                            log_output(&txt_output, &format!("Failed to create Solana wallet: {}\n", e));
                            continue;
                        }
                    };
                    // Save seed
                    if let Err(_) = save_seed(&seed) {
                        log_output(&txt_output, "⚠ Failed to save seed\n");
                    }
                    current_eth_wallet = Some(eth_wallet.clone());
                    *current_eth_wallet_rc.borrow_mut() = Some(eth_wallet.clone());
                    current_btc_wallet = Some(btc_wallet.clone());
                    *current_btc_wallet_rc.borrow_mut() = Some(btc_wallet.clone());
                    current_solana_wallet = Some(solana_wallet.clone());
                    *current_solana_wallet_rc.borrow_mut() = Some(solana_wallet.clone());
                    imported_address = None;
                    // Update UI based on current network
                    match *current_network.borrow() {
                        NetworkType::Ethereum => {
                            frame_address_rc.borrow_mut().set_label(&format!("Ethereum Address: {}", eth_wallet.address));
                            frame_status_rc.borrow_mut().set_label("✓ Ethereum wallet created - Ready to send and receive");
                            log_output(&txt_output, &format!("✓ Ethereum wallet created: {}\n", eth_wallet.address));
                        }
                        NetworkType::Bitcoin => {
                            frame_address_rc.borrow_mut().set_label(&format!("Bitcoin Address: {}", btc_wallet.address));
                            frame_status_rc.borrow_mut().set_label("✓ Bitcoin wallet created - Ready to send and receive");
                            log_output(&txt_output, &format!("✓ Bitcoin wallet created: {}\n", btc_wallet.address));
                        }
                        NetworkType::Solana => {
                            frame_address_rc.borrow_mut().set_label(&format!("Solana Address: {}", solana_wallet.address));
                            frame_status_rc.borrow_mut().set_label("✓ Solana wallet created - Ready to send and receive");
                            log_output(&txt_output, &format!("✓ Solana wallet created: {}\n", solana_wallet.address));
                        }
                    }
                }

                "IMPORT" => {
                    let seed_phrase_input = inp_seed_phrase.value();
                    let address_input = inp_address.value();

                    if !seed_phrase_input.is_empty() {
                        // Import seed
                        let mnemonic = match wallet::seed::validate_mnemonic(&seed_phrase_input) {
                            Ok(m) => m,
                            Err(e) => {
                                log_output(&txt_output, &format!("Invalid seed phrase: {}\n", e));
                                continue;
                            }
                        };
                        let seed = wallet::master::mnemonic_to_seed(&mnemonic, "");
                        // Create all wallets
                        let eth_wallet = match EthWallet::create_from_seed(&seed) {
                            Ok(w) => w,
                            Err(e) => {
                                log_output(&txt_output, &format!("Failed to create ETH wallet: {}\n", e));
                                continue;
                            }
                        };
                        let btc_wallet = match BtcWallet::create_from_seed(&seed) {
                            Ok(w) => w,
                            Err(e) => {
                                log_output(&txt_output, &format!("Failed to create BTC wallet: {}\n", e));
                                continue;
                            }
                        };
                        let solana_wallet = match SolanaWallet::create_from_seed(&seed) {
                            Ok(w) => w,
                            Err(e) => {
                                log_output(&txt_output, &format!("Failed to create Solana wallet: {}\n", e));
                                continue;
                            }
                        };
                        // Save seed
                        if let Err(_) = save_seed(&seed) {
                            log_output(&txt_output, "⚠ Failed to save seed\n");
                        }
                        current_eth_wallet = Some(eth_wallet.clone());
                        *current_eth_wallet_rc.borrow_mut() = Some(eth_wallet.clone());
                        current_btc_wallet = Some(btc_wallet.clone());
                        *current_btc_wallet_rc.borrow_mut() = Some(btc_wallet.clone());
                        current_solana_wallet = Some(solana_wallet.clone());
                        *current_solana_wallet_rc.borrow_mut() = Some(solana_wallet.clone());
                        imported_address = None;
                        // Update UI based on current network
                        match *current_network.borrow() {
                            NetworkType::Ethereum => {
                                frame_address_rc.borrow_mut().set_label(&format!("Ethereum Address: {}", eth_wallet.address));
                                frame_status_rc.borrow_mut().set_label("✓ Ethereum wallet imported from seed - Ready to send and receive");
                                log_output(&txt_output, &format!("✓ Ethereum wallet imported: {}\n", eth_wallet.address));
                            }
                            NetworkType::Bitcoin => {
                                frame_address_rc.borrow_mut().set_label(&format!("Bitcoin Address: {}", btc_wallet.address));
                                frame_status_rc.borrow_mut().set_label("✓ Bitcoin wallet imported from seed - Ready to send and receive");
                                log_output(&txt_output, &format!("✓ Bitcoin wallet imported: {}\n", btc_wallet.address));
                            }
                            NetworkType::Solana => {
                                frame_address_rc.borrow_mut().set_label(&format!("Solana Address: {}", solana_wallet.address));
                                frame_status_rc.borrow_mut().set_label("✓ Solana wallet imported from seed - Ready to send and receive");
                                log_output(&txt_output, &format!("✓ Solana wallet imported: {}\n", solana_wallet.address));
                            }
                        }
                    } else if !address_input.is_empty() {
                        // Import address only
                        imported_address = Some(address_input.clone());
                        current_eth_wallet = None;
                        current_btc_wallet = None;
                        current_solana_wallet = None;
                        *current_eth_wallet_rc.borrow_mut() = None;
                        *current_btc_wallet_rc.borrow_mut() = None;
                        *current_solana_wallet_rc.borrow_mut() = None;
                        match *current_network.borrow() {
                            NetworkType::Ethereum => {
                                frame_address_rc.borrow_mut().set_label(&format!("Ethereum Address: {}", address_input));
                                frame_status_rc.borrow_mut().set_label("Address imported - Sending disabled without private key");
                                log_output(&txt_output, &format!("✓ Ethereum address imported: {}\n", address_input));
                            }
                            NetworkType::Bitcoin => {
                                frame_address_rc.borrow_mut().set_label(&format!("Bitcoin Address: {}", address_input));
                                frame_status_rc.borrow_mut().set_label("Address imported - Sending disabled without private key");
                                log_output(&txt_output, &format!("✓ Bitcoin address imported: {}\n", address_input));
                            }
                            NetworkType::Solana => {
                                frame_address_rc.borrow_mut().set_label(&format!("Solana Address: {}", address_input));
                                frame_status_rc.borrow_mut().set_label("Address imported - Sending disabled without private key");
                                log_output(&txt_output, &format!("✓ Solana address imported: {}\n", address_input));
                            }
                        }
                    } else {
                        log_output(&txt_output, "✗ Please provide a seed phrase or address to import\n");
                    }
                }

                "BALANCE" => {
                    frame_status_rc.borrow_mut().set_label("💹 Fetching balance...");
                    app::redraw();

                    let addr = match *current_network.borrow() {
                        NetworkType::Ethereum => if let Some(w) = &current_eth_wallet { w.address.clone() } else if let Some(a) = &imported_address { a.clone() } else { log_output(&txt_output, "✗ No Ethereum wallet selected\n"); continue; },
                        NetworkType::Bitcoin => if let Some(w) = &current_btc_wallet { w.address.clone() } else if let Some(a) = &imported_address { a.clone() } else { log_output(&txt_output, "✗ No Bitcoin wallet selected\n"); continue; },
                        NetworkType::Solana => if let Some(w) = &current_solana_wallet { w.address.clone() } else if let Some(a) = &imported_address { a.clone() } else { log_output(&txt_output, "✗ No Solana wallet selected\n"); continue; },
                    };

                    let tx_clone = tx.clone();
                    let net = *current_network.borrow();
                    tokio::spawn(async move {
                        let result = match net {
                            NetworkType::Ethereum => {
                                match EthWallet::get_balance(&addr).await {
                                    Ok(bal) => format!("BALANCE_SUCCESS_ETH:{}", bal),
                                    Err(e) => format!("BALANCE_ERROR:{}", e),
                                }
                            }
                            NetworkType::Bitcoin => {
                                match bitcoin_lib::get_btc_balance(&addr).await {
                                    Ok(bal) => format!("BALANCE_SUCCESS_BTC:{:.8}", bal),
                                    Err(e) => format!("BALANCE_ERROR:{}", e),
                                }
                            }
                            NetworkType::Solana => {
                                match solana_lib::get_solana_balance(&addr).await {
                                    Ok(bal) => format!("BALANCE_SUCCESS_SOL:{:.8}", bal),
                                    Err(e) => format!("BALANCE_ERROR:{}", e),
                                }
                            }
                        };
                        let _ = tx_clone.send(result);
                    });
                }

                "SEND" => {
                    let to_addr = inp_address.value();
                    let amount: f64 = match inp_amount.value().parse() {
                        Ok(v) => v,
                        Err(_) => {
                            log_output(&txt_output, "✗ Invalid amount\n");
                            continue;
                        }
                    };

                    frame_status_rc.borrow_mut().set_label("📤 Sending...");
                    app::redraw();

                    let net = *current_network.borrow();
                    match net {
                        NetworkType::Ethereum => {
                            if let Some(wallet) = &current_eth_wallet {
                                let wallet_clone = wallet.clone();
                                let to_addr_clone = to_addr.clone();
                                let tx_clone = tx.clone();
                                tokio::spawn(async move {
                                    match wallet_clone.send_transaction(&to_addr_clone, amount).await {
                                        Ok(tx) => {
                                            let _ = tx_clone.send(format!("SEND_SUCCESS_ETH:{}:{}", tx, amount));
                                        }
                                        Err(e) => {
                                            let _ = tx_clone.send(format!("SEND_ERROR:{}", e));
                                        }
                                    }
                                });
                            } else {
                                log_output(&txt_output, "✗ No ETH wallet loaded\n");
                            }
                        }
                        NetworkType::Bitcoin => {
                            if let Some(wallet) = &current_btc_wallet {
                                let wallet_clone = wallet.clone();
                                let to_addr_clone = to_addr.clone();
                                let tx_clone = tx.clone();
                                tokio::spawn(async move {
                                    match wallet_clone.send_transaction(&to_addr_clone, amount).await {
                                        Ok(txid) => {
                                            let _ = tx_clone.send(format!("SEND_SUCCESS_BTC:{}:{:.8}", txid, amount));
                                        }
                                        Err(e) => {
                                            let _ = tx_clone.send(format!("SEND_ERROR:{}", e));
                                        }
                                    }
                                });
                            } else {
                                if imported_address.is_some() {
                                    log_output(&txt_output, "✗ Cannot send from imported address (no private key available)\n");
                                } else {
                                    log_output(&txt_output, "✗ BTC Send Failed: No wallet created\n");
                                }
                            }
                        }
                        NetworkType::Solana => {
                            if let Some(_wallet) = &current_solana_wallet {
                                let seed = match load_seed() {
                                    Ok(s) => s,
                                    Err(_) => {
                                        log_output(&txt_output, "✗ Solana Send Failed: Seed not found\n");
                                        continue;
                                    }
                                };
                                let to_addr_clone = to_addr.clone();
                                let tx_clone = tx.clone();
                                tokio::spawn(async move {
                                    match solana_lib::send_sol(&seed, &to_addr_clone, amount).await {
                                        Ok(txid) => {
                                            let _ = tx_clone.send(format!("SEND_SUCCESS_SOL:{}:{:.8}", txid, amount));
                                        }
                                        Err(e) => {
                                            let _ = tx_clone.send(format!("SEND_ERROR:{}", e));
                                        }
                                    }
                                });
                            } else {
                                if imported_address.is_some() {
                                    log_output(&txt_output, "✗ Cannot send from imported address (no private key available)\n");
                                } else {
                                    log_output(&txt_output, "✗ Solana Send Failed: No wallet created\n");
                                }
                            }
                        }
                    }
                }

                msg if msg.starts_with("BALANCE_SUCCESS_ETH:") => {
                    let bal = &msg["BALANCE_SUCCESS_ETH:".len()..];
                    frame_status_rc.borrow_mut().set_label(
                        &format!("✓ ETH Balance: {}\nNetwork: Sepolia", bal),
                    );
                    log_output(&txt_output, &format!("✓ ETH Balance: {}\n", bal));
                }

                msg if msg.starts_with("BALANCE_SUCCESS_BTC:") => {
                    let bal: f64 = msg["BALANCE_SUCCESS_BTC:".len()..].parse().unwrap_or(0.0);
                    frame_status_rc.borrow_mut().set_label(
                        &format!("✓ BTC Balance: {:.8} BTC\nNetwork: Testnet", bal),
                    );
                    log_output(&txt_output, &format!("✓ BTC Balance: {:.8}\n", bal));
                }

                msg if msg.starts_with("BALANCE_SUCCESS_SOL:") => {
                    let bal: f64 = msg["BALANCE_SUCCESS_SOL:".len()..].parse().unwrap_or(0.0);
                    frame_status_rc.borrow_mut().set_label(
                        &format!("✓ SOL Balance: {:.8} SOL\nNetwork: Testnet", bal),
                    );
                    log_output(&txt_output, &format!("✓ SOL Balance: {:.8}\n", bal));
                }

                msg if msg.starts_with("BALANCE_ERROR:") => {
                    let err = &msg["BALANCE_ERROR:".len()..];
                    frame_status_rc.borrow_mut().set_label("✗ Balance fetch failed");
                    log_output(&txt_output, &format!("✗ Balance Error: {}\n", err));
                }

                msg if msg.starts_with("SEND_SUCCESS_ETH:") => {
                    let parts: Vec<&str> = msg["SEND_SUCCESS_ETH:".len()..].split(':').collect();
                    if parts.len() == 2 {
                        let tx = parts[0];
                        let amount: f64 = parts[1].parse().unwrap_or(0.0);
                        frame_status_rc.borrow_mut().set_label(
                            &format!("✓ ETH Sent!\nTxHash: {}", tx),
                        );
                        log_output(&txt_output, &format!("✓ Sent {} SEP to {}\nTxHash: {}\n", amount, inp_address.value(), tx));
                    }
                }

                msg if msg.starts_with("SEND_SUCCESS_BTC:") => {
                    let parts: Vec<&str> = msg["SEND_SUCCESS_BTC:".len()..].split(':').collect();
                    if parts.len() == 2 {
                        let txid = parts[0];
                        let amount: f64 = parts[1].parse().unwrap_or(0.0);
                        frame_status_rc.borrow_mut().set_label(
                            &format!("✓ BTC Sent!\nTxID: {}", txid),
                        );
                        log_output(&txt_output, &format!("✓ Sent {:.8} BTC to {}\nTxID: {}\n", amount, inp_address.value(), txid));
                    }
                }

                msg if msg.starts_with("SEND_SUCCESS_SOL:") => {
                    let parts: Vec<&str> = msg["SEND_SUCCESS_SOL:".len()..].split(':').collect();
                    if parts.len() == 2 {
                        let txid = parts[0];
                        let amount: f64 = parts[1].parse().unwrap_or(0.0);
                        frame_status_rc.borrow_mut().set_label(
                            &format!("✓ SOL Sent!\nTxID: {}", txid),
                        );
                        log_output(&txt_output, &format!("✓ Sent {:.8} SOL to {}\nTxID: {}\n", amount, inp_address.value(), txid));
                    }
                }

                msg if msg.starts_with("SEND_ERROR:") => {
                    let err = &msg["SEND_ERROR:".len()..];
                    frame_status_rc.borrow_mut().set_label("✗ Send failed");
                    log_output(&txt_output, &format!("✗ Send Error: {}\n", err));
                }

                _ => {}
            }
        }
    }

    Ok(())
}

/* =========================
   Styling helpers
========================= */
fn style_button(btn: &mut Button) {
    btn.set_color(PRIMARY_COLOR);
    btn.set_label_color(Color::White);
    btn.set_label_font(Font::HelveticaBold);
    btn.set_frame(FrameType::BorderBox);
}

fn style_input(inp: &mut Input) {
    inp.set_color(Color::White);
    inp.set_text_color(TEXT_COLOR);
    inp.set_frame(FrameType::BorderBox);
}

fn log_output(txt: &TextEditor, msg: &str) {
    if let Some(mut buf) = txt.buffer() {
        let mut s = buf.text();
        s.push_str(msg);
        buf.set_text(&s);
    }
}
