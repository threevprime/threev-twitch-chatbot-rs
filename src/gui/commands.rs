use gpui::*;

use super::state::SharedAppState;

#[derive(IntoElement)]
pub struct Commands {
    pub state: SharedAppState,
}

impl RenderOnce for Commands {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x181818))
            .text_color(rgb(0xffffff))
            .p_4()
            .child("Commands")
    }
}
