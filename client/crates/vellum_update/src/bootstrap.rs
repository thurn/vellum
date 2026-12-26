//! First-launch bootstrap: downloads the latest signed release from the update channel into
//! `update/` when no usable version is installed locally (for thin installers that do not bundle
//! a seed).

use std::collections::HashMap;
use std::fmt;
use std::io::{self, BufReader, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ruzstd::decoding::StreamingDecoder;
use sha2::{Digest, Sha256};

use crate::assemble::assemble_checked;
use crate::compressed::MAX_WINDOW;
use crate::current::{Accepted, Current};
use crate::download;
use crate::fetch::{Http, Request};
use crate::key::Keys;
use crate::manifest::{self, File as Listed, Manifest};
use crate::parallel;
use crate::paths::{Layout, is_name};
use crate::updater::PARALLEL;
use crate::verify::{MAX_MANIFEST_BYTES, hash_bytes, hex, is_sha256, verify_confined};

mod release;
pub use release::Release;

/// Chunk size for bootstrap downloads (64 KiB for responsive progress updates and cancellation).
const CHUNK: usize = 64 << 10;
/// How many times in a row a transfer may fail without receiving anything new. A read timeout or
/// a dropped connection should not send a player back to the Finder.
const TRANSFER_ATTEMPTS: u32 = 4;
/// The wait after a first failure, which doubles after each further one.
const FIRST_WAIT: Duration = Duration::from_millis(500);
/// How long a wait goes on before it looks at the cancel flag again.
const WAIT_SLICE: Duration = Duration::from_millis(50);

/// Configuration for a first-launch bootstrap download.
#[derive(Clone, Debug)]
pub struct BootstrapConfig {
    /// Update server origin, such as `https://releases.playvellum.com`, with no trailing `/`.
    pub origin: String,
    /// Channel name (`public` or `canary`).
    pub channel: String,
    /// Platform name (`macos-arm64`, `windows-x64`, `linux-x64`).
    pub platform: String,
    /// Host interface major version.
    pub interface_major: u32,
    /// Trusted minisign public keys.
    pub keys: Keys,
    /// Update directory layout.
    pub layout: Layout,
}

/// Progress reported to the host's native bootstrap UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BootstrapStage {
    /// Fetching and verifying the signed channel manifest.
    Checking,
    /// Downloading base files into `update/store/`.
    Downloading {
        /// Bytes completed across base files. A compressed file counts by the share of it that
        /// has arrived and been unpacked, so this rises evenly to `total_bytes`.
        downloaded_bytes: u64,
        /// Total uncompressed bytes of all base files in the release.
        total_bytes: u64,
        /// Number of base files completed so far.
        files_done: usize,
        /// Total number of base files in the release.
        files_total: usize,
    },
    /// Assembling `update/versions/<sha>/` and updating `current.json`.
    Installing,
}

/// Why a bootstrap attempt did not produce a runnable version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BootstrapError {
    /// The user cancelled the download.
    Cancelled,
    /// Network, verification, or local disk failure.
    Failed(String),
}

impl fmt::Display for BootstrapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BootstrapError::Cancelled => f.write_str("download cancelled"),
            BootstrapError::Failed(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for BootstrapError {}

/// Downloads and installs the latest signed release for `config` into `config.layout`,
/// returning the installed version's commit SHA.
///
/// # Errors
///
/// Returns [`BootstrapError::Cancelled`] when `cancel` becomes `true`, or
/// [`BootstrapError::Failed`] when the manifest cannot be fetched/verified, a file fails
/// download or hash verification, or the version cannot be assembled.
pub fn bootstrap(
    config: &BootstrapConfig,
    http: &dyn Http,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(BootstrapStage),
) -> Result<String, BootstrapError> {
    check_cancel(cancel)?;
    on_progress(BootstrapStage::Checking);
    let release = Release::fetch(config, http, cancel)?;
    release.install_base(on_progress)?;
    Ok(release.into_sha())
}

fn download_and_install_base(
    config: &BootstrapConfig,
    http: &dyn Http,
    parsed: &Manifest,
    manifest_bytes: &[u8],
    sig_bytes: &[u8],
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(BootstrapStage),
) -> Result<(), BootstrapError> {
    let base: Vec<&Listed> = parsed
        .files
        .iter()
        .filter(|file| file.group == "base")
        .collect();
    // The game library is most of the download. Fetched last, as its name sorts, it arrived alone
    // after the other files were done, so the largest file starts first and the rest fill the
    // other connections beside it.
    let mut distinct = download::distinct(&base);
    distinct.sort_by_key(|file| std::cmp::Reverse(file.size));
    let total_bytes: u64 = distinct.iter().map(|file| file.size).sum();
    let files_total = distinct.len();
    on_progress(BootstrapStage::Downloading {
        downloaded_bytes: 0,
        total_bytes,
        files_done: 0,
        files_total,
    });

    // The files download as the updater's do, `PARALLEL` at a time. This runs on the thread the
    // host chose for its first launch, which a player waits on, so the threads keep the class
    // they are started in.
    let mut completed_bytes: u64 = 0;
    let mut files_done = 0;
    let mut under_way: HashMap<&str, u64> = HashMap::new();
    let done = parallel::each(
        &distinct,
        PARALLEL,
        || {},
        |file, sender| {
            let result = store_file(config, http, file, cancel, &mut |bytes| {
                let _ = sender.send((file.sha256.as_str(), bytes.min(file.size), false));
            });
            if result.is_ok() {
                let _ = sender.send((file.sha256.as_str(), file.size, true));
            }
            result
        },
        Result::is_err,
        |(sha256, bytes, finished)| {
            if finished {
                under_way.remove(sha256);
                completed_bytes += bytes;
                files_done += 1;
            } else {
                under_way.insert(sha256, bytes);
            }
            on_progress(BootstrapStage::Downloading {
                downloaded_bytes: completed_bytes + under_way.values().sum::<u64>(),
                total_bytes,
                files_done,
                files_total,
            });
        },
    );
    for (_, result) in done {
        result?;
    }

    check_cancel(cancel)?;
    on_progress(BootstrapStage::Installing);
    assemble_version(&config.layout, parsed, &base, manifest_bytes, sig_bytes)
}

/// Puts one release file into the store unless it is there already, reporting the bytes of it that
/// have arrived to `on_bytes`.
fn store_file(
    config: &BootstrapConfig,
    http: &dyn Http,
    file: &Listed,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<(), BootstrapError> {
    check_cancel(cancel)?;
    let stored_rel = Layout::stored_rel(&file.sha256);
    match verify_confined(&config.layout, &stored_rel, file.size, &file.sha256) {
        Ok(true) => return Ok(()),
        Ok(false) => {
            config
                .layout
                .remove_file_confined(&stored_rel)
                .map_err(|error| {
                    BootstrapError::Failed(format!(
                        "removing corrupt store entry for {}: {error}",
                        file.path
                    ))
                })?;
        }
        Err(error) => {
            return Err(BootstrapError::Failed(format!(
                "checking store entry for {}: {error}",
                file.path
            )));
        }
    }
    retry_transfer(http, cancel, |reached| {
        download_file(config, http, file, cancel, &mut |bytes| {
            *reached = bytes.max(*reached);
            on_bytes(bytes);
        })
    })
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), BootstrapError> {
    if cancel.load(Ordering::Relaxed) {
        Err(BootstrapError::Cancelled)
    } else {
        Ok(())
    }
}

/// A request or body read can resume after a transport failure, or an HTTP status that says the
/// server is busy. Cancellation, other HTTP statuses, bad data and local disk errors still end the
/// transfer immediately.
enum TransferError {
    Transport(String),
    Bootstrap(BootstrapError),
}

impl TransferError {
    fn transport(url: &str, error: &io::Error) -> Self {
        Self::Transport(format!("{url}: {error}"))
    }

    fn status(url: &str, status: u16) -> Self {
        let why = format!("{url}: HTTP {status}");
        if matches!(status, 408 | 429 | 500..=599) {
            Self::Transport(why)
        } else {
            Self::Bootstrap(BootstrapError::Failed(why))
        }
    }
}

impl From<BootstrapError> for TransferError {
    fn from(error: BootstrapError) -> Self {
        Self::Bootstrap(error)
    }
}

/// Runs `transfer` until it succeeds or has failed [`TRANSFER_ATTEMPTS`] times in a row. Each file
/// attempt reopens its partial download and asks for the remaining bytes. `transfer` raises its
/// argument to the most bytes that have arrived, and an attempt that raised it starts the count
/// again, so a bad connection only has to keep moving.
fn retry_transfer<T>(
    http: &dyn Http,
    cancel: &AtomicBool,
    mut transfer: impl FnMut(&mut u64) -> Result<T, TransferError>,
) -> Result<T, BootstrapError> {
    let mut reached = 0;
    let mut failures = 0;
    loop {
        let before = reached;
        match transfer(&mut reached) {
            Ok(value) => return Ok(value),
            Err(TransferError::Bootstrap(error)) => return Err(error),
            Err(TransferError::Transport(why)) => {
                failures = if reached > before { 1 } else { failures + 1 };
                if failures >= TRANSFER_ATTEMPTS {
                    return Err(BootstrapError::Failed(why));
                }
                wait(http, cancel, failures)?;
            }
        }
    }
}

/// Waits after the `failures`th failure in a row, or until `cancel` is set.
fn wait(http: &dyn Http, cancel: &AtomicBool, failures: u32) -> Result<(), BootstrapError> {
    let whole = FIRST_WAIT * 2_u32.pow(failures - 1);
    for _ in 0..whole.as_millis() / WAIT_SLICE.as_millis() {
        check_cancel(cancel)?;
        http.pause(WAIT_SLICE);
    }
    check_cancel(cancel)
}

fn fetch_small(http: &dyn Http, url: &str, cancel: &AtomicBool) -> Result<Vec<u8>, TransferError> {
    check_cancel(cancel)?;
    let request = Request {
        url,
        etag: None,
        from: 0,
    };
    let response = http
        .get(&request)
        .map_err(|error| TransferError::transport(url, &error))?;
    if response.status != 200 {
        return Err(TransferError::status(url, response.status));
    }
    let mut body = Vec::new();
    response
        .body
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut body)
        .map_err(|error| TransferError::transport(url, &error))?;
    if body.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(BootstrapError::Failed(format!(
            "{url}: longer than {MAX_MANIFEST_BYTES} bytes"
        ))
        .into());
    }
    check_cancel(cancel)?;
    Ok(body)
}

fn verify_manifest(
    config: &BootstrapConfig,
    bytes: &[u8],
    signature: &[u8],
) -> Result<Manifest, BootstrapError> {
    manifest::verify(bytes, signature, &config.keys)
        .map_err(|refusal| BootstrapError::Failed(format!("manifest signature: {refusal}")))?;
    let parsed = manifest::parse(bytes)
        .map_err(|refusal| BootstrapError::Failed(format!("manifest parse: {refusal}")))?;
    manifest::check_platform(&parsed, &config.platform)
        .map_err(|refusal| BootstrapError::Failed(refusal.to_string()))?;
    manifest::check_paths(&parsed)
        .map_err(|refusal| BootstrapError::Failed(refusal.to_string()))?;
    if !is_name(&parsed.sha) {
        return Err(BootstrapError::Failed(format!(
            "manifest commit {:?} is not a valid version name",
            parsed.sha
        )));
    }
    for file in &parsed.files {
        if !is_sha256(&file.sha256) {
            return Err(BootstrapError::Failed(format!(
                "manifest file {} has invalid SHA-256",
                file.path
            )));
        }
    }
    if parsed.bad.iter().any(|bad| bad == &parsed.sha) {
        return Err(BootstrapError::Failed(format!(
            "manifest revokes its own commit {}",
            parsed.sha
        )));
    }
    Ok(parsed)
}

fn download_file(
    config: &BootstrapConfig,
    http: &dyn Http,
    file: &Listed,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<(), TransferError> {
    check_cancel(cancel)?;
    let layout = &config.layout;
    let part_rel = Layout::partial_rel(&file.sha256);
    let stored_rel = Layout::stored_rel(&file.sha256);
    layout
        .ensure_dir_confined(Path::new("staging"))
        .map_err(|error| BootstrapError::Failed(error.to_string()))?;

    let (mut have, mut exists) = match layout.metadata_confined(&part_rel) {
        Ok(meta) if meta.file_type().is_file() => (meta.len(), true),
        Ok(_) => {
            return Err(BootstrapError::Failed(format!(
                "{} is not a regular file",
                part_rel.display()
            ))
            .into());
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => (0, false),
        Err(error) => return Err(BootstrapError::Failed(error.to_string()).into()),
    };
    if have > file.size {
        layout
            .remove_file_confined(&part_rel)
            .map_err(|error| BootstrapError::Failed(error.to_string()))?;
        have = 0;
        exists = false;
    }

    // Try the zstd-compressed copy first when starting fresh.
    let mut ready_in_part = false;
    // A manifest marks a file the server holds no compressed copy of; one from before the mark
    // says nothing, and the copy may exist.
    if !exists && file.zst != Some(false) {
        match fetch_compressed(config, http, file, cancel, on_bytes)? {
            CompressedResult::Ready => ready_in_part = true,
            CompressedResult::Absent => {}
        }
    }

    if !ready_in_part && (!exists || have < file.size) {
        fetch_raw(config, http, file, &part_rel, have, cancel, on_bytes)?;
    }

    // Verify staged partial file before moving to store.
    let verified = verify_confined(layout, &part_rel, file.size, &file.sha256)
        .map_err(|error| BootstrapError::Failed(format!("verifying {}: {error}", file.path)))?;
    if !verified {
        let _ = layout.remove_file_confined(&part_rel);
        return Err(BootstrapError::Failed(format!(
            "{} failed size or SHA-256 verification",
            file.path
        ))
        .into());
    }

    layout
        .ensure_dir_confined(Path::new("store"))
        .map_err(|error| BootstrapError::Failed(error.to_string()))?;
    layout
        .rename_confined(&part_rel, &stored_rel)
        .map_err(|error| BootstrapError::Failed(format!("storing {}: {error}", file.path)))?;

    let stored_ok = verify_confined(layout, &stored_rel, file.size, &file.sha256)
        .map_err(|error| BootstrapError::Failed(format!("re-verifying {}: {error}", file.path)))?;
    if !stored_ok {
        let _ = layout.remove_file_confined(&stored_rel);
        return Err(BootstrapError::Failed(format!(
            "{} failed verification after storing",
            file.path
        ))
        .into());
    }
    Ok(())
}

enum CompressedResult {
    Ready,
    Absent,
}

fn fetch_compressed(
    config: &BootstrapConfig,
    http: &dyn Http,
    file: &Listed,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<CompressedResult, TransferError> {
    let layout = &config.layout;
    let copy_rel = Layout::compressed_partial_rel(&file.sha256, "zst");
    let mut have = match layout.metadata_confined(&copy_rel) {
        Ok(meta) if meta.file_type().is_file() => meta.len(),
        Ok(_) => {
            return Err(BootstrapError::Failed(format!(
                "{} is not a regular file",
                copy_rel.display()
            ))
            .into());
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => 0,
        Err(error) => return Err(BootstrapError::Failed(error.to_string()).into()),
    };
    if have >= file.size {
        let _ = layout.remove_file_confined(&copy_rel);
        have = 0;
    }

    let url = format!("{}/files/{}.zst", config.origin, file.sha256);
    let request = Request {
        url: &url,
        etag: None,
        from: have,
    };
    let response = http
        .get(&request)
        .map_err(|error| TransferError::transport(&url, &error))?;

    let mut out = match response.status {
        206 if have > 0 => layout
            .open_write_confined(&copy_rel, true)
            .map_err(|error| BootstrapError::Failed(error.to_string()))?,
        200 => {
            have = 0;
            layout
                .open_write_confined(&copy_rel, false)
                .map_err(|error| BootstrapError::Failed(error.to_string()))?
        }
        416 if have > 0 => {
            return decode_compressed(layout, file, &copy_rel, cancel, on_bytes)
                .map_err(Into::into);
        }
        403 | 404 => {
            let _ = layout.remove_file_confined(&copy_rel);
            return Ok(CompressedResult::Absent);
        }
        status => {
            return Err(TransferError::status(&url, status));
        }
    };

    // The copy is a fraction of the file's size, so its own bytes would fill a fraction of the
    // progress bar and leave the rest for one jump at the end.
    let whole = response.length.map(|rest| have + rest);
    let mut body = response.body;
    let mut buf = vec![0u8; CHUNK];
    loop {
        check_cancel(cancel)?;
        let n = body
            .read(&mut buf)
            .map_err(|error| TransferError::transport(&url, &error))?;
        if n == 0 {
            break;
        }
        if have + n as u64 >= file.size {
            drop(out);
            let _ = layout.remove_file_confined(&copy_rel);
            return Ok(CompressedResult::Absent);
        }
        out.write_all(&buf[..n])
            .map_err(|error| BootstrapError::Failed(error.to_string()))?;
        have += n as u64;
        on_bytes(whole.map_or(have, |whole| share(transfer_bytes(file), have, whole)));
    }
    out.sync_all()
        .map_err(|error| BootstrapError::Failed(error.to_string()))?;
    drop(out);

    decode_compressed(layout, file, &copy_rel, cancel, on_bytes).map_err(Into::into)
}

/// The part of a compressed file's size that its transfer counts for. Unpacking counts for the
/// rest.
fn transfer_bytes(file: &Listed) -> u64 {
    file.size - file.size / 10
}

/// `done` of `whole` as a part of `bytes`.
fn share(bytes: u64, done: u64, whole: u64) -> u64 {
    (u128::from(bytes) * u128::from(done.min(whole)) / u128::from(whole.max(1))) as u64
}

fn decode_compressed(
    layout: &Layout,
    file: &Listed,
    copy_rel: &Path,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<CompressedResult, BootstrapError> {
    let part_rel = Layout::partial_rel(&file.sha256);
    let source = layout
        .open_read_confined(copy_rel)
        .map_err(|error| BootstrapError::Failed(error.to_string()))?;
    let mut out = layout
        .open_write_confined(&part_rel, false)
        .map_err(|error| BootstrapError::Failed(error.to_string()))?;

    let Ok(mut decoder) =
        StreamingDecoder::new_with_max_window_size(BufReader::new(source), MAX_WINDOW)
    else {
        drop(out);
        let _ = layout.remove_file_confined(copy_rel);
        let _ = layout.remove_file_confined(&part_rel);
        return Ok(CompressedResult::Absent);
    };

    let mut hasher = Sha256::new();
    let mut written: u64 = 0;
    let mut buf = vec![0u8; CHUNK];
    loop {
        check_cancel(cancel)?;
        match decoder.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                written += n as u64;
                if written > file.size {
                    drop(out);
                    let _ = layout.remove_file_confined(copy_rel);
                    let _ = layout.remove_file_confined(&part_rel);
                    return Ok(CompressedResult::Absent);
                }
                hasher.update(&buf[..n]);
                out.write_all(&buf[..n])
                    .map_err(|error| BootstrapError::Failed(error.to_string()))?;
                let transferred = transfer_bytes(file);
                on_bytes(transferred + share(file.size - transferred, written, file.size));
            }
            Err(_) => {
                drop(out);
                let _ = layout.remove_file_confined(copy_rel);
                let _ = layout.remove_file_confined(&part_rel);
                return Ok(CompressedResult::Absent);
            }
        }
    }
    out.sync_all()
        .map_err(|error| BootstrapError::Failed(error.to_string()))?;
    drop(out);
    let _ = layout.remove_file_confined(copy_rel);

    if written == file.size && hex(hasher.finalize().as_slice()) == file.sha256 {
        Ok(CompressedResult::Ready)
    } else {
        let _ = layout.remove_file_confined(&part_rel);
        Ok(CompressedResult::Absent)
    }
}

fn fetch_raw(
    config: &BootstrapConfig,
    http: &dyn Http,
    file: &Listed,
    part_rel: &Path,
    mut have: u64,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<(), TransferError> {
    let layout = &config.layout;
    let url = format!("{}/files/{}", config.origin, file.sha256);
    let request = Request {
        url: &url,
        etag: None,
        from: have,
    };
    let response = http
        .get(&request)
        .map_err(|error| TransferError::transport(&url, &error))?;
    let mut out = match response.status {
        206 if have > 0 => layout
            .open_write_confined(part_rel, true)
            .map_err(|error| BootstrapError::Failed(error.to_string()))?,
        200 => {
            have = 0;
            layout
                .open_write_confined(part_rel, false)
                .map_err(|error| BootstrapError::Failed(error.to_string()))?
        }
        416 if have == file.size => return Ok(()),
        status => {
            return Err(TransferError::status(&url, status));
        }
    };

    let mut body = response.body;
    let mut buf = vec![0u8; CHUNK];
    loop {
        check_cancel(cancel)?;
        let n = body
            .read(&mut buf)
            .map_err(|error| TransferError::transport(&url, &error))?;
        if n == 0 {
            break;
        }
        if have + n as u64 > file.size {
            drop(out);
            let _ = layout.remove_file_confined(part_rel);
            return Err(BootstrapError::Failed(format!(
                "{} exceeded manifest size of {} bytes",
                file.path, file.size
            ))
            .into());
        }
        out.write_all(&buf[..n])
            .map_err(|error| BootstrapError::Failed(error.to_string()))?;
        have += n as u64;
        on_bytes(have);
    }
    out.sync_all()
        .map_err(|error| BootstrapError::Failed(error.to_string()))?;
    Ok(())
}

fn assemble_version(
    layout: &Layout,
    manifest: &Manifest,
    base: &[&Listed],
    manifest_bytes: &[u8],
    sig_bytes: &[u8],
) -> Result<(), BootstrapError> {
    let files: Vec<(&str, &str)> = base
        .iter()
        .map(|file| (file.path.as_str(), file.sha256.as_str()))
        .collect();
    let verify_base = |relative: &str, _hash: &str| -> io::Result<()> {
        let listed = base
            .iter()
            .find(|file| file.path == relative)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("unexpected base file {relative:?}"),
                )
            })?;
        let rel = Layout::version_rel(&manifest.sha, relative);
        if verify_confined(layout, &rel, listed.size, &listed.sha256)? {
            Ok(())
        } else {
            let _ = layout.remove_file_confined(&rel);
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{relative} failed size or SHA-256 verification after install"),
            ))
        }
    };
    assemble_checked(
        layout,
        &manifest.sha,
        &files,
        manifest_bytes,
        sig_bytes,
        verify_base,
    )
    .map_err(|error| BootstrapError::Failed(format!("building version {}: {error}", manifest.sha)))
}

/// Makes `manifest`'s version the current one. A `repair`, which is a player running the installer,
/// also replaces a `current.json` that cannot be read and gives a version that failed on this
/// machine another try.
fn record_current(
    config: &BootstrapConfig,
    manifest: &Manifest,
    manifest_bytes: &[u8],
    repair: bool,
) -> Result<(), BootstrapError> {
    let path = config.layout.current_file();
    let _lock = config
        .layout
        .lock_current()
        .map_err(|error| BootstrapError::Failed(format!("locking {}: {error}", path.display())))?;
    let existing = match Current::read(&path) {
        Err(_) if repair => None,
        read => read.map_err(BootstrapError::Failed)?,
    };
    let mut current = existing.unwrap_or_else(|| {
        Current::new(
            manifest.sha.clone(),
            manifest.serial,
            config.channel.clone(),
        )
    });
    if repair {
        current.bad.retain(|bad| bad != &manifest.sha);
    }
    for sha in &manifest.bad {
        current.mark_bad(sha);
    }
    if current.is_bad(&manifest.sha) {
        return Err(BootstrapError::Failed(format!(
            "release {} is marked bad on this machine",
            manifest.sha
        )));
    }
    current.channel.clone_from(&config.channel);
    current.current.clone_from(&manifest.sha);
    current.serial = current.serial.max(manifest.serial);
    current.pending = None;
    current.accepted = Some(Accepted {
        serial: manifest.serial,
        sha: manifest.sha.clone(),
        manifest: hash_bytes(manifest_bytes),
    });
    current
        .write(&path)
        .map_err(|error| BootstrapError::Failed(format!("writing {}: {error}", path.display())))
}

#[cfg(test)]
#[path = "bootstrap_tests.rs"]
pub(crate) mod tests;
