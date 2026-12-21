use std::fs;
use std::path::Path;
use std::time::Duration;

use tracing_subscriber::EnvFilter;

const LOG_FILE_PREFIX: &str = "blay.log";
const LOG_RETENTION_DAYS: u64 = 7;

/// Initializes local rolling logs. Logs never leave the device and must not
/// contain sensitive payloads (see ADR-0009).
pub fn init(log_dir: &Path) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    fs::create_dir_all(log_dir)?;
    let _ = cleanup_old_logs(log_dir, Duration::from_secs(LOG_RETENTION_DAYS * 86_400));

    let file_appender = tracing_appender::rolling::daily(log_dir, LOG_FILE_PREFIX);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(file_appender)
        .with_ansi(false)
        .with_target(true)
        .try_init()?;

    Ok(())
}

fn cleanup_old_logs(log_dir: &Path, max_age: Duration) -> std::io::Result<()> {
    let now = std::time::SystemTime::now();
    for entry in fs::read_dir(log_dir)? {
        let entry = entry?;
        let path = entry.path();
        let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !path.is_file() || !file_name.starts_with(LOG_FILE_PREFIX) {
            continue;
        }
        let Ok(modified) = entry.metadata().and_then(|metadata| metadata.modified()) else {
            continue;
        };
        let too_old = now
            .duration_since(modified)
            .map(|age| age > max_age)
            .unwrap_or(false);
        if too_old {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_keeps_recent_logs_and_ignores_unrelated_files() {
        let directory = tempfile::tempdir().unwrap();
        let recent_log = directory.path().join("blay.log.2026-12-18");
        let other_file = directory.path().join("notes.txt");
        fs::write(&recent_log, "recent").unwrap();
        fs::write(&other_file, "keep").unwrap();

        cleanup_old_logs(directory.path(), Duration::from_secs(7 * 86_400)).unwrap();

        assert!(recent_log.exists());
        assert!(other_file.exists());
    }
}
