use std::sync::mpsc::{Receiver, Sender, TryRecvError};

use gpui::*;
use gpui_component::{Theme, ThemeMode};
use tracing::{info, instrument, warn};

use super::assets::{self, Assets};
use super::{AppUi, UiCommand};
use crate::commands::AppCommand;
use crate::config::{APP_ID, APP_NAME};
use crate::rpc::RpcState;
use crate::{auto_launch, settings, tray};

/// Start the app and its tray in one process.
#[instrument(target = "frontend", skip_all)]
pub fn run_ui(
    rx: Receiver<UiCommand>,
    show_on_start: bool,
    out_tx: Sender<AppCommand>,
    rpc_status_rx: Receiver<RpcState>,
) {
    info!("Starting UI app");
    gpui_platform::application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx| {
            gpui_component::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);
            if let Err(error) = assets::load_fonts(cx) {
                warn!("failed to load the app font: {error}");
            }
            let tray = match tray::start_tray(out_tx.clone()) {
                Ok(tray) => Some(tray),
                Err(error) => {
                    warn!("failed to start system tray: {error}");
                    None
                }
            };
            let app_view = cx.new(|_| AppUi {
                is_autolaunch: auto_launch::is_startup_enabled(),
                autolaunch_loading: false,
                run_in_background: settings::run_in_background(),
                update_version: None,
                update_loading: false,
                update_failed: false,
                rpc_state: RpcState::Disconnected,
                out_tx,
            });
            let command_tx = app_view.read(cx).out_tx.clone();

            cx.spawn(async move |cx| {
                let mut window_handle = if show_on_start || tray.is_none() {
                    Some(open_ui_window(cx, app_view.clone(), command_tx.clone()).await)
                } else {
                    None
                };
                loop {
                    while let Ok(state) = rpc_status_rx.try_recv() {
                        if let Some(tray) = &tray {
                            tray.set_status(match state {
                                RpcState::Connected => "RPC: Connected",
                                RpcState::Disconnected => "RPC: Disconnected",
                                RpcState::Stopped => "RPC: Stopped",
                            });
                        }
                        app_view.update(cx, |this, cx| {
                            this.rpc_state = state;
                            cx.notify();
                        });
                    }

                    match rx.try_recv() {
                        Ok(UiCommand::ShowWindow) => {
                            let activated = window_handle.is_some_and(|window| {
                                window
                                    .update(cx, |_, window, _| window.activate_window())
                                    .is_ok()
                            });
                            if !activated {
                                window_handle = Some(
                                    open_ui_window(cx, app_view.clone(), command_tx.clone()).await,
                                );
                            }
                        }
                        Ok(UiCommand::HideWindow)
                            if tray.is_none()
                                || !app_view.update(cx, |this, _| this.run_in_background) =>
                        {
                            let _ = command_tx.send(AppCommand::Quit);
                        }
                        Ok(UiCommand::HideWindow) => {
                            if let Some(window) = window_handle.take() {
                                let _ = window.update(cx, |_, window, _| window.remove_window());
                            }
                        }
                        Ok(UiCommand::UpdateAvailable { version }) => {
                            info!("Update available: {version}");
                            app_view.update(cx, |this, cx| {
                                this.update_version = Some(version.into());
                                cx.notify();
                            });
                        }
                        Ok(UiCommand::UpdateFailed { reason }) => {
                            warn!("Update failed: {reason}");
                            app_view.update(cx, |this, cx| {
                                this.update_loading = false;
                                this.update_failed = true;
                                cx.notify();
                            });
                        }
                        Ok(UiCommand::Quit) => {
                            cx.update(|cx| cx.quit());
                            break;
                        }
                        Err(TryRecvError::Disconnected) => {
                            cx.update(|cx| cx.quit());
                            break;
                        }
                        Err(TryRecvError::Empty) => {}
                    }

                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(16))
                        .await;
                }
            })
            .detach();
        });
}

async fn open_ui_window(
    cx: &mut AsyncApp,
    app_view: Entity<AppUi>,
    command_tx: Sender<AppCommand>,
) -> WindowHandle<AppUi> {
    let opening = cx.update(|cx| {
        let bounds = Bounds::centered(None, size(px(520.0), px(580.0)), cx);
        cx.open_window(
            WindowOptions {
                window_min_size: Some(size(px(440.0), px(300.0))),
                app_id: Some(APP_ID.into()),
                window_decorations: Some(WindowDecorations::Client),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                show: true,
                window_background: WindowBackgroundAppearance::Blurred,
                app_owns_titlebar_drag: true,
                is_resizable: false,
                titlebar: Some(TitlebarOptions {
                    title: Some(APP_NAME.into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                // window_limits::apply(window);
                let tx = command_tx.clone();
                window.on_window_should_close(cx, move |_, _| {
                    let _ = tx.send(AppCommand::UiCommand(UiCommand::HideWindow));
                    false
                });
                app_view
            },
        )
    });
    opening.await.expect("Failed to open UI window")
}
