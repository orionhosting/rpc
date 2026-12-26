use auto_launch::AutoLaunchBuilder;
use std::env;

use crate::config::{APP_NAME, AUTOSTART_ARG};

/// Get the auto launcher builder.
fn get_auto_launch() -> Result<auto_launch::AutoLaunch, String> {
    let current_exe =
        env::current_exe().map_err(|e| format!("Failed to get current exe path: {e}"))?;

    let exe_str = current_exe
        .to_str()
        .ok_or_else(|| "Invalid executable path characters".to_string())?;

    AutoLaunchBuilder::new()
        .set_app_name(APP_NAME)
        .set_app_path(exe_str)
        .set_args(&[AUTOSTART_ARG])
        .build()
        .map_err(|e| format!("Failed to build auto-launch helper: {e}"))
}

/// Checks if auto-launch is enabled and valid.
pub fn is_startup_enabled() -> bool {
    if let Ok(auto) = get_auto_launch() {
        auto.is_enabled().unwrap_or(false)
    } else {
        false
    }
}

/// Enable or disable auto-launch.
pub fn set_startup(enable: bool) -> Result<(), String> {
    let auto = get_auto_launch()?;
    if enable {
        auto.enable()
            .map_err(|e| format!("Failed to enable startup: {e}"))
    } else {
        auto.disable()
            .map_err(|e| format!("Failed to disable startup: {e}"))
    }
}

/// keeps an enabled entry pointing at this executable, in case it moved.
/// Skipped in debug builds
pub fn refresh_startup_entry() {
    if !cfg!(debug_assertions)
        && is_startup_enabled()
        && let Err(error) = set_startup(true)
    {
        tracing::warn!("{error}");
    }
}
