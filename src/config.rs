use std::time::Duration;

pub const APP_NAME: &str = "Orion RPC";
/// Technical name (for the binary, socket and window).
pub const APP_ID: &str = env!("CARGO_PKG_NAME");

/// Passed by the autostart entry to start hidden.
pub const AUTOSTART_ARG: &str = "--autostart";
/// Passed by the updater to the new executable to wait for the old one to exit.
pub const RESTARTED_ARG: &str = "--restarted";

pub const REPO_URL: &str = "https://github.com/orionhosting/rpc";
pub const REPO_OWNER: &str = "orionhosting";
pub const REPO_NAME: &str = "rpc";

pub const CURRENT_APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Application configuration.
#[derive(Debug)]
pub struct AppConfig {
    pub discord_app_id: &'static str,
    pub rpc_name: &'static str,
    pub rpc_details: &'static str,
    pub rpc_state: &'static str,
    pub rpc_asset_large_text: &'static str,
    pub rpc_url: &'static str,
    /// How often to look for Discord while it is closed.
    pub retry_delay: Duration,
    /// How often to publish the activity again.
    pub refresh_delay: Duration,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            discord_app_id: "1477495267920973907",
            rpc_name: "Orion Hosting",
            rpc_details: "Free Host",
            rpc_state: "orionhost.xyz",
            rpc_asset_large_text: "Join Orion!",
            rpc_url: "https://orionhost.xyz",
            retry_delay: Duration::from_secs(5),
            refresh_delay: Duration::from_secs(15),
        }
    }
}
