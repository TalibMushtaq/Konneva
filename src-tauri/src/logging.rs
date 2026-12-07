//! File logging with the redaction formatter and size/count rotation.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use konneva_redact::{LogRotation, RedactingFormat, redact_log_line};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::fmt::format::Format;

pub const LOG_MAX_BYTES: u64 = 1024 * 1024;
pub const LOG_MAX_FILES: usize = 3;

#[derive(Clone)]
pub struct RotatingMakeWriter {
    path: Arc<PathBuf>,
    file: Arc<Mutex<Option<File>>>,
    rotation: LogRotation,
}

impl RotatingMakeWriter {
    pub fn new(path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        Ok(Self {
            path: Arc::new(path),
            file: Arc::new(Mutex::new(Some(file))),
            rotation: LogRotation::new(LOG_MAX_BYTES, LOG_MAX_FILES),
        })
    }
}

pub struct RotatingHandle {
    path: Arc<PathBuf>,
    file: Arc<Mutex<Option<File>>>,
    rotation: LogRotation,
}

impl Write for RotatingHandle {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut guard = self
            .file
            .lock()
            .map_err(|_| io::Error::other("log lock poisoned"))?;

        if self.rotation.should_rotate(&self.path) {
            // Close the handle before rotating so Windows can rename it.
            guard.take();
            self.rotation.rotate(&self.path)?;
        }

        if guard.is_none() {
            *guard = Some(
                OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&*self.path)?,
            );
        }

        guard.as_mut().expect("log file is open").write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        let mut guard = self
            .file
            .lock()
            .map_err(|_| io::Error::other("log lock poisoned"))?;
        if let Some(file) = guard.as_mut() {
            file.flush()?;
        }
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for RotatingMakeWriter {
    type Writer = RotatingHandle;

    fn make_writer(&'a self) -> Self::Writer {
        RotatingHandle {
            path: self.path.clone(),
            file: self.file.clone(),
            rotation: self.rotation,
        }
    }
}

pub fn init(path: impl Into<PathBuf>, level: &str) -> Result<(), Box<dyn std::error::Error>> {
    let writer = RotatingMakeWriter::new(path)?;
    let format = Format::default().with_ansi(false).with_target(true);
    let subscriber = tracing_subscriber::fmt()
        .event_format(RedactingFormat::new(format))
        .with_writer(writer)
        .with_max_level(parse_level(level))
        .finish();

    tracing::subscriber::set_global_default(subscriber)?;
    Ok(())
}

fn parse_level(value: &str) -> tracing::Level {
    match value {
        "error" => tracing::Level::ERROR,
        "warn" => tracing::Level::WARN,
        "debug" => tracing::Level::DEBUG,
        "trace" => tracing::Level::TRACE,
        _ => tracing::Level::INFO,
    }
}

/// Read the last `max_lines` lines and redact them again defensively.
pub fn tail(path: &Path, max_lines: usize) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let lines: Vec<&str> = text.lines().rev().take(max_lines).collect();
    lines.into_iter().rev().map(redact_log_line).collect()
}

pub fn clear(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, b"")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path() -> PathBuf {
        std::env::temp_dir()
            .join(format!(
                "konneva-log-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .expect("clock")
                    .as_nanos()
            ))
            .join("konneva.log")
    }

    #[test]
    fn writer_creates_and_appends() {
        let path = temp_path();
        let writer = RotatingMakeWriter::new(&path).expect("writer");
        let mut handle = writer.make_writer();
        handle.write_all(b"one\n").expect("write");
        drop(handle);

        let mut handle = writer.make_writer();
        handle.write_all(b"two\n").expect("write");
        drop(handle);

        let text = fs::read_to_string(&path).expect("read");
        assert!(text.contains("one"));
        assert!(text.contains("two"));
        let _ = fs::remove_dir_all(path.parent().expect("parent"));
    }

    #[test]
    fn tail_redacts_even_if_a_line_slipped_through() {
        let path = temp_path();
        fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        fs::write(
            &path,
            "password=hunter2\nAuthorization: Bearer abc\nnormal line\n",
        )
        .expect("write");

        let lines = tail(&path, 2);
        assert_eq!(lines.len(), 2);
        assert!(!lines.join("\n").contains("hunter2"));
        assert!(!lines.join("\n").contains("Bearer abc"));
        let _ = fs::remove_dir_all(path.parent().expect("parent"));
    }
}
