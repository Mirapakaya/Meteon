//! Off-UI-thread incremental save worker with 500 ms debounce and explicit flush.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use meteon_core::{
    editor::BlockDoc,
    model::PageId,
    repository::{WorkspaceSnapshot, save_dirty_workspace},
};

const DEBOUNCE: Duration = Duration::from_millis(500);

#[derive(Clone)]
pub struct PendingBatch {
    pub vault_dir: PathBuf,
    pub snapshot: WorkspaceSnapshot,
    pub docs: BTreeMap<PageId, BlockDoc>,
    pub dirty_pages: BTreeSet<PageId>,
    pub deleted_files: BTreeSet<String>,
    pub write_meta: bool,
}

enum Msg {
    Schedule(Box<PendingBatch>),
    Flush(Sender<Result<(), String>>),
}

pub struct SaveWorker {
    tx: Sender<Msg>,
    errors: Arc<Mutex<Vec<String>>>,
}

impl SaveWorker {
    pub fn spawn() -> Self {
        let (tx, rx): (Sender<Msg>, Receiver<Msg>) = mpsc::channel();
        let errors: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let err_bg = Arc::clone(&errors);

        thread::Builder::new()
            .name("meteon-save-worker".into())
            .spawn(move || worker_loop(rx, err_bg))
            .expect("spawn save worker thread");

        Self { tx, errors }
    }

    pub fn schedule(&self, batch: PendingBatch) {
        let _ = self.tx.send(Msg::Schedule(Box::new(batch)));
    }

    /// Block briefly until any pending debounced batch is safely synced to disk.
    pub fn flush(&self) -> Result<(), String> {
        let (rtx, rrx) = mpsc::channel();
        self.tx
            .send(Msg::Flush(rtx))
            .map_err(|e| format!("Save worker unavailable: {e}"))?;
        rrx.recv()
            .unwrap_or_else(|e| Err(format!("Save flush interrupted: {e}")))
    }

    pub fn has_error(&self) -> bool {
        self.errors.lock().map(|v| !v.is_empty()).unwrap_or(false)
    }

    pub fn take_last_error(&self) -> Option<String> {
        self.errors.lock().ok().and_then(|mut v| v.pop())
    }
}

fn merge_batch(acc: &mut Option<PendingBatch>, next: PendingBatch) {
    match acc {
        Some(existing) if existing.vault_dir == next.vault_dir => {
            existing.snapshot = next.snapshot;
            for (k, v) in next.docs {
                existing.docs.insert(k, v);
            }
            existing.dirty_pages.extend(next.dirty_pages);
            existing.deleted_files.extend(next.deleted_files);
            existing.write_meta |= next.write_meta;
        }
        _ => *acc = Some(next),
    }
}

fn flush_batch(batch: PendingBatch) -> Result<(), String> {
    let dirty: Vec<PageId> = batch.dirty_pages.into_iter().collect();
    let deleted: Vec<String> = batch.deleted_files.into_iter().collect();
    save_dirty_workspace(
        &batch.vault_dir,
        &batch.snapshot,
        &batch.docs,
        &dirty,
        &deleted,
        batch.write_meta,
    )
    .map_err(|e| e.to_string())
}

fn worker_loop(rx: Receiver<Msg>, errors: Arc<Mutex<Vec<String>>>) {
    let mut pending: Option<PendingBatch> = None;
    loop {
        if pending.is_none() {
            match rx.recv() {
                Ok(Msg::Schedule(batch)) => merge_batch(&mut pending, *batch),
                Ok(Msg::Flush(reply)) => {
                    let _ = reply.send(Ok(()));
                }
                Err(_) => break,
            }
        } else {
            match rx.recv_timeout(DEBOUNCE) {
                Ok(Msg::Schedule(batch)) => merge_batch(&mut pending, *batch),
                Ok(Msg::Flush(reply)) => {
                    let res = if let Some(b) = pending.take() {
                        flush_batch(b)
                    } else {
                        Ok(())
                    };
                    if let Err(ref e) = res
                        && let Ok(mut guard) = errors.lock()
                    {
                        guard.push(e.clone());
                    }
                    let _ = reply.send(res);
                }
                Err(RecvTimeoutError::Timeout) => {
                    if let Some(b) = pending.take()
                        && let Err(e) = flush_batch(b)
                        && let Ok(mut guard) = errors.lock()
                    {
                        guard.push(e);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => {
                    if let Some(b) = pending.take() {
                        let _ = flush_batch(b);
                    }
                    break;
                }
            }
        }
    }
}
