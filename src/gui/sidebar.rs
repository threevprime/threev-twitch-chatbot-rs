use gpui::*;

use super::state::{Page, SharedAppState};

#[derive(IntoElement)]
struct SidebarButton {
    page: Page,
    active: bool,
    on_click: Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>,
}

impl RenderOnce for SidebarButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (bg, hover_bg) = if self.active {
            (rgb(0x3b82f6), rgb(0x2563eb))
        } else {
            (rgb(0x202020), rgb(0x333333))
        };

        let div_id = self.page.id();

        div()
            .id(format!("{div_id}-btn"))
            .w_full()
            .px_4()
            .py_3()
            .bg(bg)
            .text_color(rgb(0xffffff))
            .cursor_pointer()
            .hover(move |style| style.bg(hover_bg))
            .on_click(self.on_click)
            .child(self.page.label())
    }
}

#[derive(IntoElement)]
pub struct Sidebar {
    pub state: SharedAppState,
}

impl RenderOnce for Sidebar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current = self.state.read(cx).current_page;

        let nav = |page: Page| {
            let state = self.state.clone();
            SidebarButton {
                page,
                active: current == page,
                on_click: Box::new(move |_, _, cx| {
                    state.update(cx, |s, cx| {
                        s.current_page = page;
                        cx.notify();
                    });
                }),
            }
        };

        div()
            .w(px(220.0))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(0x202020))
            .child(nav(Page::Home))
            .child(nav(Page::Commands))
            .child(nav(Page::Settings))
    }
}
