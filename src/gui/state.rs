use std::sync::Arc;

use gpui::*;

use crate::bot::TwitchBot;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Commands,
    Settings,
}

impl Page {
    pub fn id(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::Commands => "commands",
            Page::Settings => "settings",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::Commands => "Commands",
            Page::Settings => "Settings",
        }
    }
}

pub struct AppState {
    pub bot: Arc<TwitchBot>,
    pub current_page: Page,
}

impl AppState {
    pub fn new(bot: Arc<TwitchBot>) -> Self {
        Self {
            bot,
            current_page: Page::Home,
        }
    }
}

pub type SharedAppState = Entity<AppState>;
