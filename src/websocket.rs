use serde_json::json;

use chrono::{DateTime, Local};
use log::{debug, error, info};
use std::error::Error;
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use serde_json::Value;
use tokio::time::timeout;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

use crate::bot::TwitchBot;
use crate::constants::EVENTSUB_WEBSOCKET_URL;
use crate::eventbus;
use crate::db::commands::{create_command, remove_command};
use crate::responses::automatic::{handle_dad_jokes, handle_follows, handle_raids};
use crate::responses::commands::shipping_users;
use crate::responses::redeems::handle_redeems;
use crate::types::Command;
use crate::utils::parse_json_data;

async fn handle_registering_event_sub_listeners(bot: &TwitchBot, websocket_session_id: &str) {
    let user_id = bot.user_id();

    bot.register_event_sub_listener(
        websocket_session_id,
        "channel.chat.message",
        "1",
        json!({
            "broadcaster_user_id": user_id,
            "user_id": user_id,
        }),
    )
    .await;
    bot.register_event_sub_listener(
        websocket_session_id,
        "channel.channel_points_custom_reward_redemption.add",
        "1",
        json!({
            "broadcaster_user_id": user_id,
        }),
    )
    .await;
    bot.register_event_sub_listener(
        websocket_session_id,
        "channel.raid",
        "1",
        json!({
            "to_broadcaster_user_id": user_id,
        }),
    )
    .await;
    bot.register_event_sub_listener(
        websocket_session_id,
        "channel.follow",
        "2",
        json!({
            "broadcaster_user_id": user_id,
            "moderator_user_id": user_id
        }),
    )
    .await;
}

async fn handle_command(bot: Arc<TwitchBot>, _user_id: String, username: String, message: String) {
    let mut contents = message.split_whitespace();
    let Some(command_name) = contents.next() else {
        return;
    };
    let command_name = command_name.trim_start_matches("!");

    if let Some(command) = bot.get_command(&command_name) {
        bot.send_chat_message(&command.response()).await;
        return;
    };

    match command_name {
        "cmd" => {
            let Some(subcmd) = contents.next() else {
                return;
            };
            match subcmd {
                "add" => {
                    let Some(cmd_name) = contents.next() else {
                        return;
                    };
                    let response = contents.collect::<Vec<&str>>().join(" ");
                    if create_command(&cmd_name, None, &response).is_ok() {
                        info!("Added command {cmd_name} - Response: {response}");
                        bot.send_chat_message(&format!("{cmd_name} added")).await;
                        bot.add_command(Command::new(cmd_name.to_string(), None, response));
                    }
                }
                "remove" => {
                    let Some(cmd_name) = contents.next() else {
                        return;
                    };
                    if let Ok(true) = remove_command(&cmd_name) {
                        info!("Removed command {cmd_name}");
                        bot.send_chat_message(&format!("{cmd_name} removed")).await;
                        bot.remove_command(&cmd_name);
                    }
                }
                _ => (),
            }
        }
        // realistically this shouldnt be hardcoded
        // but for now we dont have advanaced response
        // parsing so we keep as is
        "ship" => {
            let other = contents.next().unwrap_or(&username);
            shipping_users(&bot, &username, other).await;
        }
        _ => (),
    }
}

async fn handle_notification(bot: Arc<TwitchBot>, data: Value) {
    let event = &data["payload"]["event"];

    match data["metadata"]["subscription_type"]
        .as_str()
        .unwrap_or_default()
    {
        "channel.chat.message" => {
            let user_id: String = parse_json_data(&event["chatter_user_id"]);
            let username: String = parse_json_data(&event["chatter_user_login"]);
            let message: String = parse_json_data(&event["message"]["text"]);
            debug!("{username}({user_id}): {message}");

            bot.eventbus()
                .send(eventbus::EventType::Message(eventbus::MessageEvent {
                    user_id: user_id.clone(),
                    username: username.clone(),
                    content: message.clone(),
                }));

            if message.starts_with("!") {
                handle_command(bot, user_id, username, message).await;
            } else {
                handle_dad_jokes(&bot, &username, &message).await;
            }
        }
        "channel.channel_points_custom_reward_redemption.add" => {
            let redeem_name: String = parse_json_data(&event["reward"]["title"]);
            let user: String = parse_json_data(&event["user_login"]);
            let user_id: String = parse_json_data(&event["user_id"]);
            debug!("{user}({user_id}) redeemed {redeem_name}");

            handle_redeems(&bot, &redeem_name, &user, &user_id).await;
        }
        "channel.raid" => {
            let user_id: String = parse_json_data(&event["from_broadcaster_user_id"]);
            let username: String = parse_json_data(&event["from_broadcaster_user_name"]);
            let viewer_count: u32 = parse_json_data(&event["viewers"]);
            debug!("{username}({user_id}) raided");

            bot.eventbus()
                .send(eventbus::EventType::Raid(eventbus::RaidEvent {
                    user_id: user_id.clone(),
                    username: username.clone(),
                    viewers: viewer_count,
                }));

            handle_raids(&bot, &username, &user_id).await;
        }
        "channel.follow" => {
            let user_id: String = parse_json_data(&event["user_id"]);
            let username: String = parse_json_data(&event["user_login"]);
            let followed_at: DateTime<Local> = parse_json_data::<String>(&event["followed_at"])
                .parse()
                .unwrap_or(Local::now());
            debug!("{username}({user_id}) followed");

            bot.eventbus()
                .send(eventbus::EventType::Follow(eventbus::FollowEvent {
                    user_id: user_id.clone(),
                    username: username.clone(),
                    followed_at: followed_at.clone(),
                }));

            handle_follows(&bot, &username).await;
        }
        _ => {}
    }
}

pub async fn start_web_socket_client(bot: Arc<TwitchBot>) -> Result<(), Box<dyn Error>> {
    let (mut web_socket_client, _) = connect_async(EVENTSUB_WEBSOCKET_URL).await?;
    info!("WebSocket connection opened to {EVENTSUB_WEBSOCKET_URL}");

    // Only register listeners on a fresh session. After a session_reconnect
    // Twitch moves the existing subscriptions over to the new connection.
    let mut is_reconnect = false;
    let mut keepalive = Duration::from_secs(30);

    loop {
        let message = match timeout(keepalive, web_socket_client.next()).await {
            Err(_) => return Err("no message from Twitch within the keepalive window".into()),
            Ok(None) => return Err("connection closed".into()),
            Ok(Some(message)) => message?,
        };

        let text = match message {
            Message::Text(text) => text,
            Message::Close(frame) => return Err(format!("closed by Twitch: {frame:?}").into()),
            _ => continue,
        };

        let data: Value = serde_json::from_str(text.as_str())?;
        let session = &data["payload"]["session"];

        match data["metadata"]["message_type"]
            .as_str()
            .unwrap_or_default()
        {
            "session_welcome" => {
                let seconds = session["keepalive_timeout_seconds"].as_u64().unwrap_or(10);
                keepalive = Duration::from_secs(seconds + 5);

                if !is_reconnect {
                    let websocket_session_id = session["id"].as_str().unwrap_or_default();
                    handle_registering_event_sub_listeners(&bot, websocket_session_id).await;
                }
            }
            "session_reconnect" => {
                let reconnect_url = session["reconnect_url"]
                    .as_str()
                    .ok_or("session_reconnect without a reconnect_url")?;
                info!("Twitch asked us to reconnect, moving to the new connection");
                (web_socket_client, _) = connect_async(reconnect_url).await?;
                is_reconnect = true;
            }
            "notification" => {
                tokio::spawn(handle_notification(bot.clone(), data));
            }
            "revocation" => {
                error!("Subscription revoked: {}", data["payload"]["subscription"]);
            }
            _ => {}
        }
    }
}
