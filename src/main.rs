use anyhow::Result;
use fltk::{
    app,
    button::Button,
    enums::{Color, Font, FrameType},
    frame::Frame,
    input::Input,
    prelude::*,
    text::TextEditor,
    window::Window,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

mod wallet_lib;
use wallet_lib::Wallet;

const TITLE: &str = "💰 Ethereum Sepolia Wallet";
const PRIMARY_COLOR: Color = Color::from_rgb(79, 172, 254);
const DARK_COLOR: Color = Color::from_rgb(25, 39, 65);

#[tokio::main]
async fn main() -> Result<()> {
    let app = app::App::default();
    let mut wind = Window::default()
        .with_size(900, 750)
        .with_label(TITLE)
        .with_pos(100, 100);

    wind.set_color(DARK_COLOR);

    // Header
    let mut header = Frame::default()
        .with_size(900, 80)
        .with_pos(0, 0)
        .with_label("Ethereum Sepolia Wallet");
    header.set_color(PRIMARY_COLOR);
    header.set_label_color(Color::White);
    header.set_label_font(Font::HelveticaBold);
    header.set_label_size(24);
    header.set_frame(FrameType::FlatBox);

    // Button Panel
    let mut btn_create = Button::default()
        .with_size(160, 45)
        .with_pos(30, 110)
        .with_label("📁 Create Wallet");
    setup_button(&mut btn_create);

    let mut btn_import = Button::default()
        .with_size(160, 45)
        .with_pos(220, 110)
        .with_label("📥 Import Address");
    setup_button(&mut btn_import);

    let mut btn_balance = Button::default()
        .with_size(160, 45)
        .with_pos(410, 110)
        .with_label("💹 Check Balance");
    setup_button(&mut btn_balance);

    let mut btn_send = Button::default()
        .with_size(160, 45)
        .with_pos(600, 110)
        .with_label("📤 Send Money");
    setup_button(&mut btn_send);

    // Address Display
    let mut frame_address = Frame::default()
        .with_size(840, 60)
        .with_pos(30, 175)
        .with_label("Wallet Address: None");
    frame_address.set_color(Color::from_rgb(40, 50, 80));
    frame_address.set_label_color(Color::White);
    frame_address.set_frame(FrameType::FlatBox);
    frame_address.set_label_font(Font::Courier);
    frame_address.set_label_size(11);

    // Status Display
    let mut frame_status = Frame::default()
        .with_size(840, 80)
        .with_pos(30, 250)
        .with_label("Status: Ready\n\nTips: Use Sepolia faucet to get test ETH");
    frame_status.set_color(Color::from_rgb(50, 70, 100));
    frame_status.set_label_color(Color::White);
    frame_status.set_frame(FrameType::FlatBox);
    frame_status.set_label_size(12);

    // Input Fields
    let mut inp_address = Input::default()
        .with_size(400, 35)
        .with_pos(30, 360)
        .with_label("Send To:");
    setup_input(&mut inp_address);
    inp_address.set_value("0x...");

    let mut inp_amount = Input::default()
        .with_size(400, 35)
        .with_pos(470, 360)
        .with_label("Amount:");
    setup_input(&mut inp_amount);
    inp_amount.set_value("0.01");

    // Output Display
    let mut txt_output = TextEditor::default().with_size(840, 250).with_pos(30, 420);
    txt_output.set_color(Color::from_rgb(30, 30, 40));
    txt_output.set_text_color(Color::from_rgb(100, 200, 100));
    txt_output.set_buffer(fltk::text::TextBuffer::default());

    // Footer
    let mut footer = Frame::default()
        .with_size(900, 30)
        .with_pos(0, 720)
        .with_label("Sepolia Testnet | Use faucet: sepoliafaucet.com");
    footer.set_color(PRIMARY_COLOR);
    footer.set_label_color(Color::White);
    footer.set_label_size(11);
    footer.set_frame(FrameType::FlatBox);

    wind.end();
    wind.show();

    let (tx, rx) = app::channel::<String>();

    btn_create.emit(tx.clone(), "CREATE".to_string());
    btn_import.emit(tx.clone(), "IMPORT".to_string());
    btn_balance.emit(tx.clone(), "BALANCE".to_string());
    btn_send.emit(tx, "SEND".to_string());

    let mut current_wallet: Option<Wallet> = None;
    let mut imported_address: Option<String> = None;
    let processing = Arc::new(AtomicBool::new(false));

    while app.wait() {
        if let Some(msg) = rx.recv() {
            if processing.load(Ordering::Relaxed) {
                continue;
            }

            match msg.as_str() {
                "CREATE" => {
                    processing.store(true, Ordering::Relaxed);
                    match Wallet::create_new() {
                        Ok(wallet) => {
                            let addr = wallet.address.clone();
                            current_wallet = Some(wallet);
                            frame_address.set_label(&format!("Wallet Address: {}", addr));
                            frame_status.set_label(&format!(
                                "✓ Wallet Created\n\nCopy address and use:\nsepoliafaucet.com"
                            ));
                            imported_address = None;

                            btn_send.activate();   // ✅ ENABLE SEND BUTTON
                            
                            log_output(&txt_output, &format!("✓ New wallet created: {}\n", addr));
                        }
                        Err(e) => {
                            log_output(&txt_output, &format!("✗ Error creating wallet: {}\n", e));
                        }
                    }
                    processing.store(false, Ordering::Relaxed);
                }
                "IMPORT" => {
                    let addr = inp_address.value();
                    if wallet_lib::validate_address(&addr) {
                        imported_address = Some(addr.clone());
                        current_wallet = None;
                        frame_address.set_label(&format!("Imported Address: {}", addr));
                        frame_status.set_label( "Status: Ready\n\n⚠ Sending disabled until raw transaction signing is implemented");
                        log_output(&txt_output, &format!("✓ Address imported: {}\n", addr));
                    } else {
                        log_output(&txt_output, "✗ Invalid address format. Use: 0x...\n");
                    }
                }
                "BALANCE" => {
                    processing.store(true, Ordering::Relaxed);
                    frame_status.set_label("💹 Fetching balance...");
                    app::redraw();

                    let addr = if let Some(w) = &current_wallet {
                        w.address.clone()
                    } else if let Some(a) = &imported_address {
                        a.clone()
                    } else {
                        log_output(&txt_output, "✗ No wallet selected\n");
                        processing.store(false, Ordering::Relaxed);
                        continue;
                    };

                    match Wallet::get_balance(&addr).await {
                        Ok(balance) => {
                            frame_status.set_label(&format!(
                                "✓ Balance: {}\n\nNetwork: Sepolia Testnet",
                                balance
                            ));
                            log_output(&txt_output, &format!("✓ Balance: {}\n", balance));
                        }
                        Err(e) => {
                            frame_status.set_label("✗ Failed to fetch balance");
                            log_output(&txt_output, &format!("✗ Error: {}\n", e));
                        }
                    }
                    processing.store(false, Ordering::Relaxed);
                }
                "SEND" => {
                    if current_wallet.is_none() {
                        log_output(
                            &txt_output,
                            "✗ Error: Only created wallets can send. Create a wallet first!\n",
                        );
                        continue;
                    }

                    let to_addr = inp_address.value();

                    if !wallet_lib::validate_address(&to_addr) {
                        log_output(&txt_output, "✗ Invalid recipient address format\n");
                        continue;
                    }

                    let amount_str = inp_amount.value();

                    let amount: f64 = match amount_str.parse() {
                        Ok(v) => v,
                        Err(_) => {
                            log_output(&txt_output, "✗ Invalid amount format\n");
                            continue;
                        }
                    };

                    processing.store(true, Ordering::Relaxed);
                    frame_status.set_label("📤 Sending transaction...");
                    app::redraw();

                    if let Some(wallet) = &current_wallet {
                        match wallet.send_transaction(&to_addr, amount).await {
                            Ok(tx_hash) => {
                                frame_status.set_label(&format!(
                    "✓ Transaction Sent!\n\nHash: {}\n\nCheck on: sepolia.etherscan.io",
                    &tx_hash[..std::cmp::min(20, tx_hash.len())]
                ));

                                log_output(
                                    &txt_output,
                                    &format!(
                                        "✓ Sent {} SEP to {}\n✓ TX: {}\n",
                                        amount_str, to_addr, tx_hash
                                    ),
                                );
                            }
                            Err(e) => {
                                frame_status.set_label(&format!("✗ Send Failed\n\n{}", e));
                                log_output(&txt_output, &format!("✗ Send Error: {}\n", e));
                            }
                        }
                    }

                    processing.store(false, Ordering::Relaxed);
                }
                _ => {}
            }
        }
    }

    Ok(())
}

fn setup_button(btn: &mut Button) {
    btn.set_color(PRIMARY_COLOR);
    btn.set_label_color(Color::White);
    btn.set_label_font(Font::HelveticaBold);
    btn.set_label_size(12);
    btn.set_frame(FrameType::FlatBox);
}

fn setup_input(inp: &mut Input) {
    inp.set_color(Color::from_rgb(40, 50, 80));
    inp.set_text_color(Color::White);
    inp.set_frame(FrameType::FlatBox);
}

fn log_output(txt: &TextEditor, msg: &str) {
    if let Some(mut buf) = txt.buffer() {
        let mut content = buf.text();
        content.push_str(msg);
        if content.lines().count() > 100 {
            content = content.lines().skip(10).collect::<Vec<_>>().join("\n");
        }
        buf.set_text(&content);
    }
}
