mod k_list;
mod key_listeners;
mod kill_listener;
mod misc;

#[tokio::main]
async fn main() {
    key_listeners::initialize();
    let keyboard_listener = tokio::task::spawn_blocking(key_listeners::key_listener);

    #[cfg(unix)]
    let shutdown_listener = kill_listener::wait_for_unix_shutdown();

    #[cfg(windows)]
    let shutdown_listener = kill_listener::wait_for_windows_shutdown();

    tokio::select! {
        _ = shutdown_listener => {}
        result = keyboard_listener => {
            if let Err(error) = result {
                eprintln!("Keyboard listener task failed: {error}");
            }
        }
    }
}
