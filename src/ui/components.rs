//! Shared components.

use gpui::prelude::FluentBuilder;
use gpui::*;

use super::theme::{ACCENT, MUTED};

pub(super) fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .rounded_xl()
        // .border_1()
        // .border_color(rgba(0xffffff14))
        .bg(rgba(0xffffff0a))
}

pub(super) fn separator() -> Div {
    div().h(px(1.0)).mx_4().bg(rgba(0xffffff12))
}

pub(super) fn row(left: impl IntoElement, right: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_4()
        .py_3()
        .child(div().flex_1().min_w_0().child(left))
        .child(right)
}

pub(super) fn labels(title: impl IntoElement, detail: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .child(div().child(title))
        .child(div().text_xs().text_color(rgb(MUTED)).child(detail.into()))
}

pub(super) fn switch(id: &'static str, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_shrink_0()
        .items_center()
        .w(px(40.0))
        .h(px(22.0))
        .px(px(3.0))
        .rounded_full()
        .cursor_pointer()
        .bg(if on { rgb(ACCENT) } else { rgb(0x45414f) })
        .when(on, |this| this.justify_end())
        .child(div().size(px(16.0)).rounded_full().bg(rgb(0xffffff)))
}

pub(super) fn button(id: &'static str, label: &'static str, primary: bool) -> Stateful<Div> {
    let (bg, hover) = if primary {
        (rgb(ACCENT), rgb(0x3b76f0))
    } else {
        (rgba(0xffffff14), rgba(0xffffff24))
    };
    div()
        .id(id)
        .flex_shrink_0()
        .px_3()
        .py_1p5()
        .rounded_lg()
        .bg(bg)
        .hover(move |style| style.bg(hover))
        .cursor_pointer()
        .child(label)
}
