use gpui::*;

use super::commands::Commands;
use super::home::Home;
use super::settings::Settings;
use super::sidebar::Sidebar;
use super::state::{Page, SharedAppState};

pub struct MainWindow {
    state: SharedAppState,
}

impl MainWindow {
    pub fn new(state: SharedAppState) -> Self {
        Self { state }
    }
}

impl Render for MainWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current_page = self.state.read(cx).current_page;

        div()
            .flex()
            .flex_row()
            .size_full()
            .bg(rgb(0x181818))
            .child(Sidebar {
                state: self.state.clone(),
            })
            .child(div().w(px(1.0)).h_full().bg(rgb(0xffffff)))
            .child(match current_page {
                Page::Home => Home {
                    state: self.state.clone(),
                }
                .into_any_element(),

                Page::Commands => Commands {
                    state: self.state.clone(),
                }
                .into_any_element(),

                Page::Settings => Settings {
                    state: self.state.clone(),
                }
                .into_any_element(),
            })
    }
}
