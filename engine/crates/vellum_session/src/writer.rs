//! `ReplayWriter`: writes a game's replay file on a thread of its own, so that the game thread
//! never waits on the disk before it shows the player a view.
//!
//! The game thread serialises the replay at each decision and hands the bytes over with
//! [`ReplayWriter::submit`]. The writer keeps only the newest file it was handed: a burst of
//! decisions made while a write is in progress is written once, as its last decision. A write
//! that fails is journaled ([`journal::write_failed`]) and is not retried on its own. The file
//! stays pending until the next decision submits a newer one, which replaces it and is tried.
//! On Windows, a rename refused because another program has the file open is first tried again for
//! about half a second ([`rename_when_free`]).
//!
//! Each save keeps [`GENERATIONS`] rolling generations on disk (`<name>.json`, `<name>.1.json`
//! and `<name>.2.json`). Each write stages the new bytes to `<name>.partial`, fsyncs the file,
//! rotates any existing generations, renames the partial file into place, and fsyncs the folder
//! so that a crash or power loss never leaves a save half written.
//!
//! Between flushes the file on disk can be behind what the player sees by every decision made
//! since the write in progress began: usually one, and several when the disk is slow. A process
//! killed in that window resumes the game at the last decision written, and the player answers
//! the later ones again. [`ReplayWriter::flush`] closes the window: the game calls it at its end and
//! when its thread ends. Dropping a session closes the writer to new submissions before
//! flushing, unless a pending concession still needs to save its result. A suspended phone
//! needs nothing more, because the writer writes each submitted file at once.

use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use vellum_threads::{Handle, spawn_named};

use crate::journal;
use crate::ledger::{FinishedGame, Ledger};

/// How many rolling generations of each save the writer keeps: `<name>.json` (0), `<name>.1.json`
/// (1) and `<name>.2.json` (2).
pub const GENERATIONS: usize = 3;

/// The name of the thread each game's writer runs on.
const THREAD: &str = "replay writer";

/// File-system operations the rolling save writer uses, behind a trait so unit tests can verify
/// rotation and fsyncs without depending on the host file system.
pub(crate) trait Disk: Send {
    fn create_dir_all(&mut self, dir: &Path) -> io::Result<()>;
    fn exists(&mut self, path: &Path) -> bool;
    fn read(&mut self, path: &Path) -> Option<Vec<u8>>;
    fn write_synced(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()>;
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()>;
}

/// The real file system.
struct RealDisk;

impl Disk for RealDisk {
    fn create_dir_all(&mut self, dir: &Path) -> io::Result<()> {
        std::fs::create_dir_all(dir)
    }

    fn exists(&mut self, path: &Path) -> bool {
        path.exists()
    }

    fn read(&mut self, path: &Path) -> Option<Vec<u8>> {
        std::fs::read(path).ok()
    }

    fn write_synced(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut file = std::fs::File::create(path)?;
        file.write_all(bytes)?;
        file.sync_all()
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        if cfg!(windows) {
            rename_when_free(|| std::fs::rename(from, to))
        } else {
            std::fs::rename(from, to)
        }
    }

    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        #[cfg(unix)]
        {
            std::fs::File::open(dir)?.sync_all()?;
        }
        #[cfg(not(unix))]
        let _ = dir;
        Ok(())
    }
}

/// The longest pause between two tries of a refused rename. The pauses double from 1 ms.
const LONGEST_PAUSE: Duration = Duration::from_millis(256);

/// Calls `rename` until it does anything but refuse access, or the pauses run out. Windows can
/// refuse to rename a file while another program, such as a virus scanner, is reading it, which
/// is over in moments.
fn rename_when_free(mut rename: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    let mut pause = Duration::from_millis(1);
    loop {
        match rename() {
            Err(error)
                if error.kind() == io::ErrorKind::PermissionDenied && pause <= LONGEST_PAUSE =>
            {
                std::thread::sleep(pause);
                pause *= 2;
            }
            result => return result,
        }
    }
}

/// The path of generation `generation` of the primary save at `base`: `0` is `base` itself
/// (`<name>.json`), `1` is `<name>.1.json`, `2` is `<name>.2.json`.
pub(crate) fn generation_path(base: &Path, generation: usize) -> PathBuf {
    if generation == 0 {
        return base.to_owned();
    }
    let mut name = base.file_stem().unwrap_or_default().to_os_string();
    name.push(format!(".{generation}"));
    if let Some(ext) = base.extension() {
        name.push(".");
        name.push(ext);
    }
    base.with_file_name(name)
}

/// Splits a `.json` save path into its primary save path (`<name>.json`) and its generation
/// index (`0` for `<name>.json`, `1` for `<name>.1.json`, `2` for `<name>.2.json`). Returns
/// `None` for non-`.json` paths, and for the copy of a save kept before a rewind
/// (`<name>.before-<n>.json`, [`crate::Sessions::rewind`]), which is no save of its own.
pub(crate) fn split_generation(path: &Path) -> Option<(PathBuf, usize)> {
    if path.extension()? != "json" {
        return None;
    }
    let stem = path.file_stem()?.to_str()?;
    if stem
        .rsplit_once(".before-")
        .is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    for generation in 1..GENERATIONS {
        if let Some(base_stem) = stem.strip_suffix(&format!(".{generation}"))
            && !base_stem.is_empty()
        {
            let base = path.with_file_name(format!("{base_stem}.json"));
            return Some((base, generation));
        }
    }
    Some((path.to_owned(), 0))
}

/// Whether `path` is a rolling backup generation (`.1.json` or `.2.json`) rather than a primary
/// save file.
pub fn is_backup_generation(path: &Path) -> bool {
    split_generation(path).is_some_and(|(_, generation)| generation > 0)
}

/// Removes any rolling backup generations (`.1.json`, `.2.json`) for the primary save at `base`
/// and fsyncs the folder on Unix. Missing generations are ignored.
pub(crate) fn clear_backup_generations(base: &Path) -> io::Result<()> {
    #[cfg(unix)]
    let mut removed = false;
    for generation in 1..GENERATIONS {
        let backup = generation_path(base, generation);
        match std::fs::remove_file(&backup) {
            Ok(()) => {
                #[cfg(unix)]
                {
                    removed = true;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    #[cfg(unix)]
    if removed && let Some(dir) = base.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        std::fs::File::open(dir)?.sync_all()?;
    }
    Ok(())
}

/// Writes `bytes` to `path` atomically, rotating up to [`GENERATIONS`] previous versions
/// (`<name>.json` -> `<name>.1.json` -> `<name>.2.json`) and fsyncing both the staged file and
/// its folder.
pub(crate) fn write_rolling(disk: &mut dyn Disk, path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().filter(|dir| !dir.as_os_str().is_empty());
    if let Some(dir) = parent {
        disk.create_dir_all(dir)?;
    }
    let partial = path.with_extension("partial");
    disk.write_synced(&partial, bytes)?;
    // Skip rotation when rewriting identical bytes (for example, resuming without a new decision)
    // so repeated launches do not push real prior decisions out of `.1.json` and `.2.json`.
    if disk.exists(path) && disk.read(path).as_deref() != Some(bytes) {
        for generation in (1..GENERATIONS).rev() {
            let from = generation_path(path, generation - 1);
            let to = generation_path(path, generation);
            if disk.exists(&from) {
                disk.rename(&from, &to)?;
            }
        }
    }
    disk.rename(&partial, path)?;
    if let Some(dir) = parent {
        disk.sync_dir(dir)?;
    }
    Ok(())
}

/// A handle on one game's replay writer. Clones share the writer; the last one to drop writes
/// what is pending and waits for the thread to end.
#[derive(Clone)]
pub(crate) struct ReplayWriter {
    owner: Arc<Owner>,
}

/// Owns the thread, so that dropping the last handle stops and joins it.
struct Owner {
    queue: Arc<Queue>,
    thread: Mutex<Option<Handle<()>>>,
}

/// What the game thread and the writer thread share.
struct Queue {
    state: Mutex<Pending>,
    /// Signalled when a file is submitted, a write ends or the writer closes.
    changed: Condvar,
}

#[derive(Default)]
struct Pending {
    /// The newest file submitted and not yet written. A file whose write failed stays here
    /// until a newer one replaces it.
    item: Option<Write>,
    /// How many files have been submitted.
    submitted: u64,
    /// The number, counted as `submitted` counts, of the newest file the thread has tried to
    /// write, whether or not the write succeeded.
    tried: u64,
    /// Whether the newest tried write succeeded.
    written: bool,
    /// Rejects new submissions and lets the writer exit after it has tried its pending write.
    closed: bool,
    /// Set when the thread has ended, so that a flush never waits on a thread that is gone.
    ended: bool,
}

struct Write {
    path: PathBuf,
    bytes: Vec<u8>,
    completion: Option<(Arc<Ledger>, FinishedGame)>,
}

impl Write {
    fn save(&self, disk: &mut dyn Disk) -> io::Result<()> {
        if let Some(dir) = self.path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
            disk.create_dir_all(dir)?;
        }
        let mut save_replay = || write_rolling(disk, &self.path, &self.bytes);
        match &self.completion {
            Some((ledger, game)) => ledger.save_finished(&self.path, game, save_replay),
            None => save_replay(),
        }
    }
}

impl Queue {
    fn lock(&self) -> MutexGuard<'_, Pending> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn close(&self) {
        self.lock().closed = true;
        self.changed.notify_all();
    }
}

impl ReplayWriter {
    /// Starts a writer that writes each file to the file system with rolling generations.
    pub(crate) fn start() -> ReplayWriter {
        ReplayWriter::with_disk(Box::new(RealDisk))
    }

    /// Starts a writer that performs its file-system operations through `disk`.
    pub(crate) fn with_disk(disk: Box<dyn Disk>) -> ReplayWriter {
        let queue = Arc::new(Queue {
            state: Mutex::new(Pending {
                written: true,
                ..Pending::default()
            }),
            changed: Condvar::new(),
        });
        let thread = {
            let queue = Arc::clone(&queue);
            spawn_named(THREAD, move || write_each(&queue, disk))
        };
        ReplayWriter {
            owner: Arc::new(Owner {
                queue,
                thread: Mutex::new(Some(thread)),
            }),
        }
    }

    /// Queues a write and its ledger completion, if any, in place of any file still pending.
    /// Returns false if the writer closed.
    pub(crate) fn submit(
        &self,
        path: &Path,
        bytes: Vec<u8>,
        completion: Option<(Arc<Ledger>, FinishedGame)>,
    ) -> bool {
        let queue = &self.owner.queue;
        let mut pending = queue.lock();
        if pending.closed {
            return false;
        }
        pending.item = Some(Write {
            path: path.to_owned(),
            bytes,
            completion,
        });
        pending.submitted += 1;
        queue.changed.notify_all();
        true
    }

    /// Waits until the newest file submitted so far has been written or has failed once, and
    /// returns whether it was written. True when nothing was ever submitted.
    pub(crate) fn flush(&self) -> bool {
        let queue = &self.owner.queue;
        let mut pending = queue.lock();
        let target = pending.submitted;
        while pending.tried < target && !pending.ended {
            pending = queue
                .changed
                .wait(pending)
                .unwrap_or_else(PoisonError::into_inner);
        }
        pending.tried >= target && pending.written
    }

    /// Refuses new submissions. The writer still processes any queued write.
    pub(crate) fn seal(&self) {
        self.owner.queue.close();
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        self.queue.close();
        let thread = self
            .thread
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(thread) = thread
            && thread.join().is_err()
        {
            journal::error(
                "session",
                "the replay writer panicked",
                serde_json::json!(null),
            );
        }
    }
}

/// Marks the writer ended when its thread ends, even by a panic, and wakes any flush.
struct Ended<'a>(&'a Queue);

impl Drop for Ended<'_> {
    fn drop(&mut self) {
        self.0.lock().ended = true;
        self.0.changed.notify_all();
    }
}

/// The writer thread: writes each newest submitted file until the queue closes.
fn write_each(queue: &Queue, mut disk: Box<dyn Disk>) {
    let _ended = Ended(queue);
    loop {
        let (number, item) = {
            let mut pending = queue.lock();
            loop {
                if pending.tried < pending.submitted
                    && let Some(item) = pending.item.take()
                {
                    break (pending.submitted, item);
                }
                if pending.closed {
                    return;
                }
                pending = queue
                    .changed
                    .wait(pending)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        };
        let result = item.save(disk.as_mut());
        if let Err(error) = &result {
            journal::write_failed_io("replay", Some(&item.path), error);
        }
        let mut pending = queue.lock();
        // A failed file stays pending, unless a newer one arrived while it was being written.
        if result.is_err() && pending.item.is_none() {
            pending.item = Some(item);
        }
        pending.tried = number;
        pending.written = result.is_ok();
        queue.changed.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::mpsc::channel;

    use super::*;

    type Calls = Arc<Mutex<Vec<(PathBuf, Vec<u8>)>>>;

    /// An in-memory `Disk` that records every operation, including file and folder fsyncs.
    #[derive(Default)]
    struct MemoryDisk {
        files: BTreeMap<PathBuf, Vec<u8>>,
        ops: Vec<Op>,
        fail_next_write: bool,
    }

    #[derive(Debug, PartialEq, Eq)]
    enum Op {
        CreateDir(PathBuf),
        WriteSynced(PathBuf, Vec<u8>),
        Rename(PathBuf, PathBuf),
        SyncDir(PathBuf),
    }

    impl Disk for MemoryDisk {
        fn create_dir_all(&mut self, dir: &Path) -> io::Result<()> {
            self.ops.push(Op::CreateDir(dir.to_owned()));
            Ok(())
        }

        fn exists(&mut self, path: &Path) -> bool {
            self.files.contains_key(path)
        }

        fn read(&mut self, path: &Path) -> Option<Vec<u8>> {
            self.files.get(path).cloned()
        }

        fn write_synced(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
            if self.fail_next_write {
                self.fail_next_write = false;
                return Err(io::Error::other("the disk is full"));
            }
            self.files.insert(path.to_owned(), bytes.to_vec());
            self.ops
                .push(Op::WriteSynced(path.to_owned(), bytes.to_vec()));
            Ok(())
        }

        fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
            let bytes = self
                .files
                .remove(from)
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "missing"))?;
            self.files.insert(to.to_owned(), bytes);
            self.ops.push(Op::Rename(from.to_owned(), to.to_owned()));
            Ok(())
        }

        fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
            self.ops.push(Op::SyncDir(dir.to_owned()));
            Ok(())
        }
    }

    /// A `Disk` wrapper for testing queue coalescing and retries on the writer thread.
    struct HookDisk<F>(F);

    impl<F: FnMut(&Path, &[u8]) -> io::Result<()> + Send> Disk for HookDisk<F> {
        fn create_dir_all(&mut self, _dir: &Path) -> io::Result<()> {
            Ok(())
        }

        fn exists(&mut self, _path: &Path) -> bool {
            false
        }

        fn read(&mut self, _path: &Path) -> Option<Vec<u8>> {
            None
        }

        fn write_synced(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
            (self.0)(&path.with_extension("json"), bytes)
        }

        fn rename(&mut self, _from: &Path, _to: &Path) -> io::Result<()> {
            Ok(())
        }

        fn sync_dir(&mut self, _dir: &Path) -> io::Result<()> {
            Ok(())
        }
    }

    fn path(n: u8) -> PathBuf {
        PathBuf::from(format!("{n}.json"))
    }

    #[test]
    fn write_rolling_keeps_three_generations_and_fsyncs_file_and_folder() {
        let mut disk = MemoryDisk::default();
        let save = PathBuf::from("replays/1000-1.json");
        let gen1 = PathBuf::from("replays/1000-1.1.json");
        let gen2 = PathBuf::from("replays/1000-1.2.json");
        let partial = PathBuf::from("replays/1000-1.partial");
        let dir = PathBuf::from("replays");

        write_rolling(&mut disk, &save, b"v1").unwrap();
        assert_eq!(disk.files.get(&save).map(Vec::as_slice), Some(&b"v1"[..]));
        assert!(!disk.files.contains_key(&gen1));
        assert!(!disk.files.contains_key(&gen2));
        assert_eq!(
            disk.ops,
            [
                Op::CreateDir(dir.clone()),
                Op::WriteSynced(partial.clone(), b"v1".to_vec()),
                Op::Rename(partial.clone(), save.clone()),
                Op::SyncDir(dir.clone()),
            ],
            "first write stages, fsyncs file, renames, and fsyncs folder"
        );

        disk.ops.clear();
        write_rolling(&mut disk, &save, b"v2").unwrap();
        assert_eq!(disk.files.get(&save).map(Vec::as_slice), Some(&b"v2"[..]));
        assert_eq!(disk.files.get(&gen1).map(Vec::as_slice), Some(&b"v1"[..]));
        assert!(!disk.files.contains_key(&gen2));
        assert_eq!(
            disk.ops,
            [
                Op::CreateDir(dir.clone()),
                Op::WriteSynced(partial.clone(), b"v2".to_vec()),
                Op::Rename(save.clone(), gen1.clone()),
                Op::Rename(partial.clone(), save.clone()),
                Op::SyncDir(dir.clone()),
            ]
        );

        disk.ops.clear();
        write_rolling(&mut disk, &save, b"v3").unwrap();
        assert_eq!(disk.files.get(&save).map(Vec::as_slice), Some(&b"v3"[..]));
        assert_eq!(disk.files.get(&gen1).map(Vec::as_slice), Some(&b"v2"[..]));
        assert_eq!(disk.files.get(&gen2).map(Vec::as_slice), Some(&b"v1"[..]));
        assert_eq!(
            disk.ops,
            [
                Op::CreateDir(dir.clone()),
                Op::WriteSynced(partial.clone(), b"v3".to_vec()),
                Op::Rename(gen1.clone(), gen2.clone()),
                Op::Rename(save.clone(), gen1.clone()),
                Op::Rename(partial.clone(), save.clone()),
                Op::SyncDir(dir.clone()),
            ]
        );

        disk.ops.clear();
        write_rolling(&mut disk, &save, b"v4").unwrap();
        assert_eq!(disk.files.get(&save).map(Vec::as_slice), Some(&b"v4"[..]));
        assert_eq!(disk.files.get(&gen1).map(Vec::as_slice), Some(&b"v3"[..]));
        assert_eq!(disk.files.get(&gen2).map(Vec::as_slice), Some(&b"v2"[..]));
        assert!(disk.ops.contains(&Op::SyncDir(dir.clone())));

        // Rewriting identical bytes does not rotate and push older generations out.
        disk.ops.clear();
        write_rolling(&mut disk, &save, b"v4").unwrap();
        assert_eq!(disk.files.get(&save).map(Vec::as_slice), Some(&b"v4"[..]));
        assert_eq!(disk.files.get(&gen1).map(Vec::as_slice), Some(&b"v3"[..]));
        assert_eq!(disk.files.get(&gen2).map(Vec::as_slice), Some(&b"v2"[..]));

        // If the primary save was moved aside, writing again restores it without shifting `.1.json`.
        disk.files.remove(&save);
        disk.ops.clear();
        write_rolling(&mut disk, &save, b"v5").unwrap();
        assert_eq!(disk.files.get(&save).map(Vec::as_slice), Some(&b"v5"[..]));
        assert_eq!(disk.files.get(&gen1).map(Vec::as_slice), Some(&b"v3"[..]));
        assert_eq!(disk.files.get(&gen2).map(Vec::as_slice), Some(&b"v2"[..]));
    }

    #[test]
    fn a_rename_refused_while_the_file_is_open_is_tried_again() {
        let refused = || Err(io::Error::from(io::ErrorKind::PermissionDenied));
        let mut tries = 0;
        let renamed = rename_when_free(|| {
            tries += 1;
            if tries < 3 { refused() } else { Ok(()) }
        });
        assert!(renamed.is_ok());
        assert_eq!(tries, 3);

        let mut tries = 0;
        let full = rename_when_free(|| {
            tries += 1;
            Err(io::Error::from(io::ErrorKind::StorageFull))
        });
        assert_eq!(full.unwrap_err().kind(), io::ErrorKind::StorageFull);
        assert_eq!(tries, 1, "another error is not retried");

        let kept_open = rename_when_free(refused);
        assert_eq!(
            kept_open.unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
    }

    #[test]
    fn the_writer_coalesces_retries_at_the_next_submit_and_flushes() {
        // Ten files submitted while a write is in progress are written once, as the newest.
        let calls: Calls = Arc::default();
        let (entered, has_entered) = channel();
        let (release, released) = channel::<()>();
        let writer = {
            let calls = Arc::clone(&calls);
            let mut first = Some((entered, released));
            ReplayWriter::with_disk(Box::new(HookDisk(move |path: &Path, bytes: &[u8]| {
                if let Some((entered, released)) = first.take() {
                    entered.send(()).unwrap();
                    released.recv().unwrap();
                }
                calls
                    .lock()
                    .unwrap()
                    .push((path.to_owned(), bytes.to_vec()));
                Ok(())
            })))
        };
        assert!(writer.flush(), "nothing submitted, nothing to wait for");
        writer.submit(&path(0), vec![0], None);
        has_entered.recv().unwrap();
        for n in 1..=10 {
            writer.submit(&path(n), vec![n], None);
        }
        release.send(()).unwrap();
        assert!(writer.flush());
        assert_eq!(
            *calls.lock().unwrap(),
            [(path(0), vec![0]), (path(10), vec![10])],
            "flush returns after the newest file is written"
        );

        // A failed write stays pending, is not retried by itself, and the next submit replaces
        // it and is tried.
        let calls: Calls = Arc::default();
        let writer = {
            let calls = Arc::clone(&calls);
            ReplayWriter::with_disk(Box::new(HookDisk(move |path: &Path, bytes: &[u8]| {
                let mut calls = calls.lock().unwrap();
                calls.push((path.to_owned(), bytes.to_vec()));
                if calls.len() == 1 {
                    Err(io::Error::other("the disk is full"))
                } else {
                    Ok(())
                }
            })))
        };
        writer.submit(&path(1), vec![1], None);
        assert!(!writer.flush(), "the write failed");
        {
            let pending = writer.owner.queue.lock();
            let item = pending
                .item
                .as_ref()
                .expect("the failed file stays pending");
            assert_eq!((&item.path, &item.bytes), (&path(1), &vec![1]));
        }
        assert!(!writer.flush(), "a second flush does not retry it");
        assert_eq!(calls.lock().unwrap().len(), 1);
        writer.submit(&path(2), vec![2], None);
        assert!(writer.flush());
        assert_eq!(
            *calls.lock().unwrap(),
            [(path(1), vec![1]), (path(2), vec![2])]
        );
        assert!(writer.owner.queue.lock().item.is_none());
    }
}
