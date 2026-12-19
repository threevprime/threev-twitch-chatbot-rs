use gpui::*;

use super::state::SharedAppState;

#[derive(IntoElement)]
pub struct Settings {
    pub state: SharedAppState,
}

impl RenderOnce for Settings {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x181818))
            .text_color(rgb(0xffffff))
            .p_4()
            .child("Settings")
    }
}
