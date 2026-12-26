use gpui::*;
use gpui_component::h_flex;

use crate::config::APP_NAME;
use crate::ui::AppUi;
use crate::ui::assets::APP_TRAY_EXAMPLE_FILE_NAME;
use crate::ui::theme::MUTED;

impl AppUi {
    pub(in crate::ui) fn render_tray_hint(&mut self) -> impl IntoElement {
        h_flex()
            .flex_shrink_0()
            .gap_4()
            .items_center()
            .child(
                img(APP_TRAY_EXAMPLE_FILE_NAME)
                    .w(px(180.0))
                    .flex_shrink_0()
                    .rounded_xl(),
            )
            .child(
                div().flex_1().min_w_0().text_color(rgb(MUTED)).child(format!(
                    "You can close the window and {APP_NAME} will continue to run. To reopen or quit it, look for the application icon in the system tray."
                )),
            )
    }
}
