use std::{
    io::{self, Read, Write},
    thread,
    time::{Duration, Instant},
};

use interprocess::local_socket::{GenericNamespaced, ListenerOptions, Name, Stream, prelude::*};

use crate::config::APP_ID;

const SHOW_MESSAGE: &[u8; 4] = b"show";
/// How long an updated app waits for the previous one to exit.
const RESTART_TIMEOUT: Duration = Duration::from_secs(10);

/// Returns `true` if this is the only instance, which then calls `on_show` on each request.
/// Otherwise, asks the running one for its window if `show_running` is set.
pub fn acquire(
    show_running: bool,
    is_restart: bool,
    on_show: impl Fn() + Send + 'static,
) -> io::Result<bool> {
    let deadline = Instant::now() + RESTART_TIMEOUT;
    let listener = loop {
        match ListenerOptions::new().name(socket_name()?).create_sync() {
            Ok(listener) => break listener,
            Err(_) if is_restart && Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(100));
            }
            Err(bind_error) => {
                let mut stream = Stream::connect(socket_name()?).map_err(|_| bind_error)?;
                if show_running {
                    stream.write_all(SHOW_MESSAGE)?;
                }
                return Ok(false);
            }
        }
    };

    thread::Builder::new()
        .name("instance-listener".into())
        .spawn(move || {
            for mut connection in listener.incoming().flatten() {
                let mut message = [0; SHOW_MESSAGE.len()];
                if connection.read_exact(&mut message).is_ok() && &message == SHOW_MESSAGE {
                    on_show();
                }
            }
        })?;

    Ok(true)
}

/// One per user (there can be multiple sessions on the same computer).
fn socket_name() -> io::Result<Name<'static>> {
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "default".into());
    format!("{APP_ID}-{user}").to_ns_name::<GenericNamespaced>()
}
