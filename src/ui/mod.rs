mod assets;
mod components;
mod runtime;
mod sections;
mod theme;
mod title_bar;

use std::sync::mpsc::Sender;

use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::window_border;

use crate::commands::AppCommand;
use crate::rpc::RpcState;
use assets::APP_FONT_FAMILY;
use components::{card, separator};
use theme::{BACKGROUND, TEXT};
use title_bar::{backdrop, title_bar};

pub use runtime::run_ui;

#[derive(Debug)]
pub enum UiCommand {
    ShowWindow,
    HideWindow,
    UpdateFailed { reason: String },
    UpdateAvailable { version: String },
    Quit,
}

pub(crate) struct AppUi {
    is_autolaunch: bool,
    autolaunch_loading: bool,
    run_in_background: bool,
    update_version: Option<SharedString>,
    update_loading: bool,
    update_failed: bool,
    rpc_state: RpcState,
    out_tx: Sender<AppCommand>,
}

impl Render for AppUi {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div()
            .flex()
            .flex_col()
            .relative()
            .size_full()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .font_family(APP_FONT_FAMILY)
            .text_sm()
            .child(backdrop())
            .child(title_bar(cx))
            .child(
                div()
                    .id("scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(self.render_content(cx)),
            );

        // Resize edges for Linux, where the app draws its own frame
        window_border().child(root)
    }
}

impl AppUi {
    fn render_content(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .max_w(px(560.0))
            .mx_auto()
            .px_4()
            .pt_2()
            .pb_4()
            .when(self.run_in_background, |this| {
                this.child(self.render_tray_hint())
            })
            .child(self.render_status_card(cx))
            .child(
                card()
                    .child(self.render_autolaunch_row(cx))
                    .child(separator())
                    .child(self.render_background_row(cx))
                    .child(separator())
                    .child(self.render_update_row(cx))
                    .child(separator())
                    .child(self.render_github_row(cx)),
            )
    }
}
