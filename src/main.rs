mod api;
mod bot;
mod constants;
mod db;
mod eventbus;
mod gui;
mod logger;
mod responses;
mod types;
mod utils;
mod websocket;

use gpui::*;
use std::sync::Arc;
use std::time::Duration;
use tokio::time::sleep;

use bot::TwitchBot;
use constants::{CLIENT_ID, IS_DEV, OAUTH_TOKEN, USER_ID};
use db::commands::get_commands;
use gui::{AppState, MainWindow};
use logger::init_logger;
use websocket::start_web_socket_client;

fn main() {
    dotenvy::dotenv().ok();

    if let Err(error) = db::init_database() {
        eprintln!("Could not set up database: {error}");
        std::process::exit(1);
    }
    init_logger();

    let runtime = Arc::new(tokio::runtime::Runtime::new().unwrap());

    // Initialize Twitch bot.
    let bot = {
        let _guard = runtime.enter();
        TwitchBot::new(OAUTH_TOKEN.clone(), CLIENT_ID.clone(), USER_ID.clone())
    };

    // Load existing commands.
    match get_commands() {
        Ok(commands) => {
            for command in commands {
                log::debug!("Loading existing command {:?}", command.name());
                bot.add_command(command);
            }
        }
        Err(e) => log::error!("{:?}", e),
    }

    // Start background services.
    let bot_clone = Arc::clone(&bot);
    runtime.spawn(async move {
        // Start Axum API.
        let app = api::create_router(Arc::clone(&bot_clone));

        // Has to be a 16-bit number so anything from 0 to 65535 and 0 to 1023 is usually root only
        // In this project we use 42069 by default for Release build and 42067 for development build
        let addr = if IS_DEV {
            "0.0.0.0:42067"
        } else {
            "0.0.0.0:42069"
        };
        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .expect("Could not bind API listener");

        tokio::spawn(async move {
            if let Err(error) = axum::serve(listener, app).await {
                log::error!("Axum server failed: {error}");
            }
        });

        // Start Twitch WebSocket.
        loop {
            if let Err(error) = start_web_socket_client(Arc::clone(&bot_clone)).await {
                log::error!("WebSocket error: {error}");
            }
            log::info!("Reconnecting in 5 seconds...");
            sleep(Duration::from_secs(5)).await;
        }
    });

    // Start GPUI.
    let bot = Arc::clone(&bot);
    gpui_platform::application().run(move |cx| {
        // Create GPUI-managed application state.
        let state = cx.new(|_| AppState::new(Arc::clone(&bot)));

        // Open main window.
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Point {
                        x: Pixels::from(0.0),
                        y: Pixels::from(0.0),
                    },
                    size: Size {
                        width: Pixels::from(1600.0),
                        height: Pixels::from(900.0),
                    },
                })),
                titlebar: Some(TitlebarOptions {
                    title: Some("T.I.T.T.Y".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |_, cx| cx.new(|_| MainWindow::new(state.clone())),
        )
        .detach_and_log_err(cx);
    });
}
