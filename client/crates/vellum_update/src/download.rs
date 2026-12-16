//! Downloading one file of a version into the store: into `staging/<sha256>.part`, resuming
//! what an earlier try left there, then checked, renamed into `store/<sha256>`, and verified in
//! its final store path. A try that starts the file afresh first fetches its patch from the
//! running version's file at the same path ([`crate::patch`]), then its compressed copy
//! ([`crate::compressed`]), and downloads the file itself only when neither is usable.

use std::collections::HashSet;
use std::convert::Infallible;
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::mpsc::Sender;
use std::time::Instant;

use crate::compressed::{self, Fetched, Form};
use crate::fetch::Request;
use crate::manifest::File as Listed;
use crate::parallel;
use crate::patch;
use crate::paths::Layout;
use crate::updater::{
    FIRST_RETRY, MAX_RETRY, Outcome, PARALLEL, PIECE, PLAYING_PAUSE, Poller, report,
};
pub(crate) use crate::verify::{hash_bytes, hash_confined, hash_open, verify_confined};

/// How one try ended, when it did not fail for a transient reason that may pass.
pub(crate) enum Try {
    Done,
    Mismatch(String),
    Failed(String),
    Stopped,
}

/// Puts every file of `base`, the base group of version `sha`, into the store, downloading
/// those that are not there or fail their check, up to [`PARALLEL`] at a time, and reports the
/// version's size and how long its download took. A file that proves wrong removes every file
/// this call stored, so a version with one bad file leaves nothing of itself behind.
pub(crate) fn store_base(poller: &Poller, sha: &str, base: &[&Listed]) -> Result<(), Outcome> {
    let layout = &poller.config.layout;
    report::found(poller.config.report, sha, base);
    let started = Instant::now();
    let base = distinct(base);
    let done = parallel::each(
        &base,
        PARALLEL,
        poller.start,
        |file, _: &Sender<Infallible>| store_one(poller, file),
        |result| {
            if result.is_err() {
                poller.shared.set_download_failed(true);
            }
            result.is_err()
        },
        |never| match never {},
    );
    poller.shared.set_download_failed(false);
    let mut stored = Vec::new();
    let mut failure = None;
    for (index, result) in done {
        match result {
            Ok(true) => stored.push(base[index]),
            Ok(false) => {}
            // A mismatch requires cleanup even when another worker stopped first.
            Err(error @ Outcome::Mismatch(_)) => failure = Some(error),
            Err(error) if matches!(failure, None | Some(Outcome::Stopped)) => failure = Some(error),
            Err(_) => {}
        }
    }
    if let Some(outcome) = failure {
        if matches!(outcome, Outcome::Mismatch(_)) {
            for file in stored {
                let _ = layout.remove_file_confined(&Layout::stored_rel(&file.sha256));
            }
        }
        return Err(outcome);
    }
    let fetched_bytes = stored.iter().map(|file| file.size).sum();
    let took = started.elapsed();
    report::downloaded(poller.config.report, sha, stored.len(), fetched_bytes, took);
    Ok(())
}

/// The files of `files` with distinct contents, the first listed of each. Two paths with the same
/// contents are one file in the store, and two threads downloading it would write the same
/// partial file.
pub(crate) fn distinct<'a>(files: &[&'a Listed]) -> Vec<&'a Listed> {
    let mut seen = HashSet::new();
    files
        .iter()
        .copied()
        .filter(|file| seen.insert(file.sha256.as_str()))
        .collect()
}

/// Returns true if this call added the file to the store and false if it was already there.
fn store_one(poller: &Poller, file: &Listed) -> Result<bool, Outcome> {
    let layout = &poller.config.layout;
    let stored_rel = Layout::stored_rel(&file.sha256);
    match verify_confined(layout, &stored_rel, file.size, &file.sha256) {
        Ok(true) => return Ok(false),
        Ok(false) => {
            if let Err(error) = layout.remove_file_confined(&stored_rel) {
                return Err(Outcome::Failed(format!(
                    "removing corrupt store entry for {}: {error}",
                    file.path
                )));
            }
        }
        Err(error) => {
            return Err(Outcome::Failed(format!(
                "checking store entry for {}: {error}",
                file.path
            )));
        }
    }
    // A transient failure retries with backoff until this file succeeds or the poll stops.
    let mut delay = FIRST_RETRY;
    loop {
        match try_once(poller, file, false) {
            Ok(Try::Done) => return Ok(true),
            Ok(Try::Mismatch(why)) => return Err(Outcome::Mismatch(why)),
            Ok(Try::Failed(why)) => return Err(Outcome::Failed(why)),
            Ok(Try::Stopped) => return Err(Outcome::Stopped),
            Err(why) => {
                report::retry(poller.config.report, &file.path, &why, delay);
                poller.clock.wait(&poller.shared, delay);
                delay = (delay * 2).min(MAX_RETRY);
            }
        }
    }
}

/// One try: requests what is missing of the partial file (the whole patch or compressed copy,
/// when there is no partial file and the server has one), appends it piece by piece, checks it, renames
/// it into the store, and verifies size and SHA-256 in the final store path.
pub(crate) fn try_once(poller: &Poller, file: &Listed, optional: bool) -> Result<Try, String> {
    if poller.shared.interrupted(optional) {
        return Ok(Try::Stopped);
    }
    let layout = &poller.config.layout;
    let part_rel = Layout::partial_rel(&file.sha256);
    let stored_rel = Layout::stored_rel(&file.sha256);
    if let Err(error) = layout.ensure_dir_confined(Path::new("staging")) {
        return Ok(Try::Failed(error.to_string()));
    }
    let (mut have, mut exists) = match layout.metadata_confined(&part_rel) {
        Ok(meta) if meta.file_type().is_file() => (meta.len(), true),
        Ok(_) => {
            return Ok(Try::Failed(format!(
                "{} is not a regular file",
                part_rel.display()
            )));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => (0, false),
        Err(error) => return Ok(Try::Failed(error.to_string())),
    };
    if have > file.size {
        if let Err(error) = layout.remove_file_confined(&part_rel) {
            return Ok(Try::Failed(error.to_string()));
        }
        have = 0;
        exists = false;
    }
    let base = patch::base(poller, file);
    let forms = base.iter().map(Form::Patch).chain([Form::Copy]);
    if exists {
        for form in forms {
            compressed::discard_partial(layout, &file.sha256, form);
        }
    } else if file.size > 0 {
        // A manifest marks a file the server holds no compressed copy of, which saves asking
        // for it. One from before the mark says nothing, and the copy may exist.
        let copy = file.zst != Some(false);
        for form in forms.filter(|form| copy || !matches!(form, Form::Copy)) {
            match compressed::fetch(poller, file, form, optional)? {
                Fetched::Ready => {
                    have = file.size;
                    break;
                }
                Fetched::Absent => {}
                Fetched::Early(early) => return Ok(early),
            }
        }
    }
    if file.size == 0
        && !exists
        && let Err(error) = layout.open_write_confined(&part_rel, false)
    {
        return Ok(Try::Failed(error.to_string()));
    }
    if have < file.size
        && let Some(early) = fetch_missing(poller, file, &part_rel, have, optional)?
    {
        return Ok(early);
    }
    let (actual_size, hash) = match hash_confined(layout, &part_rel) {
        Ok(result) => result,
        Err(error) => return Ok(Try::Failed(error.to_string())),
    };
    if actual_size != file.size || hash != file.sha256 {
        let _ = layout.remove_file_confined(&part_rel);
        return Ok(Try::Mismatch(format!(
            "{} has size {actual_size} and SHA-256 {hash}, not {} / {}",
            file.path, file.size, file.sha256
        )));
    }
    if let Err(error) = layout.ensure_dir_confined(Path::new("store")) {
        return Ok(Try::Failed(error.to_string()));
    }
    if let Err(error) = layout.rename_confined(&part_rel, &stored_rel) {
        return Ok(Try::Failed(error.to_string()));
    }
    match verify_confined(layout, &stored_rel, file.size, &file.sha256) {
        Ok(true) => Ok(Try::Done),
        Ok(false) => {
            let _ = layout.remove_file_confined(&stored_rel);
            Ok(Try::Failed(format!(
                "{} failed size or SHA-256 verification in store",
                file.path
            )))
        }
        Err(error) => Ok(Try::Failed(error.to_string())),
    }
}

/// Fetches the remaining bytes of `file` starting at `have` into `part_rel`, returning
/// `Ok(None)` when the full expected length has been written and synced.
fn fetch_missing(
    poller: &Poller,
    file: &Listed,
    part_rel: &Path,
    mut have: u64,
    optional: bool,
) -> Result<Option<Try>, String> {
    let layout = &poller.config.layout;
    let url = format!("{}/files/{}", poller.config.origin, file.sha256);
    let request = Request {
        url: &url,
        etag: None,
        from: have,
    };
    let response = poller
        .http
        .get(&request)
        .map_err(|error| format!("{url}: {error}"))?;
    let mut out = match response.status {
        206 if have > 0 => match layout.open_write_confined(part_rel, true) {
            Ok(file) => file,
            Err(error) => return Ok(Some(Try::Failed(error.to_string()))),
        },
        200 => {
            have = 0;
            match layout.open_write_confined(part_rel, false) {
                Ok(file) => file,
                Err(error) => return Ok(Some(Try::Failed(error.to_string()))),
            }
        }
        // The range is past the end of the server's file: start again.
        416 => {
            if let Err(error) = layout.remove_file_confined(part_rel) {
                return Ok(Some(Try::Failed(error.to_string())));
            }
            return Err(format!("{url}: range {have}- refused"));
        }
        status => return Err(format!("{url}: HTTP {status}")),
    };
    let mut body = response.body;
    let mut piece = vec![0; PIECE];
    loop {
        let read = fill(&mut body, &mut piece).map_err(|error| format!("{url}: {error}"))?;
        if have + read as u64 > file.size {
            drop(out);
            let _ = layout.remove_file_confined(part_rel);
            return Ok(Some(Try::Mismatch(format!(
                "{} is longer than {} bytes",
                file.path, file.size
            ))));
        }
        if let Err(error) = out.write_all(&piece[..read]) {
            return Ok(Some(Try::Failed(error.to_string())));
        }
        have += read as u64;
        if read < PIECE {
            break;
        }
        if poller.shared.interrupted(optional) {
            return Ok(Some(Try::Stopped));
        }
        if poller.shared.playing() {
            poller.clock.wait(&poller.shared, PLAYING_PAUSE);
        }
    }
    if let Err(error) = out.sync_all() {
        return Ok(Some(Try::Failed(error.to_string())));
    }
    if have < file.size {
        return Err(format!("{url}: cut short at {have} of {} bytes", file.size));
    }
    Ok(None)
}

/// Reads from `body` until `piece` is full or the body ends, and returns how much was read.
fn fill(body: &mut dyn Read, piece: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < piece.len() {
        match body.read(&mut piece[filled..]) {
            Ok(0) => break,
            Ok(read) => filled += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            // What arrived before the error is kept: the caller writes it, finds the file cut
            // short, and the next try resumes after it.
            Err(_) if filled > 0 => break,
            Err(error) => return Err(error),
        }
    }
    Ok(filled)
}

/// Reads and verifies `rel` under `layout`, returning `Ok(Some(bytes))` when its size and
/// SHA-256 match, `Ok(None)` when it is missing or its size/hash differs, and `Err` on link or
/// reparse-point traversal or non-file I/O errors.
pub(crate) fn read_verified_confined(
    layout: &Layout,
    rel: &Path,
    expected_size: u64,
    expected_sha256: &str,
) -> io::Result<Option<Vec<u8>>> {
    let meta = match layout.metadata_confined(rel) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !meta.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} is not a regular file", rel.display()),
        ));
    }
    if meta.len() != expected_size {
        return Ok(None);
    }
    let bytes = layout.read_confined(rel)?;
    Ok(
        (bytes.len() as u64 == expected_size && hash_bytes(&bytes) == expected_sha256)
            .then_some(bytes),
    )
}
