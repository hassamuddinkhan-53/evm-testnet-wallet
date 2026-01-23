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
use std::io::{self, Write};
use std::rc::Rc;

mod wallet_lib;
mod bitcoin_lib;
mod solana_lib;
mod polygon_lib;
mod avalanche_lib;
mod wallet;

use wallet_lib::EthWallet;
use bitcoin_lib::BtcWallet;
use solana_lib::SolanaWallet;
use polygon_lib::PolygonWallet;
use avalanche_lib::AvalancheWallet;


fn save_seed(seed: &[u8; 64]) -> 
Result<()> {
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
const TITLE: &str = "Multi-Chain Crypto Wallet";
const PRIMARY_COLOR: Color = Color::from_rgb(99, 102, 241);  // Modern indigo
#[allow(dead_code)]
const SECONDARY_COLOR: Color = Color::from_rgb(139, 92, 246);  // Purple accent
#[allow(dead_code)]
const SUCCESS_COLOR: Color = Color::from_rgb(34, 197, 94);  // Green
const BACKGROUND_COLOR: Color = Color::from_rgb(249, 250, 251);  // Light gray
const SURFACE_COLOR: Color = Color::from_rgb(255, 255, 255);  // White
#[allow(dead_code)]
const BORDER_COLOR: Color = Color::from_rgb(229, 231, 235);  // Light border
const TEXT_COLOR: Color = Color::from_rgb(17, 24, 39);  // Dark gray
const TEXT_SECONDARY_COLOR: Color = Color::from_rgb(107, 114, 128);  // Medium gray


#[derive(Clone, Copy, PartialEq)]
enum NetworkType {
    Ethereum,
    Bitcoin,
    Solana,
    Polygon,
    Avalanche,
}

#[tokio::main]
async fn main() -> Result<()> {
    let app = app::App::default();

    let mut wind = Window::default()
        .with_size(900, 1280)
        .with_label(TITLE);
    wind.set_color(BACKGROUND_COLOR);

    /* =========================
       Header
    ========================= */
    let mut header = Frame::new(0, 0, 900, 70, "Multi-Chain Crypto Wallet");
    header.set_color(PRIMARY_COLOR);
    header.set_label_color(Color::White);
    header.set_label_font(Font::HelveticaBold);
    header.set_label_size(24);
    header.set_frame(FrameType::FlatBox);

    /* =========================
       Network selector
    ========================= */
    let mut network_choice = Choice::new(20, 90, 400, 40, "Select Network:");
    network_choice.set_align(Align::Top | Align::Left);
    network_choice.add_choice("Ethereum Sepolia (ETH)|Bitcoin Testnet (BTC)|Solana Testnet (SOL)|Polygon Amoy (MATIC)|Avalanche Fuji (AVAX)");
    network_choice.set_value(0);
    network_choice.set_color(SURFACE_COLOR);
    network_choice.set_label_color(TEXT_COLOR);
    network_choice.set_frame(FrameType::BorderBox);

    /* =========================
       Seed Phrase section
    ========================= */
    let mut lbl_seed = Frame::new(20, 150, 200, 30, "Seed Phrase:");
    lbl_seed.set_label_font(Font::HelveticaBold);
    lbl_seed.set_label_size(12);
    lbl_seed.set_label_color(TEXT_COLOR);

    let mut inp_seed_phrase = Input::new(20, 180, 500, 40, "");
    style_input(&mut inp_seed_phrase);
    inp_seed_phrase.set_align(Align::Top | Align::Left);

    /* =========================
       Wallet Management Buttons
    ========================= */
    let mut lbl_wallet = Frame::new(20, 240, 200, 30, "Wallet Management:");
    lbl_wallet.set_label_font(Font::HelveticaBold);
    lbl_wallet.set_label_size(12);
    lbl_wallet.set_label_color(TEXT_COLOR);

    let mut btn_create = Button::new(20, 270, 160, 45, "Create Wallet");
    let mut btn_import = Button::new(200, 270, 160, 45, "Import Wallet");
    let mut btn_balance = Button::new(380, 270, 160, 45, "Check Balance");
    let mut btn_send = Button::new(560, 270, 160, 45, "Send");

    /* =========================
       Token Buttons
    ========================= */
    let mut lbl_token = Frame::new(20, 330, 200, 30, "Token Operations:");
    lbl_token.set_label_font(Font::HelveticaBold);
    lbl_token.set_label_size(12);
    lbl_token.set_label_color(TEXT_COLOR);

    let mut btn_token_balance = Button::new(20, 360, 160, 45, "Check Tokens");
    let mut btn_send_token = Button::new(200, 360, 160, 45, "Send Token");

    /* =========================
       NFT Buttons
    ========================= */
    let mut lbl_nft = Frame::new(380, 330, 200, 30, "NFT Operations:");
    lbl_nft.set_label_font(Font::HelveticaBold);
    lbl_nft.set_label_size(12);
    lbl_nft.set_label_color(TEXT_COLOR);

    let mut btn_nft_balance = Button::new(380, 360, 160, 45, "Check NFTs");
    let mut btn_send_nft = Button::new(560, 360, 160, 45, "Send NFT");

    /* =========================
       Debug Button
    ========================= */
    let mut btn_debug = Button::new(20, 410, 160, 45, "Debug Balance");

    for b in [&mut btn_create, &mut btn_import, &mut btn_balance, &mut btn_send,
             &mut btn_token_balance, &mut btn_send_token, &mut btn_nft_balance, &mut btn_send_nft,
             &mut btn_debug] {
        style_button(b);
    }

    /* =========================
       Address display
    ========================= */
    let mut lbl_address = Frame::new(20, 430, 200, 30, "Wallet Address:");
    lbl_address.set_label_font(Font::HelveticaBold);
    lbl_address.set_label_size(12);
    lbl_address.set_label_color(TEXT_COLOR);

    let mut frame_address = Frame::new(20, 460, 860, 50, "No wallet loaded");
    frame_address.set_frame(FrameType::BorderBox);
    frame_address.set_color(SURFACE_COLOR);
    frame_address.set_label_font(Font::Courier);
    frame_address.set_label_size(11);

    /* =========================
       Status display
    ========================= */
    let mut lbl_status = Frame::new(20, 520, 200, 30, "Status:");
    lbl_status.set_label_font(Font::HelveticaBold);
    lbl_status.set_label_size(12);
    lbl_status.set_label_color(TEXT_COLOR);

    let mut frame_status = Frame::new(20, 550, 860, 40, "Ready to create or import a wallet");
    frame_status.set_frame(FrameType::BorderBox);
    frame_status.set_color(SURFACE_COLOR);
    frame_status.set_label_color(TEXT_SECONDARY_COLOR);

    /* =========================
       ETH Send Section
    ========================= */
    let mut lbl_eth_send = Frame::new(20, 600, 200, 30, "Send Ethereum:");
    lbl_eth_send.set_label_font(Font::HelveticaBold);
    lbl_eth_send.set_label_size(12);
    lbl_eth_send.set_label_color(TEXT_COLOR);

    let mut lbl_recipient = Frame::new(20, 630, 150, 25, "Recipient Address:");
    lbl_recipient.set_label_font(Font::Helvetica);
    lbl_recipient.set_label_size(11);
    lbl_recipient.set_label_color(TEXT_COLOR);

    let mut inp_address = Input::new(20, 655, 500, 35, "");
    style_input(&mut inp_address);

    let mut lbl_send_amount = Frame::new(540, 630, 100, 25, "Amount (ETH):");
    lbl_send_amount.set_label_font(Font::Helvetica);
    lbl_send_amount.set_label_size(11);
    lbl_send_amount.set_label_color(TEXT_COLOR);

    let mut inp_amount = Input::new(540, 655, 120, 35, "");
    style_input(&mut inp_amount);
    inp_amount.set_value("0.01");

    /* =========================
       Token Section
    ========================= */
    let mut lbl_token_ops = Frame::new(20, 700, 250, 30, "🔷 ERC-20 Token Operations:");
    lbl_token_ops.set_label_font(Font::HelveticaBold);
    lbl_token_ops.set_label_size(14);
    lbl_token_ops.set_label_color(PRIMARY_COLOR);

    let mut lbl_token_contract = Frame::new(20, 735, 250, 25, "📋 Token Contract Address:");
    lbl_token_contract.set_label_font(Font::HelveticaBold);
    lbl_token_contract.set_label_size(12);
    lbl_token_contract.set_label_color(TEXT_COLOR);

    let mut inp_token_address = Input::new(20, 760, 650, 40, "");
    style_input(&mut inp_token_address);
    inp_token_address.set_align(Align::Top | Align::Left);

    let mut lbl_token_amt = Frame::new(20, 810, 200, 25, "💰 Amount to Send:");
    lbl_token_amt.set_label_font(Font::HelveticaBold);
    lbl_token_amt.set_label_size(12);
    lbl_token_amt.set_label_color(TEXT_COLOR);

    let mut inp_token_amount = Input::new(20, 835, 200, 40, "");
    style_input(&mut inp_token_amount);
    inp_token_amount.set_align(Align::Top | Align::Left);
    inp_token_amount.set_value("1.0");

    /* =========================
       NFT Section
    ========================= */
    let mut lbl_nft_ops = Frame::new(20, 890, 250, 30, "🎨 NFT Operations:");
    lbl_nft_ops.set_label_font(Font::HelveticaBold);
    lbl_nft_ops.set_label_size(14);
    lbl_nft_ops.set_label_color(PRIMARY_COLOR);

    let mut lbl_nft_contract = Frame::new(20, 925, 200, 25, "🏛️ NFT Contract Address:");
    lbl_nft_contract.set_label_font(Font::HelveticaBold);
    lbl_nft_contract.set_label_size(12);
    lbl_nft_contract.set_label_color(TEXT_COLOR);

    let mut inp_nft_contract = Input::new(20, 950, 450, 40, "");
    style_input(&mut inp_nft_contract);
    inp_nft_contract.set_align(Align::Top | Align::Left);

    let mut lbl_nft_token_id = Frame::new(500, 925, 150, 25, "🆔 Token ID:");
    lbl_nft_token_id.set_label_font(Font::HelveticaBold);
    lbl_nft_token_id.set_label_size(12);
    lbl_nft_token_id.set_label_color(TEXT_COLOR);

    let mut inp_nft_id = Input::new(500, 950, 170, 40, "");
    style_input(&mut inp_nft_id);
    inp_nft_id.set_align(Align::Top | Align::Left);

    /* =========================
       Output log
    ========================= */
    let mut lbl_output = Frame::new(20, 1010, 200, 30, "📋 Activity Log:");
    lbl_output.set_label_font(Font::HelveticaBold);
    lbl_output.set_label_size(14);
    lbl_output.set_label_color(PRIMARY_COLOR);

    let mut txt_output = TextEditor::new(20, 1040, 860, 150, "");
    txt_output.set_buffer(fltk::text::TextBuffer::default());
    txt_output.set_text_font(Font::Courier);
    txt_output.set_text_size(11);
    txt_output.set_color(SURFACE_COLOR);
    txt_output.set_text_color(TEXT_COLOR);

    /* =========================
       Footer
    ========================= */
    let mut footer = Frame::new(0, 1200, 900, 80, "🌐 Multi-Chain Testnet Mode - Sepolia | Bitcoin Testnet | Solana Testnet | Polygon Amoy | Avalanche Fuji");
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
    let current_polygon_wallet_rc: Rc<RefCell<Option<PolygonWallet>>> = Rc::new(RefCell::new(None));
    let current_avalanche_wallet_rc: Rc<RefCell<Option<AvalancheWallet>>> = Rc::new(RefCell::new(None));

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
        if let Ok(polygon_wallet) = PolygonWallet::create_from_seed(&seed) {
            *current_polygon_wallet_rc.borrow_mut() = Some(polygon_wallet.clone());
            log_output(&txt_output, &format!("✓ Loaded Polygon wallet: {}\n", polygon_wallet.address));
        }
        if let Ok(avalanche_wallet) = AvalancheWallet::create_from_seed(&seed) {
            *current_avalanche_wallet_rc.borrow_mut() = Some(avalanche_wallet.clone());
            log_output(&txt_output, &format!("✓ Loaded Avalanche wallet: {}\n", avalanche_wallet.address));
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
            NetworkType::Polygon => {
                if current_polygon_wallet_rc.borrow().is_some() {
                    "✓ Polygon wallet loaded - Ready to send and receive"
                } else {
                    "Polygon Amoy Testnet - Create or import a wallet"
                }
            }
            NetworkType::Avalanche => {
                if current_avalanche_wallet_rc.borrow().is_some() {
                    "✓ Avalanche wallet loaded - Ready to send and receive"
                } else {
                    "Avalanche Fuji Testnet - Create or import a wallet"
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
            NetworkType::Polygon => {
                if let Some(wallet) = current_polygon_wallet_rc.borrow().as_ref() {
                    format!("Polygon Address: {}", wallet.address)
                } else {
                    "No Polygon wallet loaded".to_string()
                }
            }
            NetworkType::Avalanche => {
                if let Some(wallet) = current_avalanche_wallet_rc.borrow().as_ref() {
                    format!("Avalanche Address: {}", wallet.address)
                } else {
                    "No Avalanche wallet loaded".to_string()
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
    btn_send.emit(tx_clone.clone(), "SEND".to_string());
    btn_token_balance.emit(tx_clone.clone(), "TOKEN_BALANCE".to_string());
    btn_send_token.emit(tx_clone.clone(), "SEND_TOKEN".to_string());
    btn_nft_balance.emit(tx_clone.clone(), "NFT_BALANCE".to_string());
    btn_send_nft.emit(tx_clone.clone(), "SEND_NFT".to_string());
    btn_debug.emit(tx_clone, "DEBUG_BALANCE".to_string());
    let mut current_eth_wallet: Option<EthWallet> = (*current_eth_wallet_rc.borrow()).clone();
    let mut current_btc_wallet: Option<BtcWallet> = (*current_btc_wallet_rc.borrow()).clone();
    let mut current_solana_wallet: Option<SolanaWallet> = (*current_solana_wallet_rc.borrow()).clone();
    let mut current_polygon_wallet: Option<PolygonWallet> = (*current_polygon_wallet_rc.borrow()).clone();
    let mut current_avalanche_wallet: Option<AvalancheWallet> = (*current_avalanche_wallet_rc.borrow()).clone();
    let mut imported_address: Option<String> = None;

    // Network dropdown callback
    {
        let current_network_cb = Rc::clone(&current_network);
        let frame_status_cb = Rc::clone(&frame_status_rc);
        let frame_address_cb = Rc::clone(&frame_address_rc);
        let current_eth_wallet_cb = Rc::clone(&current_eth_wallet_rc);
        let current_btc_wallet_cb = Rc::clone(&current_btc_wallet_rc);
        let current_solana_wallet_cb = Rc::clone(&current_solana_wallet_rc);
        let current_polygon_wallet_cb = Rc::clone(&current_polygon_wallet_rc);
        let current_avalanche_wallet_cb = Rc::clone(&current_avalanche_wallet_rc);

        network_choice.set_callback(move |c| {
            let mut net = current_network_cb.borrow_mut();
            *net = match c.value() {
                0 => NetworkType::Ethereum,
                1 => NetworkType::Bitcoin,
                2 => NetworkType::Solana,
                3 => NetworkType::Polygon,
                4 => NetworkType::Avalanche,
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
                NetworkType::Polygon => {
                    "Polygon Amoy Testnet - Create or import a wallet"
                }
                NetworkType::Avalanche => {
                    "Avalanche Fuji Testnet - Create or import a wallet"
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
                NetworkType::Polygon => {
                    if let Some(wallet) = current_polygon_wallet_cb.borrow().as_ref() {
                        format!("Polygon Address: {}", wallet.address)
                    } else {
                        "No Polygon wallet loaded".to_string()
                    }
                }
                NetworkType::Avalanche => {
                    if let Some(wallet) = current_avalanche_wallet_cb.borrow().as_ref() {
                        format!("Avalanche Address: {}", wallet.address)
                    } else {
                        "No Avalanche wallet loaded".to_string()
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
                    let polygon_wallet = match PolygonWallet::create_from_seed(&seed) {
                        Ok(w) => w,
                        Err(e) => {
                            log_output(&txt_output, &format!("Failed to create Polygon wallet: {}\n", e));
                            continue;
                        }
                    };
                    let avalanche_wallet = match AvalancheWallet::create_from_seed(&seed) {
                        Ok(w) => w,
                        Err(e) => {
                            log_output(&txt_output, &format!("Failed to create Avalanche wallet: {}\n", e));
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
                    current_polygon_wallet = Some(polygon_wallet.clone());
                    *current_polygon_wallet_rc.borrow_mut() = Some(polygon_wallet.clone());
                    current_avalanche_wallet = Some(avalanche_wallet.clone());
                    *current_avalanche_wallet_rc.borrow_mut() = Some(avalanche_wallet.clone());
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
                        NetworkType::Polygon => {
                            frame_address_rc.borrow_mut().set_label(&format!("Polygon Address: {}", polygon_wallet.address));
                            frame_status_rc.borrow_mut().set_label("✓ Polygon wallet created - Ready to send and receive");
                            log_output(&txt_output, &format!("✓ Polygon wallet created: {}\n", polygon_wallet.address));
                        }
                        NetworkType::Avalanche => {
                            frame_address_rc.borrow_mut().set_label(&format!("Avalanche Address: {}", avalanche_wallet.address));
                            frame_status_rc.borrow_mut().set_label("✓ Avalanche wallet created - Ready to send and receive");
                            log_output(&txt_output, &format!("✓ Avalanche wallet created: {}\n", avalanche_wallet.address));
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
                        let polygon_wallet = match PolygonWallet::create_from_seed(&seed) {
                            Ok(w) => w,
                            Err(e) => {
                                log_output(&txt_output, &format!("Failed to create Polygon wallet: {}\n", e));
                                continue;
                            }
                        };
                        let avalanche_wallet = match AvalancheWallet::create_from_seed(&seed) {
                            Ok(w) => w,
                            Err(e) => {
                                log_output(&txt_output, &format!("Failed to create Avalanche wallet: {}\n", e));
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
                        current_polygon_wallet = Some(polygon_wallet.clone());
                        *current_polygon_wallet_rc.borrow_mut() = Some(polygon_wallet.clone());
                        current_avalanche_wallet = Some(avalanche_wallet.clone());
                        *current_avalanche_wallet_rc.borrow_mut() = Some(avalanche_wallet.clone());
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
                            NetworkType::Polygon => {
                                frame_address_rc.borrow_mut().set_label(&format!("Polygon Address: {}", polygon_wallet.address));
                                frame_status_rc.borrow_mut().set_label("✓ Polygon wallet imported from seed - Ready to send and receive");
                                log_output(&txt_output, &format!("✓ Polygon wallet imported: {}\n", polygon_wallet.address));
                            }
                            NetworkType::Avalanche => {
                                frame_address_rc.borrow_mut().set_label(&format!("Avalanche Address: {}", avalanche_wallet.address));
                                frame_status_rc.borrow_mut().set_label("✓ Avalanche wallet imported from seed - Ready to send and receive");
                                log_output(&txt_output, &format!("✓ Avalanche wallet imported: {}\n", avalanche_wallet.address));
                            }
                        }
                    } else if !address_input.is_empty() {
                        // Import address only
                        imported_address = Some(address_input.clone());
                        current_eth_wallet = None;
                        current_btc_wallet = None;
                        current_solana_wallet = None;
                        current_polygon_wallet = None;
                        current_avalanche_wallet = None;
                        *current_eth_wallet_rc.borrow_mut() = None;
                        *current_btc_wallet_rc.borrow_mut() = None;
                        *current_solana_wallet_rc.borrow_mut() = None;
                        *current_polygon_wallet_rc.borrow_mut() = None;
                        *current_avalanche_wallet_rc.borrow_mut() = None;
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
                            NetworkType::Polygon => {
                                frame_address_rc.borrow_mut().set_label(&format!("Polygon Address: {}", address_input));
                                frame_status_rc.borrow_mut().set_label("Address imported - Sending disabled without private key");
                                log_output(&txt_output, &format!("✓ Polygon address imported: {}\n", address_input));
                            }
                            NetworkType::Avalanche => {
                                frame_address_rc.borrow_mut().set_label(&format!("Avalanche Address: {}", address_input));
                                frame_status_rc.borrow_mut().set_label("Address imported - Sending disabled without private key");
                                log_output(&txt_output, &format!("✓ Avalanche address imported: {}\n", address_input));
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
                        NetworkType::Polygon => if let Some(w) = &current_polygon_wallet { w.address.clone() } else if let Some(a) = &imported_address { a.clone() } else { log_output(&txt_output, "✗ No Polygon wallet selected\n"); continue; },
                        NetworkType::Avalanche => if let Some(w) = &current_avalanche_wallet { w.address.clone() } else if let Some(a) = &imported_address { a.clone() } else { log_output(&txt_output, "✗ No Avalanche wallet selected\n"); continue; },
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
                            NetworkType::Polygon => {
                                match PolygonWallet::get_balance(&addr).await {
                                    Ok(bal) => format!("BALANCE_SUCCESS_POLYGON:{}", bal),
                                    Err(e) => format!("BALANCE_ERROR:{}", e),
                                }
                            }
                            NetworkType::Avalanche => {
                                match AvalancheWallet::get_balance(&addr).await {
                                    Ok(bal) => format!("BALANCE_SUCCESS_AVALANCHE:{}", bal),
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
                        NetworkType::Polygon => {
                            if let Some(wallet) = &current_polygon_wallet {
                                let wallet_clone = wallet.clone();
                                let to_addr_clone = to_addr.clone();
                                let tx_clone = tx.clone();
                                tokio::spawn(async move {
                                    match wallet_clone.send_transaction(&to_addr_clone, amount).await {
                                        Ok(tx) => {
                                            let _ = tx_clone.send(format!("SEND_SUCCESS_POLYGON:{}:{}", tx, amount));
                                        }
                                        Err(e) => {
                                            let _ = tx_clone.send(format!("SEND_ERROR:{}", e));
                                        }
                                    }
                                });
                            } else {
                                log_output(&txt_output, "✗ No Polygon wallet loaded\n");
                            }
                        }
                        NetworkType::Avalanche => {
                            if let Some(wallet) = &current_avalanche_wallet {
                                let wallet_clone = wallet.clone();
                                let to_addr_clone = to_addr.clone();
                                let tx_clone = tx.clone();
                                tokio::spawn(async move {
                                    match wallet_clone.send_transaction(&to_addr_clone, amount).await {
                                        Ok(tx) => {
                                            let _ = tx_clone.send(format!("SEND_SUCCESS_AVALANCHE:{}:{}", tx, amount));
                                        }
                                        Err(e) => {
                                            let _ = tx_clone.send(format!("SEND_ERROR:{}", e));
                                        }
                                    }
                                });
                            } else {
                                log_output(&txt_output, "✗ No Avalanche wallet loaded\n");
                            }
                        }
                    }
                }

                "TOKEN_BALANCE" => {
                    frame_status_rc.borrow_mut().set_label("🔍 Checking token balances...");
                    app::redraw();

                    let net = *current_network.borrow();
                    if net == NetworkType::Ethereum {
                        if let Some(wallet) = &current_eth_wallet {
                            let wallet_clone = wallet.clone();
                            let tx_clone = tx.clone();
                            tokio::spawn(async move {
                                match wallet_clone.get_popular_token_balances().await {
                                    Ok(tokens) => {
                                        let mut result = "TOKEN_BALANCES:".to_string();
                                        for token in tokens {
                                            result.push_str(&format!("{} ({}): {} | ", token.symbol, token.name, token.balance));
                                        }
                                        let _ = tx_clone.send(result);
                                    }
                                    Err(e) => {
                                        let _ = tx_clone.send(format!("TOKEN_ERROR:{}", e));
                                    }
                                }
                            });
                        } else {
                            log_output(&txt_output, "✗ No ETH wallet loaded for token balance check\n");
                        }
                    } else {
                        log_output(&txt_output, "✗ Token balance checking only available for Ethereum\n");
                    }
                }

                "SEND_TOKEN" => {
                    let token_addr = inp_token_address.value();
                    let to_addr = inp_address.value();
                    let amount: f64 = match inp_token_amount.value().parse() {
                        Ok(v) => v,
                        Err(_) => {
                            log_output(&txt_output, "✗ Invalid token amount\n");
                            continue;
                        }
                    };

                    if token_addr.is_empty() {
                        log_output(&txt_output, "✗ Please enter token contract address\n");
                        continue;
                    }

                    frame_status_rc.borrow_mut().set_label("📤 Sending tokens...");
                    app::redraw();

                    let net = *current_network.borrow();
                    if net == NetworkType::Ethereum {
                        if let Some(wallet) = &current_eth_wallet {
                            let wallet_clone = wallet.clone();
                            let token_addr_clone = token_addr.clone();
                            let to_addr_clone = to_addr.clone();
                            let tx_clone = tx.clone();
                            tokio::spawn(async move {
                                match wallet_clone.transfer_tokens(&token_addr_clone, &to_addr_clone, amount).await {
                                    Ok(tx_hash) => {
                                        let _ = tx_clone.send(format!("TOKEN_SEND_SUCCESS:{}:{}:{}", tx_hash, amount, to_addr_clone));
                                    }
                                    Err(e) => {
                                        let _ = tx_clone.send(format!("SEND_ERROR:{}", e));
                                    }
                                }
                            });
                        } else {
                            log_output(&txt_output, "✗ No ETH wallet loaded for token transfer\n");
                        }
                    } else {
                        log_output(&txt_output, "✗ Token transfers only available for Ethereum\n");
                    }
                }

                "NFT_BALANCE" => {
                    let contract_addr = inp_nft_contract.value();

                    if contract_addr.is_empty() {
                        log_output(&txt_output, "✗ Please enter NFT contract address\n");
                        continue;
                    }

                    frame_status_rc.borrow_mut().set_label("🔍 Checking NFT balance...");
                    app::redraw();

                    let net = *current_network.borrow();
                    if net == NetworkType::Ethereum {
                        if let Some(wallet) = &current_eth_wallet {
                            let wallet_clone = wallet.clone();
                            let contract_addr_clone = contract_addr.clone();
                            let tx_clone = tx.clone();
                            tokio::spawn(async move {
                                match wallet_clone.get_owned_nfts(&contract_addr_clone).await {
                                    Ok(nfts) => {
                                        let mut result = "NFT_BALANCES:".to_string();
                                        for nft in nfts {
                                            result.push_str(&format!("Token ID {} | ", nft.token_id));
                                        }
                                        let _ = tx_clone.send(result);
                                    }
                                    Err(e) => {
                                        let _ = tx_clone.send(format!("NFT_ERROR:{}", e));
                                    }
                                }
                            });
                        } else {
                            log_output(&txt_output, "✗ No ETH wallet loaded for NFT balance check\n");
                        }
                    } else {
                        log_output(&txt_output, "✗ NFT balance checking only available for Ethereum\n");
                    }
                }

                "SEND_NFT" => {
                    let contract_addr = inp_nft_contract.value();
                    let to_addr = inp_address.value();
                    let token_id: u64 = match inp_nft_id.value().parse() {
                        Ok(v) => v,
                        Err(_) => {
                            log_output(&txt_output, "✗ Invalid NFT token ID\n");
                            continue;
                        }
                    };

                    if contract_addr.is_empty() {
                        log_output(&txt_output, "✗ Please enter NFT contract address\n");
                        continue;
                    }

                    frame_status_rc.borrow_mut().set_label("📤 Sending NFT...");
                    app::redraw();

                    let net = *current_network.borrow();
                    if net == NetworkType::Ethereum {
                        if let Some(wallet) = &current_eth_wallet {
                            let wallet_clone = wallet.clone();
                            let contract_addr_clone = contract_addr.clone();
                            let to_addr_clone = to_addr.clone();
                            let tx_clone = tx.clone();
                            tokio::spawn(async move {
                                match wallet_clone.transfer_nft(&contract_addr_clone, &to_addr_clone, token_id).await {
                                    Ok(tx_hash) => {
                                        let _ = tx_clone.send(format!("NFT_SEND_SUCCESS:{}:{}:{}", tx_hash, token_id, to_addr_clone));
                                    }
                                    Err(e) => {
                                        let _ = tx_clone.send(format!("SEND_ERROR:{}", e));
                                    }
                                }
                            });
                        } else {
                            log_output(&txt_output, "✗ No ETH wallet loaded for NFT transfer\n");
                        }
                    } else {
                        log_output(&txt_output, "✗ NFT transfers only available for Ethereum\n");
                    }
                }

                "DEBUG_BALANCE" => {
                    frame_status_rc.borrow_mut().set_label("🔍 Running detailed balance debug...");
                    app::redraw();

                    let tx_clone = tx.clone();
                    tokio::spawn(async move {
                        // Test the specific address the user mentioned
                        let test_address = "0x3e528ea244818bb9278ebf33c736cdae8d761b09";

                        eprintln!("🎯 DEBUG: Testing user's specific address: {}", test_address);
                        eprintln!("==================================================");

                        match EthWallet::get_balance(test_address).await {
                            Ok(balance) => {
                                let success_msg = format!("DEBUG_SUCCESS:✅ Address {} has balance: {}\n🔍 Check console output for detailed debug logs", test_address, balance);
                                let _ = tx_clone.send(success_msg);
                            }
                            Err(e) => {
                                let error_msg = format!("DEBUG_ERROR:❌ Failed to check balance for {}: {}\n🔍 Check console output for detailed debug logs", test_address, e);
                                let _ = tx_clone.send(error_msg);
                            }
                        }
                    });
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

                msg if msg.starts_with("BALANCE_SUCCESS_POLYGON:") => {
                    let bal = &msg["BALANCE_SUCCESS_POLYGON:".len()..];
                    frame_status_rc.borrow_mut().set_label(
                        &format!("✓ MATIC Balance: {}\nNetwork: Amoy", bal),
                    );
                    log_output(&txt_output, &format!("✓ MATIC Balance: {}\n", bal));
                }

                msg if msg.starts_with("BALANCE_SUCCESS_AVALANCHE:") => {
                    let bal = &msg["BALANCE_SUCCESS_AVALANCHE:".len()..];
                    frame_status_rc.borrow_mut().set_label(
                        &format!("✓ AVAX Balance: {}\nNetwork: Fuji", bal),
                    );
                    log_output(&txt_output, &format!("✓ AVAX Balance: {}\n", bal));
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

                msg if msg.starts_with("SEND_SUCCESS_POLYGON:") => {
                    let parts: Vec<&str> = msg["SEND_SUCCESS_POLYGON:".len()..].split(':').collect();
                    if parts.len() == 2 {
                        let tx = parts[0];
                        let amount: f64 = parts[1].parse().unwrap_or(0.0);
                        frame_status_rc.borrow_mut().set_label(
                            &format!("✓ MATIC Sent!\nTxHash: {}", tx),
                        );
                        log_output(&txt_output, &format!("✓ Sent {} MATIC to {}\nTxHash: {}\n", amount, inp_address.value(), tx));
                    }
                }

                msg if msg.starts_with("SEND_SUCCESS_AVALANCHE:") => {
                    let parts: Vec<&str> = msg["SEND_SUCCESS_AVALANCHE:".len()..].split(':').collect();
                    if parts.len() == 2 {
                        let tx = parts[0];
                        let amount: f64 = parts[1].parse().unwrap_or(0.0);
                        frame_status_rc.borrow_mut().set_label(
                            &format!("✓ AVAX Sent!\nTxHash: {}", tx),
                        );
                        log_output(&txt_output, &format!("✓ Sent {} AVAX to {}\nTxHash: {}\n", amount, inp_address.value(), tx));
                    }
                }

                msg if msg.starts_with("SEND_ERROR:") => {
                    let err = &msg["SEND_ERROR:".len()..];
                    frame_status_rc.borrow_mut().set_label("✗ Send failed");
                    log_output(&txt_output, &format!("✗ Send Error: {}\n", err));
                }

                msg if msg.starts_with("TOKEN_BALANCES:") => {
                    let balances = &msg["TOKEN_BALANCES:".len()..];
                    frame_status_rc.borrow_mut().set_label("✅ Token balances retrieved");
                    log_output(&txt_output, &format!("📊 Token Balances: {}\n", balances));
                }

                msg if msg.starts_with("TOKEN_ERROR:") => {
                    let err = &msg["TOKEN_ERROR:".len()..];
                    frame_status_rc.borrow_mut().set_label("✗ Token balance check failed");
                    log_output(&txt_output, &format!("✗ Token Error: {}\n", err));
                }

                msg if msg.starts_with("TOKEN_SEND_SUCCESS:") => {
                    let parts: Vec<&str> = msg["TOKEN_SEND_SUCCESS:".len()..].split(':').collect();
                    if parts.len() == 3 {
                        let tx_hash = parts[0];
                        let amount = parts[1];
                        let recipient = parts[2];
                        frame_status_rc.borrow_mut().set_label("✅ Token sent successfully!");
                        log_output(&txt_output, &format!("✅ Sent {} tokens to {}\nTxHash: {}\n", amount, recipient, tx_hash));
                    }
                }

                msg if msg.starts_with("NFT_BALANCES:") => {
                    let balances = &msg["NFT_BALANCES:".len()..];
                    frame_status_rc.borrow_mut().set_label("✅ NFT balance retrieved");
                    log_output(&txt_output, &format!("🎨 Owned NFTs: {}\n", balances));
                }

                msg if msg.starts_with("NFT_ERROR:") => {
                    let err = &msg["NFT_ERROR:".len()..];
                    frame_status_rc.borrow_mut().set_label("✗ NFT balance check failed");
                    log_output(&txt_output, &format!("✗ NFT Error: {}\n", err));
                }

                msg if msg.starts_with("NFT_SEND_SUCCESS:") => {
                    let parts: Vec<&str> = msg["NFT_SEND_SUCCESS:".len()..].split(':').collect();
                    if parts.len() == 3 {
                        let tx_hash = parts[0];
                        let token_id = parts[1];
                        let recipient = parts[2];
                        frame_status_rc.borrow_mut().set_label("✅ NFT sent successfully!");
                        log_output(&txt_output, &format!("✅ Sent NFT #{} to {}\nTxHash: {}\n", token_id, recipient, tx_hash));
                    }
                }

                msg if msg.starts_with("DEBUG_SUCCESS:") => {
                    let result = &msg["DEBUG_SUCCESS:".len()..];
                    frame_status_rc.borrow_mut().set_label("✅ Debug completed - check console!");
                    log_output(&txt_output, &format!("🔍 Debug Result:\n{}\n", result));
                }

                msg if msg.starts_with("DEBUG_ERROR:") => {
                    let error = &msg["DEBUG_ERROR:".len()..];
                    frame_status_rc.borrow_mut().set_label("❌ Debug failed - check console!");
                    log_output(&txt_output, &format!("🔍 Debug Error:\n{}\n", error));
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
    btn.set_frame(FrameType::RoundedBox);
    btn.set_label_size(12);
}

fn style_input(inp: &mut Input) {
    inp.set_color(SURFACE_COLOR);
    inp.set_text_color(TEXT_COLOR);
    inp.set_frame(FrameType::BorderBox);
    inp.set_text_size(11);
}

fn log_output(txt: &TextEditor, msg: &str) {
    // Print to terminal/console
    print!("{}", msg);
    io::stdout().flush().unwrap();

    // Update GUI text editor
    if let Some(mut buf) = txt.buffer() {
        let mut s = buf.text();
        s.push_str(msg);
        buf.set_text(&s);
    }
}
