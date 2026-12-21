use std::any::Any;
use std::path::Path;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::thread::JoinHandle;

use rusqlite::Connection;

use crate::db::{Database, StorageHealth};
use crate::error::StorageError;

type BoxedResult = Result<Box<dyn Any + Send>, StorageError>;
type CallJob = Box<dyn FnOnce(&mut Connection) -> BoxedResult + Send + 'static>;
type RunJob = Box<dyn FnOnce(&mut Connection) -> Result<(), StorageError> + Send + 'static>;

enum WriterMessage {
    /// Request/response job used by IPC commands and initialization.
    Call(CallJob, SyncSender<BoxedResult>),
    /// Fire-and-forget low-priority job (aggregates, retention). Dropped when
    /// the bounded queue is full so monitoring can never block on SQLite.
    Run(RunJob),
    Shutdown(SyncSender<()>),
}

/// Cloneable handle to the single database writer thread (DATA-09).
#[derive(Clone)]
pub struct DbClient {
    sender: SyncSender<WriterMessage>,
}

impl DbClient {
    /// Runs a closure on the writer thread and waits for its typed result.
    /// Used for commands and other user-visible operations.
    pub fn call<T, F>(&self, job: F) -> Result<T, StorageError>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> Result<T, StorageError> + Send + 'static,
    {
        let (reply_tx, reply_rx) = sync_channel(1);
        let boxed: CallJob =
            Box::new(move |conn| job(conn).map(|value| Box::new(value) as Box<dyn Any + Send>));
        self.sender
            .send(WriterMessage::Call(boxed, reply_tx))
            .map_err(|_| StorageError::WriterUnavailable("writer thread stopped".to_owned()))?;

        let result = reply_rx.recv().map_err(|_| {
            StorageError::WriterUnavailable("writer stopped before replying".to_owned())
        })?;
        let value = result?;
        value.downcast::<T>().map(|value| *value).map_err(|_| {
            StorageError::WriterUnavailable("writer returned an unexpected value".to_owned())
        })
    }

    /// Queues a low-priority write without waiting. Returns `WriterBusy` when
    /// the bounded queue is full; callers drop non-critical work in that case.
    pub fn submit<F>(&self, job: F) -> Result<(), StorageError>
    where
        F: FnOnce(&mut Connection) -> Result<(), StorageError> + Send + 'static,
    {
        self.sender
            .try_send(WriterMessage::Run(Box::new(job)))
            .map_err(|error| match error {
                TrySendError::Full(_) => StorageError::WriterBusy,
                TrySendError::Disconnected(_) => {
                    StorageError::WriterUnavailable("writer thread stopped".to_owned())
                }
            })
    }
}

/// Owns the writer thread. Dropping it without `shutdown` still lets the
/// thread drain and exit once every `DbClient` clone is gone.
pub struct DbWriter {
    client: DbClient,
    thread: Option<JoinHandle<()>>,
}

impl DbWriter {
    /// Opens (and migrates/seeds) the database file and starts the writer.
    pub fn open(path: impl AsRef<Path>, queue_capacity: usize) -> Result<Self, StorageError> {
        let database = Database::open(path)?;
        Self::spawn(database, queue_capacity)
    }

    /// Opens the database with corruption quarantine and read-only in-memory
    /// degradation, then starts the single writer thread.
    pub fn open_with_recovery(
        path: impl AsRef<Path>,
        queue_capacity: usize,
        now: i64,
    ) -> Result<(Self, StorageHealth), StorageError> {
        let (database, health) = Database::open_with_recovery(path, now)?;
        let writer = Self::spawn(database, queue_capacity)?;
        Ok((writer, health))
    }

    /// Starts a writer around an already-open database.
    pub fn spawn(database: Database, queue_capacity: usize) -> Result<Self, StorageError> {
        let capacity = queue_capacity.max(1);
        let (sender, receiver) = sync_channel(capacity);
        let thread = std::thread::Builder::new()
            .name("blay-db-writer".to_owned())
            .spawn(move || writer_loop(database, receiver))
            .map_err(|error| StorageError::WriterUnavailable(error.to_string()))?;
        Ok(Self {
            client: DbClient { sender },
            thread: Some(thread),
        })
    }

    pub fn client(&self) -> DbClient {
        self.client.clone()
    }

    /// Asks the writer to finish queued work, checkpoint the WAL, and exit.
    pub fn shutdown(mut self) -> Result<(), StorageError> {
        let (reply_tx, reply_rx) = sync_channel(1);
        let accepted = self
            .client
            .sender
            .send(WriterMessage::Shutdown(reply_tx))
            .is_ok();
        if accepted {
            let _ = reply_rx.recv();
        }
        if let Some(thread) = self.thread.take() {
            thread.join().map_err(|_| {
                StorageError::WriterUnavailable("writer thread panicked".to_owned())
            })?;
        }
        Ok(())
    }
}

fn writer_loop(mut database: Database, receiver: Receiver<WriterMessage>) {
    while let Ok(message) = receiver.recv() {
        match message {
            WriterMessage::Call(job, reply) => {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    job(database.conn_mut())
                }))
                .unwrap_or_else(|_| {
                    Err(StorageError::WriterUnavailable(
                        "writer job panicked".to_owned(),
                    ))
                });
                let _ = reply.send(result);
            }
            WriterMessage::Run(job) => {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    job(database.conn_mut())
                }));
                match result {
                    Ok(Ok(())) => {}
                    Ok(Err(error)) => {
                        tracing::error!(error = %error, "background database write failed")
                    }
                    Err(_) => tracing::error!("background database write panicked"),
                }
            }
            WriterMessage::Shutdown(reply) => {
                let _ = reply.send(());
                break;
            }
        }
    }

    // Flush the WAL into the main database file on orderly shutdown.
    if let Err(error) = database
        .conn()
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
    {
        tracing::warn!(error = %error, "wal checkpoint during shutdown failed");
    }
}
