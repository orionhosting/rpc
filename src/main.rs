#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::mpsc;
use std::time::Duration;

use thiserror::Error;
use tracing::info;

use crate::auto_launch::refresh_startup_entry;
use crate::commands::{AppCommand, spawn_commands_worker};
use crate::config::{AUTOSTART_ARG, AppConfig, RESTARTED_ARG};
use crate::rpc::{DiscordWorker, RpcState};
use crate::ui::UiCommand;

mod auto_launch;
mod commands;
mod config;
mod instance;
mod logging;
mod rpc;
mod settings;
mod tray;
mod ui;
mod updater;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("rpc error: {0}")]
    Rpc(#[from] crate::rpc::RpcError),
    #[error("tray error: {0}")]
    Tray(#[from] crate::tray::TrayError),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

fn main() -> Result<(), AppError> {
    logging::init();
    let args: Vec<String> = std::env::args().collect();
    let has = |flag| args.iter().any(|a| a == flag);
    run_backend(has(AUTOSTART_ARG), has(RESTARTED_ARG))
}

fn run_backend(is_autostart: bool, is_restart: bool) -> Result<(), AppError> {
    let (tx, rx) = mpsc::channel();

    let show_tx = tx.clone();
    let on_show = move || {
        let _ = show_tx.send(AppCommand::UiCommand(UiCommand::ShowWindow));
    };
    if !instance::acquire(!is_autostart, is_restart, on_show)? {
        info!("another instance is already running");
        return Ok(());
    }
    info!("starting the backend");
    refresh_startup_entry();

    // Start the auto-updater worker
    updater::spawn_update_worker(tx.clone(), Duration::from_hours(2));

    // Start the Discord RPC worker
    let rpc = DiscordWorker::spawn(AppConfig::default(), tx.clone())?;
    let rpc_tx = rpc.sender();

    let (ui_tx, ui_rx) = mpsc::channel();
    let (rpc_status_tx, rpc_status_rx) = mpsc::channel::<RpcState>();
    spawn_commands_worker(tx.clone(), rx, rpc_tx, rpc_status_tx, ui_tx);
    ui::run_ui(ui_rx, !is_autostart, tx, rpc_status_rx);

    rpc.shutdown();

    if let Some(exe) = updater::RESTART.get() {
        std::process::Command::new(exe).arg(RESTARTED_ARG).spawn()?;
    }
    Ok(())
}
