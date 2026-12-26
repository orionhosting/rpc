use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::{Icon, IconName, TitleBar, h_flex};

use super::assets::{APP_BACKDROP_FILE_NAME, APP_TITLE_ICON_FILE_NAME};
use super::{AppUi, UiCommand};
use crate::commands::AppCommand;
use crate::config::APP_NAME;

/// The background backdrop.
pub(super) fn backdrop() -> impl IntoElement {
    img(APP_BACKDROP_FILE_NAME)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .object_fit(ObjectFit::Cover)
}

/// The app title bar.
pub(super) fn title_bar(cx: &mut Context<AppUi>) -> impl IntoElement {
    let minimize = window_button(
        "minimize",
        IconName::WindowMinimize,
        WindowControlArea::Min,
        rgba(0xffffff14),
    )
    .when(cfg!(target_os = "linux"), |this| {
        this.on_click(|_, window, _| window.minimize_window())
    });

    // On Windows the system handles the click, and asks `on_window_should_close`
    let close = window_button(
        "close",
        IconName::WindowClose,
        WindowControlArea::Close,
        rgb(0xc42b1c),
    )
    .when(cfg!(target_os = "linux"), |this| {
        this.on_click(cx.listener(|this: &mut AppUi, _, _, _| {
            let _ = this
                .out_tx
                .send(AppCommand::UiCommand(UiCommand::HideWindow));
        }))
    });

    TitleBar::new()
        .window_controls(false)
        .bg(rgba(0x00000000))
        .border_0()
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(img(APP_TITLE_ICON_FILE_NAME).w(px(20.)).h(px(20.)))
                .child(APP_NAME),
        )
        .child(h_flex().h_full().child(minimize).child(close))
}

fn window_button(
    id: &'static str,
    icon: IconName,
    area: WindowControlArea,
    hover: Rgba,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(44.0))
        .h_full()
        .occlude()
        .window_control_area(area)
        // Linux only: on Windows, handling the press stops the system button click
        .when(cfg!(target_os = "linux"), |this| {
            this.on_mouse_down(MouseButton::Left, |_, window, cx| {
                // Not a window drag
                window.prevent_default();
                cx.stop_propagation();
            })
        })
        .hover(move |style| style.bg(hover))
        .child(Icon::new(icon))
}
