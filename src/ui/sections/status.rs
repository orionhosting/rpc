use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::h_flex;

use crate::commands::AppCommand;
use crate::rpc::{RpcCommand, RpcState};
use crate::ui::AppUi;
use crate::ui::components::{button, card, labels, row};

impl AppUi {
    pub(in crate::ui) fn render_status_card(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let (_color, title, detail) = match self.rpc_state {
            RpcState::Connected => (0x34d399, "Connected", "The RPC is enabled"),
            RpcState::Disconnected => (0xfbbf24, "Waiting for Discord", "Open Discord to connect"),
            RpcState::Stopped => (0x6b7280, "Stopped", "The RPC is disabled"),
        };
        let stopped = self.rpc_state == RpcState::Stopped;

        card().child(row(
            labels(
                h_flex().gap_2().items_center().child(title),
                // .child(div().size(px(10.0)).rounded_full().bg(rgb(color))),
                detail,
            ),
            h_flex()
                .gap_2()
                .child(
                    button(
                        "rpc-restart",
                        if stopped { "Start" } else { "Restart" },
                        stopped,
                    )
                    .on_click(cx.listener(|this, _, _, _| {
                        let _ = this
                            .out_tx
                            .send(AppCommand::RpcCommand(RpcCommand::Restart));
                    })),
                )
                .when(!stopped, |this| {
                    this.child(button("rpc-stop", "Stop", false).on_click(cx.listener(
                        |this, _, _, _| {
                            let _ = this.out_tx.send(AppCommand::RpcCommand(RpcCommand::Stop));
                        },
                    )))
                }),
        ))
    }
}
