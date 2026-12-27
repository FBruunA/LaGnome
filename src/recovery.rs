//! Session-owned local desktop drafts. A live file lock distinguishes a second
//! window from a crashed instance without relying on process ids or timeouts.
use lagnome::{document::Document, model::Settings};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{self, Sender},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

struct Lease {
    lock: File,
    marker: PathBuf,
    project: PathBuf,
}

impl Lease {
    fn claim(root: &Path, resume: bool) -> io::Result<(Self, bool)> {
        fs::create_dir_all(root)?;
        if !root.symlink_metadata()?.is_dir() {
            return Err(ErrorKind::NotADirectory.into());
        }
        if resume {
            let mut candidates = Vec::new();
            for entry in fs::read_dir(root)?.flatten() {
                let marker = entry.path();
                let Some(stem) = marker
                    .file_stem()
                    .and_then(|v| v.to_str())
                    .and_then(|s| s.strip_prefix("draft-"))
                else {
                    continue;
                };
                if stem.len() != 12
                    || !stem.bytes().all(|c| c.is_ascii_alphanumeric())
                    || marker.extension().is_none_or(|v| v != "lock")
                    || !marker.symlink_metadata().is_ok_and(|m| m.is_file())
                {
                    continue;
                }
                let project = marker.with_extension("loom");
                let Ok(meta) = project.symlink_metadata() else {
                    continue;
                };
                if meta.is_file() {
                    candidates.push((meta.modified().ok(), marker, project));
                }
            }
            candidates.sort_by_key(|(time, ..)| std::cmp::Reverse(*time));
            for (_, marker, project) in candidates {
                if let Ok(lock) = OpenOptions::new().read(true).write(true).open(&marker)
                    && lock.try_lock().is_ok()
                    && project.symlink_metadata().is_ok_and(|m| m.is_file())
                {
                    return Ok((
                        Self {
                            lock,
                            marker,
                            project,
                        },
                        true,
                    ));
                }
            }
        }
        let tmp = tempfile::Builder::new()
            .prefix("draft-")
            .suffix(".lock")
            .rand_bytes(12)
            .tempfile_in(root)?;
        tmp.as_file().try_lock().map_err(io::Error::from)?;
        let (lock, marker) = tmp.keep().map_err(|e| e.error)?;
        let project = marker.with_extension("loom");
        if project.try_exists()? {
            return Err(ErrorKind::AlreadyExists.into());
        }
        Ok((
            Self {
                lock,
                marker,
                project,
            },
            false,
        ))
    }

    fn clear(&self) -> io::Result<()> {
        match fs::remove_file(&self.project) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }

    fn finish(self) {
        // Keep the marker as well if the project couldn't be removed.
        if self.clear().is_ok() {
            drop(self.lock);
            let _ = fs::remove_file(self.marker);
        }
    }
}

enum Update {
    Write(Arc<Document>, Box<Settings>),
    Clear,
    Finish,
    Detach,
    #[cfg(test)]
    Sync(Sender<()>),
}

pub(crate) struct Journal {
    tx: Sender<Update>,
    worker: Option<JoinHandle<()>>,
    pub(crate) restore: Option<PathBuf>,
}

impl Journal {
    pub(crate) fn start(
        root: &Path,
        resume: bool,
        warn: impl Fn() + Send + 'static,
    ) -> io::Result<Self> {
        let (lease, claimed) = Lease::claim(root, resume)?;
        let restore = claimed.then(|| lease.project.clone());
        let (tx, rx) = mpsc::channel();
        let worker = thread::Builder::new().name("draft".into()).spawn(move || {
            let mut warned = false;
            let mut next = None;
            while let Some(action) = next.take().or_else(|| rx.recv().ok()) {
                match action {
                    Update::Write(mut doc, mut settings) => {
                        // Collapse slider drags. A continuous gesture still leaves
                        // a checkpoint approximately once per second.
                        let deadline = Instant::now() + Duration::from_secs(1);
                        while Instant::now() < deadline {
                            match rx.recv_timeout(Duration::from_millis(100)) {
                                Ok(Update::Write(d, s)) => {
                                    doc = d;
                                    settings = s;
                                }
                                Ok(other) => {
                                    next = Some(other);
                                    break;
                                }
                                Err(_) => break,
                            }
                        }
                        if matches!(next, Some(Update::Clear | Update::Finish)) {
                            continue;
                        }
                        let ok = std::panic::catch_unwind(|| {
                            doc.save_project(&settings, &lease.project)
                        })
                        .is_ok_and(|r| r.is_ok());
                        if !ok && !warned {
                            warn();
                        }
                        warned = !ok;
                    }
                    Update::Clear => {
                        if lease.clear().is_err() && !warned {
                            warn();
                            warned = true;
                        }
                    }
                    Update::Finish => {
                        lease.finish();
                        return;
                    }
                    Update::Detach => {
                        // Keep the unreadable file exactly where it is for manual recovery.
                        drop(lease.lock);
                        let _ = fs::remove_file(lease.marker);
                        return;
                    }
                    #[cfg(test)]
                    Update::Sync(tx) => {
                        let _ = tx.send(());
                    }
                }
            }
            // Unexpected shutdown: leave the draft and unlocked marker together.
        })?;
        Ok(Self {
            tx,
            worker: Some(worker),
            restore,
        })
    }
    pub(crate) fn record(&self, doc: Arc<Document>, settings: Box<Settings>) {
        let _ = self.tx.send(Update::Write(doc, settings));
    }
    pub(crate) fn clear(&self) {
        let _ = self.tx.send(Update::Clear);
    }
    pub(crate) fn detach(&mut self) {
        let _ = self.tx.send(Update::Detach);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
    pub(crate) fn finish(&mut self) {
        let _ = self.tx.send(Update::Finish);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn flush(journal: &Journal) {
        let (tx, rx) = mpsc::channel();
        journal.tx.send(Update::Sync(tx)).unwrap();
        rx.recv_timeout(Duration::from_secs(8)).unwrap();
    }
    fn simulate_crash(mut journal: Journal) {
        drop(journal.tx);
        journal.worker.take().unwrap().join().unwrap();
    }
    #[test]
    fn only_a_crashed_session_can_be_reclaimed() {
        let dir = tempfile::tempdir().unwrap();
        let launch = || Journal::start(dir.path(), true, || panic!("draft failed")).unwrap();
        let current = launch();
        assert!(current.restore.is_none());
        let doc = Arc::new(Document::sample().unwrap());
        for width in 80..=86 {
            let mut s = doc.settings.clone();
            s.width = width as f64;
            s.black_outline = true;
            current.record(doc.clone(), Box::new(s));
        }
        flush(&current);
        let mut other = launch();
        assert!(
            other.restore.is_none(),
            "a live window's file must stay private"
        );
        other.finish();
        simulate_crash(current);
        let mut explicit = Journal::start(dir.path(), false, || {}).unwrap();
        assert!(explicit.restore.is_none());
        explicit.finish();
        let mut resumed = launch();
        let path = resumed.restore.clone().unwrap();
        let state = Document::open(&path).unwrap();
        assert_eq!(doc.image, state.image);
        assert!(state.settings.black_outline);
        assert_eq!(state.settings.width, 86.);
        resumed.clear();
        flush(&resumed);
        assert!(!path.exists());
        resumed.record(doc.clone(), Box::new(doc.settings.clone()));
        resumed.finish();
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }
    #[test]
    fn failed_recovery_preserves_the_original() {
        let dir = tempfile::tempdir().unwrap();
        let (lease, _) = Lease::claim(dir.path(), false).unwrap();
        let path = lease.project.clone();
        fs::write(&path, b"future project").unwrap();
        drop(lease);
        let mut resumed = Journal::start(dir.path(), true, || {}).unwrap();
        assert_eq!(resumed.restore, Some(path.clone()));
        resumed.detach();
        let mut next = Journal::start(dir.path(), true, || {}).unwrap();
        assert!(next.restore.is_none());
        next.finish();
        assert_eq!(fs::read(&path).unwrap(), b"future project");
    }
    #[test]
    fn bad_checkpoint_keeps_the_older_good_copy_and_warns() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, rx) = mpsc::channel();
        let journal = Journal::start(dir.path(), false, move || tx.send(()).unwrap()).unwrap();
        let doc = Arc::new(Document::sample().unwrap());
        journal.record(doc.clone(), Box::new(doc.settings.clone()));
        flush(&journal);
        let mut bad = doc.settings.clone();
        bad.width = f64::NAN;
        journal.record(doc.clone(), Box::new(bad));
        flush(&journal);
        assert!(rx.try_recv().is_ok());
        simulate_crash(journal);
        let mut resumed = Journal::start(dir.path(), true, || {}).unwrap();
        assert_eq!(
            Document::open(resumed.restore.as_ref().unwrap())
                .unwrap()
                .settings
                .width,
            doc.settings.width
        );
        resumed.finish();
    }
}
