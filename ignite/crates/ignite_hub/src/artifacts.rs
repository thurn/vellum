//! The hub's build artifacts: one file per artifact in `artifacts/` beside the database, named
//! as uploaded (`ignite_core::protocol::artifacts`). Unlike attachments, artifacts have no rows:
//! the directory is the whole record, and a file's modification time says when it was uploaded.
//!
//! An artifact can be over a gigabyte, so an upload is streamed from the request into a
//! temporary file in the same directory and renamed into place, and a download is streamed from
//! the file. A reader never sees half a file. Upkeep ([`ArtifactFiles::tidy`]) keeps the newest
//! [`KEEP_PER_KIND`] artifacts of each kind and deletes temporary files an upload left behind.
//! With `[hub.mirror]` set, each stored artifact is also copied out by [`mirror`], and
//! `[hub] artifact_keep` caps how many of a kind a store keeps.

pub mod mirror;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::UNIX_EPOCH;

use ignite_core::config::MirrorConfig;
use ignite_core::protocol::artifacts::{Artifact, KEEP_PER_KIND, artifact_kind, filesystem_full};
use ignite_core::protocol::attachments::size_text;
use ignite_core::time::Timestamp;
use ignite_os::system::disk_free_bytes;

/// Numbers the temporary files of uploads in flight, so two at once never share one.
static UPLOADS: AtomicU64 = AtomicU64::new(0);

/// The prefix of an upload's temporary file. No artifact name starts with a dot.
const TEMPORARY: &str = ".upload-";

/// How old a temporary file must be before upkeep deletes it. An upload in flight writes to its
/// file continuously, so its modification time stays recent.
const ABANDONED_SECONDS: f64 = 3_600.0;

/// One upload currently streaming into a temporary file in `dir`.
#[derive(Clone, Debug)]
struct ActiveUpload {
    /// Target artifact name (already validated by `artifact_kind`).
    name: String,
    /// Declared `Content-Length`, when the request sent one.
    declared_bytes: Option<u64>,
}

/// Active uploads keyed by their temporary filename (`.upload-<pid>-<n>`).
#[derive(Debug, Default)]
struct InFlight {
    uploads: BTreeMap<String, ActiveUpload>,
}

/// Removes an upload's in-flight entry and deletes its temporary file if `write` returns early
/// or panics before committing the rename.
struct InFlightGuard {
    state: Arc<Mutex<InFlight>>,
    temp_name: String,
    temporary: PathBuf,
    active: bool,
}

impl InFlightGuard {
    fn disarm(&mut self, state: &mut InFlight) {
        if self.active {
            state.uploads.remove(&self.temp_name);
            self.active = false;
        }
    }
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        if self.active {
            let _ = fs::remove_file(&self.temporary);
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            state.uploads.remove(&self.temp_name);
            self.active = false;
        }
    }
}

/// The directory of artifact files and the budget their total must stay under.
#[derive(Clone, Debug)]
pub struct ArtifactFiles {
    dir: PathBuf,
    budget: u64,
    measure_space: fn(&Path) -> io::Result<u64>,
    mirror: Option<mirror::Mirror>,
    /// Whether `[hub.mirror]` is configured. The HTTP server leaves running the mirror command to
    /// upkeep, which knows the repository checkout, so it sets this without attaching a [`Mirror`]
    /// so uploads can still evict already-mirrored packs when the disk is short.
    mirror_configured: bool,
    /// How many artifacts of a kind to keep, by kind (`[hub] artifact_keep`).
    keep: BTreeMap<String, u32>,
    /// Uploads currently streaming into temporary files in `dir`, shared across clones so
    /// concurrent admissions coordinate on budget and disk space.
    state: Arc<Mutex<InFlight>>,
}

/// Why an upload was not stored.
#[derive(Debug)]
pub enum Refused {
    /// The upload exceeds either the artifact budget or the filesystem's capacity.
    Full(String),
    /// The body ended before its `Content-Length`.
    Short {
        expected: u64,
        received: u64,
    },
    Io(io::Error),
}

impl From<io::Error> for Refused {
    fn from(error: io::Error) -> Refused {
        match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => {
                Refused::Full(format!("artifact filesystem is full: {error}"))
            }
            _ => Refused::Io(error),
        }
    }
}

impl ArtifactFiles {
    pub fn new(dir: PathBuf, budget: u64) -> ArtifactFiles {
        ArtifactFiles {
            dir,
            budget,
            measure_space: disk_free_bytes,
            mirror: None,
            mirror_configured: false,
            keep: BTreeMap::new(),
            state: Arc::default(),
        }
    }

    fn lock_state(&self) -> MutexGuard<'_, InFlight> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Copies each stored artifact out with `config`'s command, run in `root`.
    #[must_use]
    pub fn with_mirror(mut self, config: &MirrorConfig, root: &Path) -> ArtifactFiles {
        self.mirror = Some(mirror::Mirror::new(config, root));
        self.mirror_configured = true;
        self
    }

    /// Records whether `[hub.mirror]` is configured without attaching a mirror runner, so uploads
    /// can evict already-mirrored packs when the disk is short.
    #[must_use]
    pub fn with_mirror_configured(mut self, configured: bool) -> ArtifactFiles {
        self.mirror_configured = configured;
        self
    }

    /// Keeps only the newest `keep[kind]` artifacts of each kind it names, after each upload.
    #[must_use]
    pub fn with_keep(mut self, keep: BTreeMap<String, u32>) -> ArtifactFiles {
        self.keep = keep;
        self
    }

    /// Uses a supplied filesystem measurement, so tests can exercise a full volume.
    #[must_use]
    pub fn with_space_probe(mut self, measure: fn(&Path) -> io::Result<u64>) -> ArtifactFiles {
        self.measure_space = measure;
        self
    }

    /// Starts mirroring every artifact that has no marker, in the background, unless a run is
    /// in progress. Upkeep calls this on every pass, which retries a failed artifact.
    pub fn mirror_pending(&self) {
        if let Some(mirror) = &self.mirror {
            mirror.start(&self.dir);
        }
    }

    /// Blocks until the background mirror run, if any, has finished.
    pub fn wait_for_mirror(&self) {
        if let Some(mirror) = &self.mirror {
            mirror.wait();
        }
    }

    /// Deletes the file `name` and its mirror marker; a missing file is not an error.
    fn remove(&self, name: &str) -> io::Result<()> {
        for file in [name.to_owned(), mirror::marker(name)] {
            match fs::remove_file(self.dir.join(file)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }

    /// The artifacts of `kind` past the newest `keep` that `[hub] artifact_keep` allows, other
    /// than `except`, oldest last. Empty for a kind the setting does not name.
    fn past_keep_unlocked(&self, kind: &str, keep: usize, except: &str) -> io::Result<Vec<String>> {
        if !self.keep.contains_key(kind) {
            return Ok(Vec::new());
        }
        let mut artifacts: Vec<Artifact> = self
            .list_unlocked()?
            .into_iter()
            .filter(|artifact| artifact_kind(&artifact.name) == Some(kind))
            .filter(|artifact| artifact.name != except)
            .collect();
        artifacts.sort_by(|a, b| (b.modified, &b.name).cmp(&(a.modified, &a.name)));
        Ok(artifacts
            .into_iter()
            .skip(keep)
            .map(|artifact| artifact.name)
            .collect())
    }

    /// Deletes the oldest artifacts of `kind` past what `[hub] artifact_keep` allows.
    fn keep_newest_unlocked(&self, kind: &str) -> io::Result<()> {
        let keep = self.keep.get(kind).map_or(0, |keep| *keep as usize);
        for name in self.past_keep_unlocked(kind, keep, "")? {
            self.remove(&name)?;
        }
        Ok(())
    }

    /// Makes `short` more bytes of disk for an upload of `incoming` by deleting, ahead of the
    /// upload, artifacts that `[hub] artifact_keep` would delete after it. Only mirrored ones
    /// go, since downloads still find those at the mirror if the upload then fails, and none
    /// goes unless together they are large enough. Returns whether any was deleted.
    fn evict_mirrored_unlocked(&self, incoming: &str, short: u64) -> io::Result<bool> {
        let Some(kind) = artifact_kind(incoming).filter(|_| self.mirror_configured) else {
            return Ok(false);
        };
        let Some(keep) = self.keep.get(kind) else {
            return Ok(false);
        };
        // The incoming artifact takes one of the kept places.
        let older = (*keep as usize).saturating_sub(1);
        let mut names = self.past_keep_unlocked(kind, older, incoming)?;
        names.retain(|name| self.dir.join(mirror::marker(name)).exists());
        let mut bytes = 0u64;
        for name in &names {
            bytes = bytes.saturating_add(fs::metadata(self.dir.join(name))?.len());
        }
        if bytes < short {
            return Ok(false);
        }
        for name in &names {
            self.remove(name)?;
        }
        Ok(true)
    }

    fn budget_full(&self, others: u64) -> Refused {
        Refused::Full(format!(
            "artifact storage is full: the other artifacts total {} and the budget \
             (`[hub] artifact_budget_gb`) is {}",
            size_text(others),
            size_text(self.budget)
        ))
    }

    /// Computes `(others_budget_bytes, other_in_flight_remaining_disk_bytes)` for an upload of
    /// `target_name`. An in-flight replacement (same name or `[hub] artifact_keep` rotation)
    /// cannot survive alongside the outgoing version(s) it replaces, so unrelated uploads are
    /// charged only the worst-case surviving permanent bytes rather than both copies at once.
    /// Untracked files on disk (such as abandoned temporary files from another process) are
    /// still charged in full.
    fn account_others(
        &self,
        state: &InFlight,
        target_name: &str,
        exclude_temp: Option<&str>,
    ) -> io::Result<(u64, u64)> {
        let entries = self.entries()?;
        let mut stored_by_kind: BTreeMap<&str, Vec<&Artifact>> = BTreeMap::new();
        let mut on_disk_temp: BTreeMap<&str, u64> = BTreeMap::new();
        let mut untracked = 0u64;

        for entry in &entries {
            if state.uploads.contains_key(&entry.name) {
                on_disk_temp.insert(entry.name.as_str(), entry.bytes);
            } else if let Some(kind) = artifact_kind(&entry.name) {
                stored_by_kind.entry(kind).or_default().push(entry);
            } else {
                untracked = untracked.saturating_add(entry.bytes);
            }
        }
        for artifacts in stored_by_kind.values_mut() {
            artifacts.sort_by(|a, b| (b.modified, &b.name).cmp(&(a.modified, &a.name)));
        }

        let mut in_flight_by_kind: BTreeMap<&str, BTreeMap<&str, u64>> = BTreeMap::new();
        let mut remaining_disk = 0u64;
        for (temp_name, upload) in &state.uploads {
            if exclude_temp == Some(temp_name.as_str()) {
                continue;
            }
            let written = on_disk_temp.get(temp_name.as_str()).copied().unwrap_or(0);
            let bytes = match upload.declared_bytes {
                Some(declared) => {
                    remaining_disk =
                        remaining_disk.saturating_add(declared.saturating_sub(written));
                    declared
                }
                None => written,
            };
            if let Some(kind) = artifact_kind(&upload.name) {
                in_flight_by_kind
                    .entry(kind)
                    .or_default()
                    .entry(upload.name.as_str())
                    .and_modify(|existing| *existing = (*existing).max(bytes))
                    .or_insert(bytes);
            } else {
                untracked = untracked.saturating_add(bytes);
            }
        }

        let target_kind = artifact_kind(target_name);
        let mut all_kinds: BTreeSet<&str> = BTreeSet::new();
        all_kinds.extend(stored_by_kind.keys().copied());
        all_kinds.extend(in_flight_by_kind.keys().copied());

        let empty_stored: &[&Artifact] = &[];
        let empty_in_flight: BTreeMap<&str, u64> = BTreeMap::new();
        let mut others = untracked;
        for kind in all_kinds {
            let stored = stored_by_kind.get(kind).map_or(empty_stored, Vec::as_slice);
            let in_flight = in_flight_by_kind.get(kind).unwrap_or(&empty_in_flight);
            let keep = self.keep.get(kind).map(|&k| k as usize);
            let kind_bytes = if Some(kind) == target_kind {
                base_for_target_kind(target_name, stored, in_flight, keep)
            } else {
                worst_case_kind(stored, in_flight, keep)
            };
            others = others.saturating_add(kind_bytes);
        }
        Ok((others, remaining_disk))
    }

    /// The artifacts of the hub whose database is `database`: `artifacts/` in the same directory.
    pub fn beside(database: &Path, budget: u64) -> ArtifactFiles {
        ArtifactFiles::new(database.with_file_name("artifacts"), budget)
    }

    /// `[hub] artifact_keep`: how many artifacts of each kind the store keeps.
    pub fn keep(&self) -> &BTreeMap<String, u32> {
        &self.keep
    }

    /// The most the stored artifacts may total, in bytes.
    pub fn budget(&self) -> u64 {
        self.budget
    }

    /// Bytes available on the artifact volume. Before the first upload, use the directory
    /// that will contain the store without creating the store for a read request.
    pub fn available_bytes(&self) -> io::Result<u64> {
        for dir in self.dir.ancestors() {
            let dir = if dir.as_os_str().is_empty() {
                Path::new(".")
            } else {
                dir
            };
            if dir.try_exists()? {
                return (self.measure_space)(dir);
            }
        }
        Err(io::Error::from(io::ErrorKind::NotFound))
    }

    /// Streams `body` into the artifact `name`, which the caller has checked with
    /// [`artifact_kind`], replacing one of the same name. `length` is the request's
    /// `Content-Length`, when it sent one. Returns the bytes stored.
    pub fn write(
        &self,
        name: &str,
        body: &mut dyn Read,
        length: Option<u64>,
    ) -> Result<u64, Refused> {
        let (temporary, temp_name, budget_room, available, others) = {
            let mut state = self.lock_state();
            let (others, remaining_disk) = self.account_others(&state, name, None)?;
            let budget_room = self.budget.saturating_sub(others);
            if length.is_some_and(|length| length > budget_room) {
                return Err(self.budget_full(others));
            }
            fs::create_dir_all(&self.dir)?;
            // Replaced packs stay on disk until the temporary file is complete, unless the disk
            // lacks room for both, and other uploads in flight may still need to write their
            // remaining declared bytes.
            let mut available = self.available_bytes()?.saturating_sub(remaining_disk);
            if let Some(required) = length.filter(|&required| required > available)
                && self.evict_mirrored_unlocked(name, required - available)?
            {
                available = self.available_bytes()?.saturating_sub(remaining_disk);
            }
            if let Some(required) = length.filter(|&required| required > available) {
                return Err(Refused::Full(filesystem_full(required, available)));
            }
            let n = UPLOADS.fetch_add(1, Ordering::Relaxed);
            let temp_name = format!("{TEMPORARY}{}-{n}", std::process::id());
            let temporary = self.dir.join(&temp_name);
            state.uploads.insert(
                temp_name.clone(),
                ActiveUpload {
                    name: name.to_owned(),
                    declared_bytes: length,
                },
            );
            (temporary, temp_name, budget_room, available, others)
        };
        let mut guard = InFlightGuard {
            state: Arc::clone(&self.state),
            temp_name,
            temporary: temporary.clone(),
            active: true,
        };
        let room = budget_room.min(available);
        let received = (|| {
            let mut file = fs::File::create(&temporary)?;
            let received = io::copy(&mut (&mut *body).take(room), &mut file)?;
            if received == room && io::copy(&mut body.take(1), &mut io::sink())? != 0 {
                return Err(if available < budget_room {
                    Refused::Full(filesystem_full(room.saturating_add(1), available))
                } else {
                    self.budget_full(others)
                });
            }
            if let Some(expected) = length.filter(|expected| *expected != received) {
                return Err(Refused::Short { expected, received });
            }
            file.sync_all()?;
            drop(file);
            Ok(received)
        })()?;

        // Commit atomically with retention pruning so no concurrent admission or listing sees
        // both the incoming artifact and the outgoing one(s) it replaces as permanent storage.
        {
            let mut state = self.lock_state();
            if length.is_none() {
                let (commit_others, _) =
                    self.account_others(&state, name, Some(&guard.temp_name))?;
                if received > self.budget.saturating_sub(commit_others) {
                    let _ = fs::remove_file(&temporary);
                    guard.disarm(&mut state);
                    return Err(self.budget_full(commit_others));
                }
            }
            if let Err(error) = fs::rename(&temporary, self.dir.join(name)) {
                let _ = fs::remove_file(&temporary);
                guard.disarm(&mut state);
                return Err(error.into());
            }
            guard.disarm(&mut state);
            // A replaced artifact is a new file, so it is mirrored again.
            let _ = fs::remove_file(self.dir.join(mirror::marker(name)));
            if let Some(kind) = artifact_kind(name)
                && let Err(error) = self.keep_newest_unlocked(kind)
            {
                eprintln!("ignite hub: pruning old artifacts after storing {name} failed: {error}");
            }
        }
        self.mirror_pending();
        Ok(received)
    }

    /// The artifact `name` opened for reading, with its length; `NotFound` for a name that is
    /// not an artifact's.
    pub fn open(&self, name: &str) -> io::Result<(fs::File, u64)> {
        if artifact_kind(name).is_none() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "not an artifact name",
            ));
        }
        let file = fs::File::open(self.dir.join(name))?;
        let bytes = file.metadata()?.len();
        Ok((file, bytes))
    }

    /// Every stored artifact, by name; none when the directory does not exist yet. Temporary
    /// files and any file whose name is not an artifact's are left out.
    pub fn list(&self) -> io::Result<Vec<Artifact>> {
        let _state = self.lock_state();
        self.list_unlocked()
    }

    fn list_unlocked(&self) -> io::Result<Vec<Artifact>> {
        Ok(self
            .entries()?
            .into_iter()
            .filter(|artifact| artifact_kind(&artifact.name).is_some())
            .collect())
    }

    /// Every file in the directory, by name.
    fn entries(&self) -> io::Result<Vec<Artifact>> {
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut files = Vec::new();
        for entry in entries {
            let entry = entry?;
            let metadata = entry.metadata()?;
            if !metadata.is_file() {
                continue;
            }
            let millis = metadata
                .modified()?
                .duration_since(UNIX_EPOCH)
                .map_or(0, |age| i64::try_from(age.as_millis()).unwrap_or(i64::MAX));
            files.push(Artifact {
                name: entry.file_name().to_string_lossy().into_owned(),
                bytes: metadata.len(),
                modified: Timestamp::from_millis(millis),
            });
        }
        files.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(files)
    }

    /// Deletes every artifact uploaded more than `max_age_seconds` before `now`, except the newest
    /// of each kind, which is the one a download asks for. Upkeep calls it while the hub's volume
    /// is short of space (`crate::upkeep::reclaim`). Returns the names deleted.
    pub fn shed(&self, now: Timestamp, max_age_seconds: f64) -> io::Result<Vec<String>> {
        let _state = self.lock_state();
        let mut newest: BTreeMap<String, Artifact> = BTreeMap::new();
        let mut old = Vec::new();
        for artifact in self.list_unlocked()? {
            let kind = artifact_kind(&artifact.name).unwrap_or_default().to_owned();
            let replaces = newest.get(&kind).is_none_or(|kept| {
                (artifact.modified, &artifact.name) > (kept.modified, &kept.name)
            });
            let candidate = if replaces {
                newest.insert(kind, artifact)
            } else {
                Some(artifact)
            };
            old.extend(candidate);
        }
        let mut deleted = Vec::new();
        for artifact in old {
            if now.seconds_since(artifact.modified) > max_age_seconds {
                self.remove(&artifact.name)?;
                deleted.push(artifact.name);
            }
        }
        deleted.sort();
        Ok(deleted)
    }

    /// One pass of upkeep at `now`: deletes each artifact older than the newest
    /// `[hub] artifact_keep` (or [`KEEP_PER_KIND`] when unset) of its kind, then the oldest of
    /// the rest until they fit the budget, and each temporary file older than an hour. Returns
    /// the names deleted.
    pub fn tidy(&self, now: Timestamp) -> io::Result<Vec<String>> {
        let _state = self.lock_state();
        let mut deleted = Vec::new();
        let mut kinds: BTreeMap<String, Vec<Artifact>> = BTreeMap::new();
        for file in self.entries()? {
            if file.name.starts_with(TEMPORARY) {
                if now.seconds_since(file.modified) >= ABANDONED_SECONDS {
                    deleted.push(file.name);
                }
            } else if let Some(kind) = artifact_kind(&file.name) {
                kinds.entry(kind.to_owned()).or_default().push(file);
            }
        }
        // Kept artifacts that are not the newest of their kind, which the budget may take.
        let mut spare = Vec::new();
        let mut total = 0u64;
        for (kind, mut artifacts) in kinds {
            let keep = self
                .keep
                .get(&kind)
                .map_or(KEEP_PER_KIND, |keep| *keep as usize);
            // Newest first; two uploaded in the same millisecond are ordered by name.
            artifacts.sort_by(|a, b| (b.modified, &b.name).cmp(&(a.modified, &a.name)));
            for (rank, artifact) in artifacts.into_iter().enumerate() {
                if rank >= keep {
                    deleted.push(artifact.name);
                    continue;
                }
                total += artifact.bytes;
                if rank > 0 {
                    spare.push(artifact);
                }
            }
        }
        // Over the budget, as after it was lowered: the oldest go first, but never the newest
        // artifact of a kind, which is the one a download asks for.
        spare.sort_by(|a, b| (a.modified, &a.name).cmp(&(b.modified, &b.name)));
        for artifact in spare {
            if total <= self.budget {
                break;
            }
            total -= artifact.bytes;
            deleted.push(artifact.name);
        }
        for name in &deleted {
            self.remove(name)?;
        }
        // A marker whose artifact is gone.
        for file in self.entries()? {
            if let Some(name) = file.name.strip_prefix(mirror::MARKER)
                && !self.dir.join(name).exists()
            {
                let _ = fs::remove_file(self.dir.join(&file.name));
            }
        }
        Ok(deleted)
    }
}

/// The largest permanent bytes a kind can occupy once all of its `in_flight` uploads either
/// succeed or fail. `stored` is sorted newest-first.
fn worst_case_kind(
    stored: &[&Artifact],
    in_flight: &BTreeMap<&str, u64>,
    keep: Option<usize>,
) -> u64 {
    let Some(keep) = keep else {
        let mut by_name: BTreeMap<&str, u64> =
            stored.iter().map(|a| (a.name.as_str(), a.bytes)).collect();
        for (&name, &bytes) in in_flight {
            by_name
                .entry(name)
                .and_modify(|existing| *existing = (*existing).max(bytes))
                .or_insert(bytes);
        }
        return by_name.values().copied().fold(0u64, u64::saturating_add);
    };

    // Outcome where every in-flight upload of this kind fails and all stored files remain.
    let all_fail = stored
        .iter()
        .map(|a| a.bytes)
        .fold(0u64, u64::saturating_add);
    if in_flight.is_empty() || keep == 0 {
        return all_fail;
    }
    all_fail.max(max_with_in_flight(stored, in_flight, keep))
}

/// The largest permanent bytes of other artifacts of the candidate's own kind that can survive
/// alongside `target_name` if the candidate succeeds. `stored` is sorted newest-first.
fn base_for_target_kind(
    target_name: &str,
    stored: &[&Artifact],
    in_flight: &BTreeMap<&str, u64>,
    keep: Option<usize>,
) -> u64 {
    let other_stored: Vec<&Artifact> = stored
        .iter()
        .copied()
        .filter(|a| a.name != target_name)
        .collect();
    let other_in_flight: BTreeMap<&str, u64> = in_flight
        .iter()
        .filter(|&(&name, _)| name != target_name)
        .map(|(&name, &bytes)| (name, bytes))
        .collect();

    let Some(keep) = keep else {
        let mut by_name: BTreeMap<&str, u64> = other_stored
            .iter()
            .map(|a| (a.name.as_str(), a.bytes))
            .collect();
        for (&name, &bytes) in &other_in_flight {
            by_name
                .entry(name)
                .and_modify(|existing| *existing = (*existing).max(bytes))
                .or_insert(bytes);
        }
        return by_name.values().copied().fold(0u64, u64::saturating_add);
    };

    // The candidate itself takes one slot; `slots` remain for other artifacts of this kind.
    let slots = keep.saturating_sub(1);
    if slots == 0 {
        return 0;
    }
    let no_extra = other_stored
        .iter()
        .take(slots)
        .map(|a| a.bytes)
        .fold(0u64, u64::saturating_add);
    no_extra.max(max_with_in_flight(&other_stored, &other_in_flight, slots))
}

/// The largest total bytes of `slots` artifacts from `stored` (newest first) and `in_flight`
/// when between 1 and `min(in_flight.len(), slots)` uploads in `in_flight` succeed.
fn max_with_in_flight(stored: &[&Artifact], in_flight: &BTreeMap<&str, u64>, slots: usize) -> u64 {
    let mut best = 0u64;
    let max_succeeding = in_flight.len().min(slots);
    for succeeding in 1..=max_succeeding {
        let kept_stored = slots - succeeding;
        let outcome = if succeeding == 1 {
            in_flight
                .iter()
                .map(|(&name, &bytes)| {
                    let stored_sum = stored
                        .iter()
                        .filter(|a| a.name != name)
                        .take(kept_stored)
                        .map(|a| a.bytes)
                        .fold(0u64, u64::saturating_add);
                    bytes.saturating_add(stored_sum)
                })
                .max()
                .unwrap_or(0)
        } else {
            let mut sizes: Vec<u64> = in_flight.values().copied().collect();
            sizes.sort_unstable_by(|a, b| b.cmp(a));
            let upload_sum = sizes
                .into_iter()
                .take(succeeding)
                .fold(0u64, u64::saturating_add);
            let exclude_all = succeeding == in_flight.len();
            let stored_sum = stored
                .iter()
                .filter(|a| !exclude_all || !in_flight.contains_key(a.name.as_str()))
                .take(kept_stored)
                .map(|a| a.bytes)
                .fold(0u64, u64::saturating_add);
            upload_sum.saturating_add(stored_sum)
        };
        best = best.max(outcome);
    }
    best
}
