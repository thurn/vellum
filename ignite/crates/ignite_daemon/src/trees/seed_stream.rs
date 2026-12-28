//! Downloading a build pack's parts and unpacking them as they arrive.
//!
//! A pack is about 6.7 GB compressed and over 30 GB unpacked. A Codex Cloud container has a
//! 32 GiB disk, and `ignite start` there once failed with `tar: No space left on device`
//! because the parts were first joined into one compressed file beside the checkout and only
//! then unpacked. A thread downloads a bounded window of parts in parallel with `curl`, feeds
//! them into `zstd -d` in order, and deletes each one before starting its replacement. The
//! extracted files share the disk with only that window, even on a fast connection.
//!
//! The pack's first tar member is its manifest. [`Stream::first_member`] reads it from the
//! decompressed stream before `tar` starts, so the caller can check it and choose which
//! folders to leave out before anything is written ([`Stream::extract_rest`]).

use std::collections::VecDeque;
use std::fs;
use std::io::{self, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// The size of a tar block: each member's header, and the unit its content is padded to.
const BLOCK: usize = 512;

/// How often the feeding thread looks whether the part it waits for is complete, or whether it
/// was told to stop.
const POLL: Duration = Duration::from_millis(20);

/// The mirror splits large packs into 256 MiB parts. Eight concurrent downloads normally
/// use at most 2 GiB beside the extracted files.
const DOWNLOADS: usize = 8;

/// The largest window that can be on disk while a stream feeds its parts in order.
pub(super) fn download_bytes(parts: &[(String, u64)]) -> u64 {
    if parts.is_empty() {
        return 0;
    }
    parts
        .windows(DOWNLOADS.min(parts.len()))
        .map(|window| window.iter().map(|(_, bytes)| *bytes).sum())
        .max()
        .unwrap_or_default()
}

/// A pack being downloaded into `zstd -d`, whose output is read from [`Stream::out`].
pub(super) struct Stream {
    feeder: Option<JoinHandle<Result<u64, String>>>,
    zstd: Child,
    out: Option<ChildStdout>,
    stop: Arc<AtomicBool>,
}

impl Stream {
    /// Downloads `parts` from `url` into `dir` in parallel and feeds them in order into
    /// `zstd -d`.
    pub(super) fn start(url: &str, parts: &[(String, u64)], dir: &Path) -> Result<Stream, String> {
        let mut zstd = Command::new("zstd")
            .args(["-d", "-c", "-q"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("starting zstd: {error}"))?;
        let stdin = zstd.stdin.take().ok_or("zstd took no input")?;
        let out = zstd.stdout.take().ok_or("zstd gave no output")?;
        let stop = Arc::new(AtomicBool::new(false));
        let feeder = {
            let stop = Arc::clone(&stop);
            let (url, parts, dir) = (url.to_owned(), parts.to_vec(), dir.to_owned());
            thread::spawn(move || feed(&url, &parts, &dir, stdin, &stop))
        };
        Ok(Stream {
            feeder: Some(feeder),
            zstd,
            out: Some(out),
            stop,
        })
    }

    /// Reads the tar stream's first member, which must be the file `name` at its root, and
    /// returns its content.
    pub(super) fn first_member(&mut self, name: &str) -> Result<Vec<u8>, String> {
        let mut out = self
            .out
            .take()
            .ok_or("the pack's stream was already read")?;
        let member = read_member(&mut out, name);
        match member {
            Ok(content) => {
                self.out = Some(out);
                content
            }
            Err(error) => {
                drop(out);
                Err(self.cut_short(&error))
            }
        }
    }

    /// Why the stream ended inside the pack's first member: what the feeding thread or `zstd`
    /// failed with, since the read error alone says only that the stream ended.
    fn cut_short(&mut self, error: &io::Error) -> String {
        // The feeding thread closes `zstd`'s input only once its own result is settled, so
        // stopping it here cannot replace the reason a download failed.
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.zstd.kill();
        let fed = self.join_feeder();
        let mut zstd = String::new();
        if let Some(mut stderr) = self.zstd.stderr.take() {
            let _ = stderr.read_to_string(&mut zstd);
        }
        let _ = self.zstd.wait();
        let mut why = format!("reading the pack's first member: {error}");
        for cause in [fed.err().unwrap_or_default(), zstd] {
            if !cause.trim().is_empty() {
                why.push_str("; ");
                why.push_str(cause.trim());
            }
        }
        why
    }

    /// Unpacks the rest of the tar stream into `into`, leaving out each folder of `exclude`
    /// and everything in it. Returns the pack's compressed size.
    pub(super) fn extract_rest(mut self, into: &Path, exclude: &[String]) -> Result<u64, String> {
        let mut out = self
            .out
            .take()
            .ok_or("the pack's stream was already read")?;
        let mut tar = Command::new("tar");
        tar.args(["-x", "-f", "-", "-C"]).arg(into);
        for dir in exclude {
            tar.arg(format!("--exclude={dir}"));
        }
        let mut tar = tar
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("tar: {e}"))?;
        let copied = tar
            .stdin
            .take()
            .map(|mut stdin| io::copy(&mut out, &mut stdin));
        // `tar` may stop reading at the end-of-archive blocks, before the padding after them;
        // the rest is drained so that `zstd` does not fail writing it.
        let _ = io::copy(&mut out, &mut io::sink());
        drop(out);
        let tar = tar.wait_with_output().map_err(|e| format!("tar: {e}"))?;
        let fed = self.join_feeder()?;
        let mut zstd_err = String::new();
        if let Some(mut stderr) = self.zstd.stderr.take() {
            let _ = stderr.read_to_string(&mut zstd_err);
        }
        let zstd = self.zstd.wait().map_err(|e| format!("zstd: {e}"))?;
        if !zstd.success() {
            return Err(format!("zstd {zstd}: {}", zstd_err.trim()));
        }
        if !tar.status.success() {
            return Err(format!(
                "tar {}: {}",
                tar.status,
                String::from_utf8_lossy(&tar.stderr).trim()
            ));
        }
        match copied {
            Some(Err(error)) if error.kind() != io::ErrorKind::BrokenPipe => {
                Err(format!("feeding tar: {error}"))
            }
            _ => Ok(fed),
        }
    }

    /// The feeding thread's result: the bytes fed, or why the download failed.
    fn join_feeder(&mut self) -> Result<u64, String> {
        match self.feeder.take().map(JoinHandle::join) {
            Some(Ok(result)) => result,
            Some(Err(_)) => Err("the thread feeding the pack's parts panicked".to_owned()),
            None => Ok(0),
        }
    }
}

impl Drop for Stream {
    /// Stops a stream that was not read to its end, such as one whose manifest says the pack
    /// cannot be used: ends `zstd` and the downloads, and waits for them.
    fn drop(&mut self) {
        if self.feeder.is_none() {
            return;
        }
        self.stop.store(true, Ordering::Relaxed);
        drop(self.out.take());
        let _ = self.zstd.kill();
        let _ = self.zstd.wait();
        let _ = self.join_feeder();
    }
}

/// Reads the first member of the tar stream `out`, which must be the file `name` at its root.
/// The outer error is a failed read, and the inner one says why the member is not that file.
fn read_member(out: &mut impl Read, name: &str) -> io::Result<Result<Vec<u8>, String>> {
    let mut header = [0; BLOCK];
    out.read_exact(&mut header)?;
    let field = |range: std::ops::Range<usize>| {
        let bytes = &header[range];
        let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
        String::from_utf8_lossy(&bytes[..end]).trim().to_owned()
    };
    let member = field(0..100);
    let member = member.strip_prefix("./").unwrap_or(&member);
    // A regular file's type is `0`, or NUL in tars older than POSIX.1-1988.
    let regular = matches!(header[156], b'0' | 0);
    if member != name || !regular {
        return Ok(Err(format!(
            "the pack's first member is {member:?}, not the file {name}"
        )));
    }
    let Ok(size) = usize::from_str_radix(&field(124..136), 8) else {
        return Ok(Err(format!(
            "the pack's {name} has the size {:?}",
            field(124..136)
        )));
    };
    let mut content = vec![0; size.div_ceil(BLOCK) * BLOCK];
    out.read_exact(&mut content)?;
    content.truncate(size);
    Ok(Ok(content))
}

/// Runs `download`, and once more if it fails, since a download the network cut short usually
/// arrives whole the second time. `staging` is emptied between the two. A command that was told
/// to stop does not start again.
pub(super) fn twice<T>(
    staging: &Path,
    download: impl Fn() -> Result<T, String>,
) -> Result<T, String> {
    let first = match download() {
        Err(error) if !crate::steps::current().is_some_and(|activity| activity.cancelled()) => {
            error
        }
        result => return result,
    };
    eprintln!("ignite: downloading the cloud build pack once more: {first}");
    super::clear(staging)?;
    download()
}

/// One part being downloaded.
struct Download {
    name: String,
    to: PathBuf,
    bytes: u64,
    child: Result<Child, String>,
}

impl Download {
    fn start(url: &str, dir: &Path, name: &str, bytes: u64) -> Self {
        let to = dir.join(name);
        let child = Command::new("curl")
            .args(["-fsS", "--retry", "2", "-o"])
            .arg(&to)
            .arg(format!("{url}/{name}"))
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{name}: curl: {e}"));
        Self {
            name: name.to_owned(),
            to,
            bytes,
            child,
        }
    }
}

/// Feeds each completed download into `stdin` in order. Only after deleting the part does
/// it start another download, so the window used to plan disk space bounds the files on disk.
fn feed(
    url: &str,
    parts: &[(String, u64)],
    dir: &Path,
    mut stdin: ChildStdin,
    stop: &AtomicBool,
) -> Result<u64, String> {
    let mut total = 0;
    let mut parts = parts
        .iter()
        .map(|(part, bytes)| Download::start(url, dir, part, *bytes));
    let mut downloads: VecDeque<_> = parts.by_ref().take(DOWNLOADS).collect();
    while let Some(download) = downloads.pop_front() {
        let result = finish(download, stop).and_then(|to| {
            let fed = fs::File::open(&to)
                .and_then(|mut part| io::copy(&mut part, &mut stdin))
                .map_err(|e| format!("feeding {} to zstd: {e}", to.display()));
            let removed =
                fs::remove_file(&to).map_err(|e| format!("removing {}: {e}", to.display()));
            fed.and_then(|bytes| removed.map(|()| bytes))
        });
        match result {
            Ok(bytes) => total += bytes,
            Err(error) => {
                stop_all(downloads);
                return Err(error);
            }
        }
        if stop.load(Ordering::Relaxed) {
            stop_all(downloads);
            return Err("the unpack was stopped".to_owned());
        }
        downloads.extend(parts.by_ref().take(1));
    }
    stdin
        .flush()
        .map_err(|e| format!("feeding zstd: {e}"))
        .map(|()| total)
}

/// Waits for `download` to complete, and returns its file when it has the size the index
/// gives.
fn finish(download: Download, stop: &AtomicBool) -> Result<PathBuf, String> {
    let Download {
        name,
        to,
        bytes,
        child,
    } = download;
    let mut child = child?;
    let status = loop {
        if stop.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(&to);
            return Err("the unpack was stopped".to_owned());
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => thread::sleep(POLL),
            Err(error) => return Err(format!("{name}: curl: {error}")),
        }
    };
    if !status.success() {
        let mut stderr = String::new();
        if let Some(mut pipe) = child.stderr.take() {
            let _ = pipe.read_to_string(&mut stderr);
        }
        let _ = fs::remove_file(&to);
        return Err(format!(
            "downloading the pack: {name}: curl {status}: {}",
            stderr.trim()
        ));
    }
    let got = fs::metadata(&to).map_or(0, |m| m.len());
    if got != bytes {
        let _ = fs::remove_file(&to);
        return Err(format!(
            "downloading the pack: {name} is {got} bytes, not {bytes}"
        ));
    }
    Ok(to)
}

/// Ends every download of `downloads` and deletes what each wrote.
fn stop_all(downloads: VecDeque<Download>) {
    for download in downloads {
        if let Ok(mut child) = download.child {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = fs::remove_file(&download.to);
    }
}
