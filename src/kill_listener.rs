/*
    listens for any power off or restart command through unix on linux and mac with the SIGTERM and SIGINT signals
*/

fn kill() -> ! {
    std::process::exit(0);
}

#[cfg(unix)]
pub async fn wait_for_unix_shutdown() -> ! {
    use tokio::signal::unix::{SignalKind, signal};
    let mut sigterm = signal(SignalKind::terminate()).unwrap();
    let mut sigint = signal(SignalKind::interrupt()).unwrap();

    tokio::select! {
        _ = sigterm.recv() => kill(),
        _ = sigint.recv() => kill()
    }
}

#[cfg(windows)]
pub async fn wait_for_windows_shutdown() -> ! {
    use tokio::signal::windows; // will show up as an error here if youre not coding on windows (ew)
    let mut ctrl_close = windows::ctrl_close().unwrap();
    let mut ctrl_logoff = windows::ctrl_logoff().unwrap();
    let mut ctrl_shutdown = windows::ctrl_shutdown().unwrap();

    tokio::select! {
        _ = ctrl_close.recv() => kill(),
        _ = ctrl_logoff.recv() => kill(),
        _ = ctrl_shutdown.recv() => kill(),
    }
}
