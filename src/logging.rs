use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, fmt};

use crate::config::APP_ID;
use crate::settings::app_dir;

/// Daily log files.
const MAX_LOG_FILES: usize = 6;

/// Initialize the tracing.
pub fn init() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    let (file, error) = match file_appender() {
        Ok(appender) => (Some(appender), None),
        Err(error) => (None, Some(error)),
    };
    let file = file.map(|appender| {
        fmt::layer()
            .with_writer(appender)
            .with_ansi(false)
            .with_target(false)
            .compact()
    });

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_target(false).compact())
        .with(file)
        .init();

    if let Some(error) = error {
        tracing::warn!("logging to the console only: {error}");
    }
}

/// One file per day (UTC) in the logs folder.
/// 
/// The oldest file is removed first.
fn file_appender() -> Result<RollingFileAppender, Box<dyn std::error::Error>> {
    let dir = app_dir().ok_or("no config folder")?.join("logs");
    Ok(RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix(APP_ID)
        .filename_suffix("log")
        .max_log_files(MAX_LOG_FILES)
        .build(dir)?)
}
