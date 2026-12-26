//! Messages between the threads, and the thread routing them.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;

use tracing::info;

use crate::rpc::{RpcCommand, RpcState};
use crate::ui::UiCommand;
use crate::updater;

#[derive(Debug)]
pub enum AppCommand {
    UiCommand(UiCommand),
    RpcCommand(RpcCommand),
    RpcStateChanged(RpcState),
    ExecuteUpdate,
    /// Shutdown everything.
    Quit,
}

/// Starts the thread handling the app commands.
pub fn spawn_commands_worker(
    tx: Sender<AppCommand>,
    rx: Receiver<AppCommand>,
    rpc_tx: Sender<RpcCommand>,
    rpc_status_tx: Sender<RpcState>,
    ui_tx: Sender<UiCommand>,
) {
    info!("spawning the commands worker");
    let is_updating = Arc::new(AtomicBool::new(false));

    thread::spawn(move || {
        while let Ok(cmd) = rx.recv() {
            match cmd {
                AppCommand::UiCommand(cmd) => {
                    let _ = ui_tx.send(cmd);
                }
                AppCommand::RpcCommand(cmd) => {
                    let _ = rpc_tx.send(cmd);
                }
                AppCommand::RpcStateChanged(state) => {
                    let _ = rpc_status_tx.send(state);
                }
                AppCommand::ExecuteUpdate => {
                    updater::run_update_install(Arc::clone(&is_updating), tx.clone());
                }
                AppCommand::Quit => {
                    let _ = rpc_tx.send(RpcCommand::Shutdown);
                    let _ = ui_tx.send(UiCommand::Quit);
                    break;
                }
            }
        }
    });
}
