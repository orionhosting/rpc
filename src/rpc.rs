use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient,
    activity::{self, Assets},
};
use std::{
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use thiserror::Error;
use tracing::{debug, info, warn};

use crate::{commands::AppCommand, config::AppConfig};

#[derive(Debug, Error)]
pub enum RpcError {
    #[error("failed to spawn rpc thread")]
    SpawnThread,
}

#[derive(Debug)]
pub enum RpcCommand {
    /// Start/Restart the RPC.
    Restart,
    /// Stop the RPC until the next restart.
    Stop,
    /// Shutdown the RPC thread.
    Shutdown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RpcState {
    Connected,
    /// Waiting for Discord.
    Disconnected,
    /// Stopped manually.
    Stopped,
}

pub struct DiscordWorker {
    tx: mpsc::Sender<RpcCommand>,
    /// Disconnected when the thread stop
    done: mpsc::Receiver<()>,
}

impl DiscordWorker {
    /// Spawn the worker and its thread.
    pub fn spawn(config: AppConfig, main_tx: mpsc::Sender<AppCommand>) -> Result<Self, RpcError> {
        info!("spawning the rpc worker");
        let (tx, rx) = mpsc::channel();

        let (done_tx, done) = mpsc::channel();

        thread::Builder::new()
            .name("discord-rpc".into())
            .spawn(move || {
                let _done = done_tx;
                worker_loop(config, rx, main_tx)
            })
            .map_err(|_| RpcError::SpawnThread)?;

        Ok(Self { tx, done })
    }

    /// Get a sender channel.
    pub fn sender(&self) -> mpsc::Sender<RpcCommand> {
        self.tx.clone()
    }

    pub fn shutdown(self) {
        let _ = self.tx.send(RpcCommand::Shutdown);
        if self.done.recv_timeout(Duration::from_secs(2)) == Err(RecvTimeoutError::Timeout) {
            warn!("the rpc thread did not stop in time");
        }
    }
}

fn worker_loop(
    config: AppConfig,
    rx: mpsc::Receiver<RpcCommand>,
    main_tx: mpsc::Sender<AppCommand>,
) {
    let mut client: Option<DiscordIpcClient> = None;
    let mut enabled = true;
    let mut started_at = now();
    let mut reported = None;

    loop {
        if enabled {
            if client.is_none() {
                client = connect(&config);
            }
            // Publishing again on a live connection also detects a closed Discord
            if let Some(active) = client.as_mut()
                && let Err(err) = set_activity(active, &config, started_at)
            {
                warn!("lost the Discord connection: {err}");
                close(&mut client);
            }
        }

        let state = match (enabled, client.is_some()) {
            (false, _) => RpcState::Stopped,
            (true, true) => RpcState::Connected,
            (true, false) => RpcState::Disconnected,
        };
        if reported != Some(state) {
            info!("rpc state: {state:?}");
            let _ = main_tx.send(AppCommand::RpcStateChanged(state));
            reported = Some(state);
        }

        let wait = if client.is_some() {
            config.refresh_delay
        } else {
            config.retry_delay
        };
        match rx.recv_timeout(wait) {
            Ok(RpcCommand::Restart) => {
                close(&mut client);
                enabled = true;
                started_at = now();
            }
            Ok(RpcCommand::Stop) => {
                close(&mut client);
                enabled = false;
            }
            Ok(RpcCommand::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }

    close(&mut client);
}

fn connect(config: &AppConfig) -> Option<DiscordIpcClient> {
    let mut client = DiscordIpcClient::new(config.discord_app_id);
    match client.connect() {
        Ok(()) => {
            info!("connected to Discord");
            Some(client)
        }
        Err(err) => {
            debug!("Discord is not reachable: {err}");
            None
        }
    }
}

/// Clear the activity and drop the connection.
fn close(client: &mut Option<DiscordIpcClient>) {
    if let Some(mut client) = client.take() {
        if client.clear_activity().is_ok() {
            let _ = client.recv();
        }
        let _ = client.close();
    }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Set the RPC activity.
fn set_activity(
    client: &mut DiscordIpcClient,
    config: &AppConfig,
    start: i64,
) -> Result<(), discord_rich_presence::error::Error> {
    let activity = activity::Activity::new()
        .name(config.rpc_name)
        .details(config.rpc_details)
        .state(config.rpc_state)
        .assets(
            Assets::new()
                .large_text(config.rpc_asset_large_text)
                .large_url(config.rpc_url),
        )
        .state_url(config.rpc_url)
        .timestamps(activity::Timestamps::new().start(start));

    client.set_activity(activity)?;
    client.recv()?;

    Ok(())
}
