use chrono::{DateTime, Local};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub enum EventType {
    Message(MessageEvent),
    Raid(RaidEvent),
    Follow(FollowEvent),
}

#[derive(Clone, Debug, Serialize)]
pub struct MessageEvent {
    pub user_id: String,
    pub username: String,
    pub content: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct RaidEvent {
    pub user_id: String,
    pub username: String,
    pub viewers: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct FollowEvent {
    pub user_id: String,
    pub username: String,
    pub followed_at: DateTime<Local>,
}
