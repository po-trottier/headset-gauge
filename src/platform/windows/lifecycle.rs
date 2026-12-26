use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
    process::{self, Command},
    thread,
    time::{Duration, Instant},
};
use windows::Win32::{
    System::SystemInformation::GetLocalTime,
    UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN},
};

fn log_path() -> Option<PathBuf> {
    Some(
        PathBuf::from(env::var_os("LOCALAPPDATA")?)
            .join(env!("CARGO_PKG_NAME"))
            .join(concat!(env!("CARGO_PKG_NAME"), ".log")),
    )
}

// Diagnostics are best effort, including when the profile is read-only.
pub fn log(message: &str) {
    let Some(path) = log_path() else { return };
    let _ = fs::create_dir_all(path.parent().unwrap());
    if path.metadata().is_ok_and(|m| m.len() >= 64 * 1024) {
        let _ = fs::rename(&path, path.with_extension("log.old"));
    }
    let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let t = unsafe { GetLocalTime() };
    let _ = writeln!(
        file,
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} pid={} {message}",
        t.wYear,
        t.wMonth,
        t.wDay,
        t.wHour,
        t.wMinute,
        t.wSecond,
        process::id()
    );
}

pub fn started() {
    if let Some(path) = log_path()
        && let Ok(history) = fs::read_to_string(path)
        && let Some(last) = history.lines().last()
        && !last.contains(" STOP ")
    {
        log("Previous session interrupted without a recorded stop reason");
    }
    log(concat!(
        "Starting Headset Gauge ",
        env!("CARGO_PKG_VERSION")
    ));
}

fn retry_delay(previous: u64, uptime: Duration) -> u64 {
    if uptime >= Duration::from_secs(60) {
        2
    } else {
        (previous * 2).min(60)
    }
}

// Block on the process handle. Only the tray child opens the headset.
pub fn supervise() -> io::Result<()> {
    let mut command = Command::new(env::current_exe()?);
    command.arg("--tray");
    let mut delay = 1;
    loop {
        let start = Instant::now();
        let failure = match command.spawn() {
            Ok(mut child) => {
                let status = child.wait()?;
                if status.success() {
                    return Ok(());
                }
                format!("Tray pid={} exited unexpectedly ({status})", child.id())
            }
            Err(e) => format!("Could not start tray ({e})"),
        };
        if unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) } != 0 {
            log(&format!("STOP {failure} during Windows shutdown"));
            return Ok(());
        }
        delay = retry_delay(delay, start.elapsed());
        log(&format!("STOP {failure}. Restarting in {delay}s"));
        thread::sleep(Duration::from_secs(delay));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_failures_back_off_until_a_stable_run() {
        let mut delay = 1;
        for next in [2, 4, 8, 16, 32, 60, 60] {
            delay = retry_delay(delay, Duration::ZERO);
            assert_eq!(delay, next);
        }
        assert_eq!(retry_delay(delay, Duration::from_secs(60)), 2);
    }
}
