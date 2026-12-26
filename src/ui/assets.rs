use std::borrow::Cow;

use gpui::*;

pub const APP_BACKDROP_FILE_NAME: &str = "backdrop.png";
pub const APP_TITLE_ICON_FILE_NAME: &str = "title-icon.png";
pub const APP_TRAY_EXAMPLE_FILE_NAME: &str = "tray_example.png";

pub const APP_FONT_FAMILY: &str = "Inter";

pub fn load_fonts(cx: &App) -> Result<()> {
    cx.text_system()
        .add_fonts(vec![Cow::Borrowed(include_bytes!(
            "../../assets/fonts/Inter/Inter.ttf"
        ))])
}

/// The app images.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<std::borrow::Cow<'static, [u8]>>> {
        Ok(match path {
            APP_BACKDROP_FILE_NAME => Some(std::borrow::Cow::Borrowed(include_bytes!(
                "../../assets/backdrop.png"
            ))),
            APP_TITLE_ICON_FILE_NAME => {
                Some(std::borrow::Cow::Borrowed(include_bytes!("../../icon.png")))
            }
            APP_TRAY_EXAMPLE_FILE_NAME => Some(std::borrow::Cow::Borrowed(include_bytes!(
                "../../assets/tray_example.png"
            ))),
            _ => return gpui_kit_assets::Assets.load(path),
        })
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        let mut assets = gpui_kit_assets::Assets.list("")?;
        assets.extend([
            APP_BACKDROP_FILE_NAME.into(),
            APP_TITLE_ICON_FILE_NAME.into(),
            APP_TRAY_EXAMPLE_FILE_NAME.into(),
        ]);
        Ok(assets)
    }
}
