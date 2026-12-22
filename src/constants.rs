use dirs::config_local_dir;
use std::fs::create_dir_all;
use std::path::PathBuf;
use std::sync::LazyLock;

pub static STREAMER_USERNAME: LazyLock<String> =
    LazyLock::new(|| std::env::var("STREAMER_USERNAME").unwrap_or_default());
pub static STREAMER_NAME: LazyLock<String> =
    LazyLock::new(|| std::env::var("STREAMER_NAME").unwrap_or_default());
pub static USER_ID: LazyLock<String> =
    LazyLock::new(|| std::env::var("USER_ID").unwrap_or_default());
pub static OAUTH_TOKEN: LazyLock<String> =
    LazyLock::new(|| std::env::var("ACCESS_TOKEN").unwrap_or_default());
pub static CLIENT_ID: LazyLock<String> =
    LazyLock::new(|| std::env::var("CLIENT_ID").unwrap_or_default());

pub const IS_DEV: bool = cfg!(debug_assertions);
pub const API_BASE_URL: &str = "https://api.twitch.tv/helix";
pub const EVENTSUB_WEBSOCKET_URL: &str = "wss://eventsub.wss.twitch.tv/ws";
pub static DATA_PATH: LazyLock<String> = LazyLock::new(|| {
    std::env::var("DATA_PATH").unwrap_or_else(|_| {
        let data_dir = config_local_dir().unwrap();
        let mut path = PathBuf::from(data_dir);
        if IS_DEV {
            path.push("titty-dev");
        } else {
            path.push("titty");
        }
        if !path.exists() {
            create_dir_all(&path).unwrap();
        }
        path.into_string().unwrap()
    })
});
pub static DATABASE_FILEPATH: LazyLock<String> = LazyLock::new(|| {
    let mut path = PathBuf::from(DATA_PATH.clone());
    path.push("twitch_database.db");
    path.into_string().unwrap()
});
