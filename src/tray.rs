use std::sync::mpsc::Sender;

use thiserror::Error;
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder,
    menu::{Menu, MenuEvent, MenuItem},
};

use crate::{commands::AppCommand, config::APP_NAME};

#[derive(Debug, Error)]
pub enum TrayError {
    #[error("failed to create tray icon: {0}")]
    Icon(#[from] tray_icon::Error),
    #[error("failed to append menu item")]
    MenuAppend,
    #[error("icon decode failed")]
    IconDecode,
    #[cfg(target_os = "linux")]
    #[error("failed to start gtk")]
    Gtk,
    #[cfg(target_os = "linux")]
    #[error("libayatana-appindicator3 (or libappindicator3) is not installed")]
    AppIndicatorMissing,
}

struct Tray {
    status: MenuItem,
    _icon: TrayIcon,
}

/// A tray living on the UI thread.
#[cfg(not(target_os = "linux"))]
pub struct TrayHandle(Tray);

#[cfg(not(target_os = "linux"))]
impl TrayHandle {
    pub fn set_status(&self, text: &str) {
        self.0.status.set_text(text);
    }
}

#[cfg(not(target_os = "linux"))]
pub fn start_tray(tx: Sender<AppCommand>) -> Result<TrayHandle, TrayError> {
    create_tray(tx).map(TrayHandle)
}

/// On Linux the tray needs a GTK main loop, which gpui does not run
#[cfg(target_os = "linux")]
pub struct TrayHandle(Sender<String>);

#[cfg(target_os = "linux")]
impl TrayHandle {
    pub fn set_status(&self, text: &str) {
        let _ = self.0.send(text.to_owned());
    }
}

#[cfg(target_os = "linux")]
pub fn start_tray(tx: Sender<AppCommand>) -> Result<TrayHandle, TrayError> {
    use gtk::glib;
    use std::{sync::mpsc, time::Duration};

    // The bindings panic without the library
    let installed = ["libayatana-appindicator3.so.1", "libappindicator3.so.1"]
        .iter()
        // SAFETY: loading a system library, as the bindings do right after
        .any(|name| unsafe { libloading::Library::new(name) }.is_ok());
    if !installed {
        return Err(TrayError::AppIndicatorMissing);
    }

    let (status_tx, status_rx) = mpsc::channel::<String>();
    let (ready_tx, ready_rx) = mpsc::channel();

    std::thread::spawn(move || {
        if gtk::init().is_err() {
            let _ = ready_tx.send(Err(TrayError::Gtk));
            return;
        }
        let tray = match create_tray(tx) {
            Ok(tray) => tray,
            Err(error) => {
                let _ = ready_tx.send(Err(error));
                return;
            }
        };
        let _ = ready_tx.send(Ok(()));
        glib::timeout_add_local(Duration::from_millis(200), move || {
            while let Ok(text) = status_rx.try_recv() {
                tray.status.set_text(&text);
            }
            glib::ControlFlow::Continue
        });
        gtk::main();
    });

    ready_rx.recv().map_err(|_| TrayError::Gtk)??;
    Ok(TrayHandle(status_tx))
}

fn create_tray(tx: Sender<AppCommand>) -> Result<Tray, TrayError> {
    let menu = Menu::new();
    let state = MenuItem::new(APP_NAME, false, None);
    let show = MenuItem::new("Show Window", true, None);
    let start = MenuItem::new("Restart RPC", true, None);
    let stop = MenuItem::new("Stop RPC", true, None);
    let quit = MenuItem::new("Quit", true, None);

    menu.append(&state).map_err(|_| TrayError::MenuAppend)?;
    menu.append(&show).map_err(|_| TrayError::MenuAppend)?;
    menu.append(&start).map_err(|_| TrayError::MenuAppend)?;
    menu.append(&stop).map_err(|_| TrayError::MenuAppend)?;
    menu.append(&quit).map_err(|_| TrayError::MenuAppend)?;

    let show_id = show.id().clone();
    let start_id = start.id().clone();
    let stop_id = stop.id().clone();
    let quit_id = quit.id().clone();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        let command = if event.id == show_id {
            Some(AppCommand::UiCommand(crate::ui::UiCommand::ShowWindow))
        } else if event.id == start_id {
            Some(AppCommand::RpcCommand(crate::rpc::RpcCommand::Restart))
        } else if event.id == stop_id {
            Some(AppCommand::RpcCommand(crate::rpc::RpcCommand::Stop))
        } else if event.id == quit_id {
            Some(AppCommand::Quit)
        } else {
            None
        };

        if let Some(command) = command {
            let _ = tx.send(command);
        }
    }));

    let icon = TrayIconBuilder::new()
        .with_tooltip(APP_NAME)
        .with_icon(create_icon()?)
        .with_menu(Box::new(menu))
        .build()?;

    Ok(Tray {
        status: state,
        _icon: icon,
    })
}

fn create_icon() -> Result<Icon, TrayError> {
    let data = include_bytes!("../icon.bin");
    let width = u32::from_le_bytes(data[0..4].try_into().unwrap());
    let height = u32::from_le_bytes(data[4..8].try_into().unwrap());
    Icon::from_rgba(data[8..].to_vec(), width, height).map_err(|_| TrayError::IconDecode)
}
