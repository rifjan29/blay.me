//! Graceful lifecycle coordination: explicit quit from the tray, preventing
//! accidental exit when the last window closes, and ordered shutdown of the
//! monitor and single database writer.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use blay_monitoring::Monitor;
use blay_storage::DbWriter;
use tauri::AppHandle;
use tokio_util::sync::CancellationToken;

const MONITOR_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(2);

/// Managed state owned by the composition root. `DbWriter` is moved here after
/// setup so shutdown can consume it exactly once.
pub struct Lifecycle {
    quit_requested: AtomicBool,
    cancel: CancellationToken,
    writer: Mutex<Option<DbWriter>>,
    monitor: Mutex<Option<Monitor>>,
}

impl Lifecycle {
    pub fn new() -> Self {
        Self {
            quit_requested: AtomicBool::new(false),
            cancel: CancellationToken::new(),
            writer: Mutex::new(None),
            monitor: Mutex::new(None),
        }
    }

    /// Child token cancelled on `RunEvent::Exit` so all background runtime
    /// loops exit promptly within the shutdown budget (AC-CORE-04).
    pub fn shutdown_token(&self) -> CancellationToken {
        self.cancel.child_token()
    }

    pub fn install_writer(&self, writer: DbWriter) {
        let mut guard = self.writer.lock().unwrap_or_else(|p| p.into_inner());
        *guard = Some(writer);
    }

    pub fn install_monitor(&self, monitor: Monitor) {
        let mut guard = self.monitor.lock().unwrap_or_else(|p| p.into_inner());
        *guard = Some(monitor);
    }

    /// Marks an intentional quit (tray Quit) and requests the event loop exit.
    pub fn request_quit(&self, app: &AppHandle) {
        self.quit_requested.store(true, Ordering::SeqCst);
        app.exit(0);
    }

    pub fn quit_requested(&self) -> bool {
        self.quit_requested.load(Ordering::SeqCst)
    }

    /// Stops background runtime tasks, flushes the monitor, and shuts down the
    /// single writer. Safe to call once from `RunEvent::Exit`.
    pub fn shutdown(&self) {
        self.cancel.cancel();

        let monitor = self
            .monitor
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .take();
        if let Some(monitor) = monitor {
            let finished = tauri::async_runtime::block_on(async move {
                monitor.shutdown(MONITOR_SHUTDOWN_TIMEOUT).await
            });
            if !finished {
                tracing::warn!("monitor did not finish flushing before shutdown timeout");
            }
        }

        let writer = self.writer.lock().unwrap_or_else(|p| p.into_inner()).take();
        if let Some(writer) = writer {
            if let Err(error) = writer.shutdown() {
                tracing::warn!(error = %error, "database writer shutdown failed");
            }
        }
    }
}

impl Default for Lifecycle {
    fn default() -> Self {
        Self::new()
    }
}
