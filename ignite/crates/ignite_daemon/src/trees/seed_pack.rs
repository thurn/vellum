//! Seeding a cloud session's checkout from a packed build that a fleet machine made of a
//! `staging` commit and the hub copied to a public mirror (`[hub.mirror] url`).
//!
//! A container starts with no build of the commit it leases, and on 2026-12-01 a container's
//! first build of the engine's tests took 2,096 s on its 4 cores. A fleet machine on the same
//! operating system keeps a build of the newest `staging` tip with the container's Cargo settings and
//! packs it as `cloud-target-<commit>.tar.zst`: a `zstd` tar of the repository's Cargo target
//! directories (without `incremental/`) and `cloud-pack.json`, which names the machine's
//! checkout (`root`), its `CARGO_HOME`, its `rustc -V`, and the modification time of every file
//! git lists and every directory of the checkout outside the target directories. The mirror
//! stores the pack in parts: `<name>.parts` lists each part's object name and size, one per
//! line, and is written after every part, so a missing index means the pack is not there.
//!
//! [`Trees::unpack_cloud_pack`] takes the pack of the leased commit or of its nearest
//! first-parent ancestor (including the mirror's recent-pack index), downloads its parts with
//! `curl` and unpacks them beside the checkout as they arrive (`seed_stream.rs`). The manifest
//! is the pack's first member, so it is read and checked before anything is written, and when
//! the disk is short the largest target directories, or parts of them, are left out
//! (`seed_fit.rs`). Then, as a seed from another tree does
//! (`seed.rs`), it makes the build look to Cargo as it looked on the machine that made it:
//!
//! - Each file whose content at the leased commit is its content at the pack's commit takes the
//!   recorded time. Every other file (changed between the two commits, uncommitted, or not in
//!   the pack's list) is touched now, so the units that read it are rebuilt. `seed_times.rs`
//!   keeps every unpacked output older than that, whatever the other machine's clock said.
//! - Each directory takes the recorded time unless an entry directly in it was added or deleted
//!   since (a rename is both), because several build scripts watch a directory.
//! - The machine's checkout in Cargo's dependency files and build scripts' output is rewritten to
//!   this checkout. For `CARGO_HOME`, Cargo hashes the absolute path of every registry crate's
//!   source into each unit's fingerprint JSON (`path`), which `rewrite_target` cannot rewrite; so
//!   unpacking instead points the pack's `CARGO_HOME` path as a symlink to this machine's
//!   `CARGO_HOME` and records it beside the checkout for builds and checks to pass as
//!   `CARGO_HOME`. When that symlink cannot be placed (for example on Windows or when the path is
//!   already a real directory), unpacking falls back to rewriting `CARGO_HOME` in dependency
//!   files and build script outputs.
//! - A path compiled into a binary or rlib that Cargo keeps as fresh (`env!("CARGO_MANIFEST_DIR")`,
//!   `env!("OUT_DIR")`, `file!()`) still names the machine's checkout, and no rewrite reaches it:
//!   a build script's generated list of data files, or a test that loads a fixture by it, read
//!   paths that do not exist here. So when the pack's `root` is missing here, unpacking places it
//!   as a symlink to this checkout in the same way, and records it beside the checkout. A `root`
//!   that is a real directory is left alone, and only the rewrite applies.
//!
//! The manifest may also list folders that go outside the checkout (`outside`), each at a path
//! under the home directory: a build that a tool keeps there, such as one in a target directory
//! of its own. Each is rewritten the same way, plus the path it was built at to the path it goes
//! to, and each of its `stamps` (a file whose whole content names the checkout that built the
//! folder) is rewritten to name this checkout. Such a folder replaces what is at its path before
//! the checkout's own directories are swapped.
//!
//! Only then are the checkout's target directories swapped for the unpacked ones, by renames, so
//! a failure or a killed process before the swap leaves the checkout's own build as it was. A
//! pack built by another `rustc` is never swapped in, since Cargo would rebuild all of it.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use ignite_core::ids::{Commit, TreeId};
use serde::Deserialize;

#[path = "seed_products.rs"]
mod products;
pub use products::Product;
pub(super) use products::discarded;
pub(crate) use products::rebuild_reason;

use super::Trees;
use super::seed::{path_pair, rewrite_target};
pub use fit::{NoRoom, Shortfall};
pub use lookup::fetch;
use lookup::{Fetch, Found};
pub use outside::PackProbe;
pub(crate) use outside::keep_outside;
use outside::wanted_outside;
use stream::{Failure, Stream, twice};

/// The file at the pack's root that describes it.
const MANIFEST: &str = "cloud-pack.json";

/// The pack format this code reads.
const VERSION: u32 = 1;

/// `cloud-pack.json`.
#[derive(Deserialize)]
struct Manifest {
    version: u32,
    commit: String,
    root: String,
    cargo_home: String,
    rustc: String,
    /// Each path relative to the root, with its modification time in nanoseconds since the
    /// epoch.
    times: Vec<(String, u64)>,
    /// The folders that go outside the checkout. A pack from before they existed has none.
    #[serde(default)]
    outside: Vec<Outside>,
    /// The unpacked bytes of each folder at the pack's root: its target directories and its
    /// `outside` folders. A pack from before they were recorded has none, and is unpacked
    /// whole.
    #[serde(default)]
    sizes: Vec<(String, u64)>,
    /// The unpacked bytes of folders inside those of `sizes` that may be left out on their own
    /// when the disk is short (`seed_fit.rs`). A pack from before they were recorded has none.
    #[serde(default)]
    parts: Vec<(String, u64)>,
    #[serde(default)]
    products: Option<Vec<Product>>,
}

/// A folder of the pack that goes under the home directory rather than into the checkout.
#[derive(Clone, Deserialize)]
struct Outside {
    /// The folder at the pack's root.
    dir: String,
    /// Where it goes, relative to the home directory.
    home: String,
    /// The absolute path it was built at, rewritten to where it goes.
    built_at: String,
    /// Files in it, relative to it, whose whole content is the checkout that built it.
    #[serde(default)]
    stamps: Vec<String>,
    /// Check families that use this folder; when non-empty, deferred until one of them runs.
    #[serde(default)]
    families: Vec<String>,
}

/// What a pack seed did.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The checkout's target directories were replaced by the pack of `commit`, `behind`
    /// first-parent commits before the leased one.
    Unpacked {
        commit: Commit,
        behind: usize,
        products: Option<Vec<Product>>,
        age_seconds: Option<u64>,
        bytes: u64,
        /// The target directories replaced, relative to the checkout.
        dirs: Vec<String>,
        /// How many files git lists that were touched now rather than given the pack's time.
        touched: usize,
        /// The folders placed outside the checkout, as absolute paths.
        outside: Vec<PathBuf>,
        /// The target directories left out for lack of disk space, if any were.
        shortfall: Option<Shortfall>,
    },
    /// Nothing was changed, for the reason given.
    Skipped(String),
    /// Nothing was changed, because the pack holds nothing for the build about to run.
    NotUseful(String),
    /// Nothing was changed, because the disk has no room for the pack.
    NoRoom(NoRoom),
    /// Nothing was changed, because this command, which the caller did not start, is using the
    /// checkout's build directories.
    InUse(String),
}

impl Outcome {
    /// Whether a pack was applied, and why not, for the hub's record of a contended refresh.
    pub(super) fn applied(&self) -> String {
        match self {
            Self::Unpacked { commit, .. } => format!("applied the pack of {commit}"),
            Self::Skipped(reason) | Self::NotUseful(reason) => {
                format!("no pack applied: {reason}")
            }
            Self::NoRoom(short) => format!("no pack applied: {short}"),
            Self::InUse(command) => format!("no pack applied: {command} is using the directories"),
        }
    }
}

/// One unpack, as [`unpack`] needs it.
pub struct Pack<'a> {
    /// The mirror's address, without a trailing `/`.
    pub url: &'a str,
    pub checkout: &'a Path,
    /// The directories of the checkout that may be Cargo target directories; those the pack
    /// holds are replaced.
    pub dirs: &'a [String],
    /// `rustc -V` here.
    pub rustc: &'a str,
    /// This machine's `CARGO_HOME`.
    pub cargo_home: &'a Path,
    /// The home directory, under which the pack's `outside` folders go.
    pub home: &'a Path,
    /// The commit the checkout's build was recorded at, if any.
    pub built: Option<&'a Commit>,
    /// Path patterns whose workspace's target directory is never left out for lack of space
    /// (`seed_fit.rs`): `[pool.cloud] repack_paths`.
    pub required: &'a [String],
    /// Additional startup policy, in bytes. Zero uses the normal download and build margin.
    pub reserve: u64,
    /// The free bytes of the volume holding a path, `None` when unknown: [`free_bytes`] in the
    /// daemon, a fixed number in a test.
    pub free: &'a dyn Fn(&Path) -> Option<u64>,
    /// Optional fallback commit (such as the `repository.staging` tip) to search
    /// when `HEAD` and its first-parent ancestors have no usable pack (missing, incompatible, or
    /// too large for the free disk).
    pub fallback: Option<&'a Commit>,
}

/// The free bytes of the volume holding `path`.
pub fn free_bytes(path: &Path) -> Option<u64> {
    ignite_os::system::disk_free_bytes(path).ok()
}

impl Trees {
    /// After an unpack, records the pack's commit as the tree's build and in the file beside
    /// the checkout that [`recorded`] reads.
    pub(super) fn took(
        &self,
        tree: &TreeId,
        checkout: &Path,
        outcome: &Outcome,
    ) -> Result<(), String> {
        if let Outcome::Unpacked {
            commit, products, ..
        } = outcome
        {
            products::remember(checkout, commit, products.as_deref());
            self.record_seed(tree, "pack", commit);
            self.measure_build(tree, None);
            self.record_build(tree, commit)
                .map_err(|error| error.to_string())?;
            let file = record_file(checkout);
            fs::write(&file, format!("{commit}\n"))
                .map_err(|e| format!("{}: {e}", file.display()))?;
        }
        Ok(())
    }
}

/// The file beside the checkout that names the commit of the last pack unpacked into it. The
/// tree's recorded build (`built_commit`) moves on with each build, so it cannot say which
/// pack the target directories came from.
pub(super) fn record_file(checkout: &Path) -> PathBuf {
    let name = checkout
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    checkout.with_file_name(format!(".{name}.cloud-pack-commit"))
}

/// The commit of the last pack unpacked into `checkout`, if one was.
pub(super) fn recorded(checkout: &Path) -> Option<Commit> {
    let text = fs::read_to_string(record_file(checkout)).ok()?;
    Commit::new(text.trim()).ok()
}

/// The file beside `checkout` that names the `CARGO_HOME` path the last unpacked pack was built
/// with, when that path is symlinked to this machine's `CARGO_HOME`.
fn cargo_home_file(checkout: &Path) -> PathBuf {
    let name = checkout
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    checkout.with_file_name(format!(".{name}.cloud-pack-cargo-home"))
}

/// The `CARGO_HOME` path builds and checks in `checkout` should pass to Cargo so registry crate
/// source paths match the unpacked pack's fingerprints, if one was recorded and still exists.
pub(crate) fn pack_cargo_home(checkout: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(cargo_home_file(checkout)).ok()?;
    let path = PathBuf::from(text.trim());
    (!path.as_os_str().is_empty() && path.exists()).then_some(path)
}

/// The `CARGO_HOME` variable that every Cargo command in `checkout` needs: a product's build, a
/// check, and an exploration family's `next` and `run`. One that runs without it sees every
/// registry crate at a different path from the build's, so Cargo compiles them all again. The
/// nightly `fuzz` audits of 2026-12-16 and 2026-12-17 ran their commands without it on cloud
/// containers seeded from a pack: each command recompiled the dependencies on one core until
/// its limit of about 450 seconds ended it, and the nights produced no result.
pub(crate) fn pack_cargo_env(checkout: &Path) -> Option<(String, String)> {
    pack_cargo_home(checkout)
        .map(|home| ("CARGO_HOME".to_owned(), home.to_string_lossy().into_owned()))
}

/// Records `home` as the pack's `CARGO_HOME` for `checkout`, as unpacking a pack does.
#[cfg(test)]
pub(crate) fn record_pack_cargo_home(checkout: &Path, home: &Path) {
    fs::write(cargo_home_file(checkout), format!("{}\n", home.display())).unwrap();
}

/// The file beside `checkout` that names the pack's `root` when unpacking placed it as a symlink
/// to `checkout`.
fn root_file(checkout: &Path) -> PathBuf {
    let name = checkout
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    checkout.with_file_name(format!(".{name}.cloud-pack-root"))
}

/// Points `alias` at `local`, creating `local` and the parents of `alias` as needed: the pack's
/// `CARGO_HOME` at this machine's, so Cargo hashes the exact same registry source paths as the
/// machine that built the pack, or the pack's `root` at this checkout, so paths compiled into
/// its binaries resolve. A symlink already at `alias` is replaced by an atomic rename. Returns
/// `true` when `alias` now resolves to `local`, or `false` when the alias cannot be placed (for
/// example when `alias` is already a real directory belonging to something else, or on non-Unix
/// systems).
fn alias_path(alias: &Path, local: &Path) -> bool {
    if alias.as_os_str().is_empty() {
        return false;
    }
    if alias == local {
        return true;
    }
    #[cfg(unix)]
    {
        if fs::create_dir_all(local).is_err() {
            return false;
        }
        let target = ignite_os::paths::canonicalize(local).unwrap_or_else(|_| local.to_path_buf());
        if alias == target {
            return true;
        }
        match fs::symlink_metadata(alias) {
            Ok(meta) if meta.file_type().is_symlink() => {
                if fs::read_link(alias).is_ok_and(|existing| existing == target) {
                    return true;
                }
            }
            Ok(_) => {
                return ignite_os::paths::canonicalize(alias)
                    .is_ok_and(|existing| existing == target);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let Some(parent) = alias.parent() else {
                    return false;
                };
                if fs::create_dir_all(parent).is_err() {
                    return false;
                }
            }
            Err(_) => return false,
        }
        let Some(name) = alias.file_name().and_then(|n| n.to_str()) else {
            return false;
        };
        let partial = alias.with_file_name(format!(".{name}.ignite-{}", std::process::id()));
        let _ = fs::remove_file(&partial);
        if std::os::unix::fs::symlink(&target, &partial).is_err() {
            return false;
        }
        if fs::rename(&partial, alias).is_err() {
            let _ = fs::remove_file(&partial);
            return false;
        }
        true
    }
    #[cfg(not(unix))]
    {
        false
    }
}

/// Finds, checks and unpacks the pack for `pack.checkout`'s commit, falling back to
/// `pack.fallback` when `HEAD` has no usable pack. See the module documentation.
pub fn unpack(pack: &Pack) -> Result<Outcome, String> {
    outside::unpack(pack)
}

/// A pack's manifest, what was left out for lack of space, and the pack's compressed bytes.
type Downloaded = (Manifest, Option<Shortfall>, u64);

/// Starts the download of the pack `found` through `staging`, and plans what of it to extract
/// from its manifest. The inner error is the outcome of an unpack that cannot use this pack.
fn open(
    pack: &Pack,
    found: &Found,
    staging: &Path,
    targets: &[String],
    wanted: Option<&str>,
) -> Result<Result<(Stream, Manifest, outside::FitPlan), Outcome>, Failure> {
    let space = match fit::download_space(&found.parts, (pack.free)(staging), pack.reserve) {
        Ok(space) => space,
        Err(short) => return Ok(Err(Outcome::NoRoom(short))),
    };
    let _step = crate::steps::during("reading the cloud build pack manifest");
    let mut stream = Stream::start(pack.url, &found.parts, staging)?;
    let manifest = match read_manifest(&stream.first_member(MANIFEST)?, found, pack.rustc)? {
        Ok(manifest) => manifest,
        Err(reason) => return Ok(Err(Outcome::Skipped(reason))),
    };
    let wanted_homes = outside::wanted_outside(pack.checkout);
    let plan = match outside::plan_fit(&manifest, targets, pack.required, &wanted_homes, space) {
        Ok(plan) => plan,
        Err(short) => return Ok(Err(Outcome::NoRoom(short))),
    };
    if let Some(wanted) = wanted
        && let Some(missing) = absent(&manifest, targets, &plan.left_out, wanted)
    {
        // Dropping the stream ends the rest of the download.
        return Ok(Err(Outcome::NotUseful(format!(
            "the pack of {} holds nothing for {wanted}: it has no {missing} that fits",
            found.commit
        ))));
    }
    Ok(Ok((stream, manifest, plan)))
}

/// Why an unpack of `found` would change nothing, from the pack's manifest and the free disk
/// alone. It runs without the checkout's command lock, so it uses a staging directory of its own.
fn unusable(pack: &Pack, found: &Found, wanted: Option<&str>) -> Result<Option<Outcome>, String> {
    let staging = staging(pack.checkout).with_extension("cloud-pack-look");
    clear(&staging)?;
    let targets = outermost(pack.dirs);
    let opened = twice(&staging, || {
        // Dropping the stream ends the rest of the download.
        Ok(open(pack, found, &staging, &targets, wanted)?.err())
    });
    let _ = fs::remove_dir_all(&staging);
    opened
}

/// Downloads the pack `found` through `staging` and extracts what fits the disk into `new`.
/// The inner error is the outcome of an unpack that cannot use this pack.
fn download(
    pack: &Pack,
    found: &Found,
    staging: &Path,
    targets: &[String],
    wanted: Option<&str>,
    new: &Path,
) -> Result<Result<Downloaded, Outcome>, Failure> {
    let (stream, manifest, plan) = match open(pack, found, staging, targets, wanted)? {
        Ok(opened) => opened,
        Err(outcome) => return Ok(Err(outcome)),
    };
    fs::create_dir_all(new).map_err(|e| format!("{}: {e}", new.display()))?;
    let _step = crate::steps::during("downloading and extracting the cloud build pack");
    let bytes = stream.extract_rest(new, &plan.left_out)?;
    Ok(Ok((manifest, plan.shortfall, bytes)))
}

/// The directory of `targets` holding `wanted`, when the unpack would not bring it: the pack
/// lacks it, or `wanted` lies in a folder that is left out. A pack that records no sizes is taken to hold everything.
fn absent(
    manifest: &Manifest,
    targets: &[String],
    left_out: &[String],
    wanted: &str,
) -> Option<String> {
    let dir = targets
        .iter()
        .find(|dir| Path::new(wanted).starts_with(dir))?;
    let held = manifest.sizes.is_empty() || manifest.sizes.iter().any(|(name, _)| name == dir);
    let dropped = left_out
        .iter()
        .any(|out| Path::new(wanted).starts_with(out));
    (!held || dropped).then(|| dir.clone())
}

/// [`unpack`] once a pack is found, using `staging` beside the checkout. A pack that would not
/// bring `wanted`, the directory the next build compiles into, is left after its manifest.
fn unpack_in(
    pack: &Pack,
    found: &Found,
    wanted: Option<&str>,
    staging: &Path,
    before_replace: impl FnOnce() -> Result<(), String>,
) -> Result<Outcome, String> {
    unpack_in_scoped(pack, found, wanted, staging, None, before_replace)
}

/// Like [`unpack_in`], but when `time_prefixes` is `Some`, only sets mtimes for files listed in
/// the pack's manifest or under `time_prefixes`, and skips overwriting the checkout's deferred
/// `outside` and `products` state.
fn unpack_in_scoped(
    pack: &Pack,
    found: &Found,
    wanted: Option<&str>,
    staging: &Path,
    time_prefixes: Option<&[String]>,
    before_replace: impl FnOnce() -> Result<(), String>,
) -> Result<Outcome, String> {
    let checkout = pack.checkout;
    let targets = outermost(pack.dirs);
    let new = staging.join("new");
    // Nothing outside `staging` is touched until the whole pack has arrived.
    let downloaded = twice(staging, || {
        download(pack, found, staging, &targets, wanted, &new)
    })?;
    let (manifest, shortfall, bytes) = match downloaded {
        Ok(downloaded) => downloaded,
        Err(outcome) => return Ok(outcome),
    };
    let dirs: Vec<String> = targets
        .into_iter()
        .filter(|dir| new.join(dir).is_dir())
        .collect();
    if dirs.is_empty() {
        return Err("the pack holds none of the checkout's target directories".to_owned());
    }
    let _step = crate::steps::during("preparing the cloud build pack outputs");
    let manifest_cargo_home = Path::new(manifest.cargo_home.trim_end_matches('/'));
    let aliased_cargo_home = alias_path(manifest_cargo_home, pack.cargo_home);
    let manifest_root = Path::new(manifest.root.trim_end_matches('/'));
    // Only a missing `root`, or a symlink an earlier unpack placed, is pointed here: a real
    // directory belongs to something else (`alias_path` would accept one that resolves here).
    let aliased_root = manifest_root != checkout
        && match fs::symlink_metadata(manifest_root) {
            Ok(meta) => meta.file_type().is_symlink(),
            Err(error) => error.kind() == std::io::ErrorKind::NotFound,
        }
        && alias_path(manifest_root, checkout);
    let mut pairs = vec![path_pair(manifest_root, checkout)];
    if !aliased_cargo_home {
        pairs.push(path_pair(manifest_cargo_home, pack.cargo_home));
    }
    for dir in &dirs {
        rewrite_target(&new.join(dir), &pairs).map_err(|e| format!("rewriting {dir}: {e}"))?;
    }
    let ceiling = times::ceiling();
    times::cap(&new, ceiling)?;
    // Everything git says is read before the checkout is touched.
    let times = times::times_scoped(checkout, &found.commit, &manifest, ceiling, time_prefixes)?;
    let outside = place_outside(pack, &manifest, &new, staging, &pairs)?;
    before_replace()?;
    let _step = crate::steps::during("installing the cloud build pack outputs");
    let old = staging.join("old");
    for dir in outermost(pack.dirs).iter().filter(|d| !dirs.contains(d)) {
        times::age_kept(&checkout.join(dir), &times)?;
    }
    for dir in &dirs {
        let (from, aside) = (checkout.join(dir), old.join(dir));
        if from.exists() {
            fs::create_dir_all(aside.parent().unwrap_or(&old))
                .and_then(|()| fs::rename(&from, &aside))
                .map_err(|e| format!("moving {dir} aside: {e}"))?;
        }
    }
    for dir in &dirs {
        let to = checkout.join(dir);
        if let Some(parent) = to.parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::rename(new.join(dir), &to).map_err(|e| format!("moving the pack's {dir} in: {e}"))?;
    }
    let touched = times.iter().filter(|entry| entry.time.is_none()).count();
    times::apply(checkout, &times, &dirs)?;
    let cargo_home_record = cargo_home_file(checkout);
    if aliased_cargo_home {
        fs::write(
            &cargo_home_record,
            format!("{}\n", manifest_cargo_home.display()),
        )
        .map_err(|e| format!("{}: {e}", cargo_home_record.display()))?;
    } else {
        let _ = fs::remove_file(&cargo_home_record);
    }
    let root_record = root_file(checkout);
    if aliased_root {
        fs::write(&root_record, format!("{}\n", manifest_root.display()))
            .map_err(|e| format!("{}: {e}", root_record.display()))?;
    } else {
        let _ = fs::remove_file(&root_record);
    }
    let (products, age_seconds) = if time_prefixes.is_some() {
        (None, None)
    } else {
        outside::save_deferred(checkout, &found.commit, &outside::deferred(&manifest))?;
        (
            products::restored(checkout, manifest.products, shortfall.as_ref()),
            products::age(checkout, &found.commit),
        )
    };
    Ok(Outcome::Unpacked {
        products,
        age_seconds,
        commit: found.commit.clone(),
        behind: found.behind,
        bytes,
        dirs,
        touched,
        outside,
        shortfall,
    })
}

/// The pack's manifest from its text, or `Ok(Err)` with the reason this checkout cannot use it.
fn read_manifest(
    text: &[u8],
    found: &Found,
    rustc: &str,
) -> Result<Result<Manifest, String>, String> {
    let manifest: Manifest =
        serde_json::from_slice(text).map_err(|e| format!("the pack's {MANIFEST}: {e}"))?;
    if manifest.version != VERSION {
        return Ok(Err(format!(
            "the pack is version {}, and this reads version {VERSION}",
            manifest.version
        )));
    }
    if manifest.commit != found.commit.as_str() {
        return Err(format!(
            "the pack named for {} says it was built at {}",
            found.commit, manifest.commit
        ));
    }
    if manifest.rustc.trim() != rustc.trim() {
        return Ok(Err(format!(
            "the pack was built by {}, and this checkout has {}",
            manifest.rustc.trim(),
            rustc.trim()
        )));
    }
    Ok(Ok(manifest))
}

/// Rewrites each of the manifest's `outside` folders that the pack unpacked into `new`, and
/// moves it to its path under the home directory, moving what was there into `staging`. Returns
/// the paths it filled.
fn place_outside(
    pack: &Pack,
    manifest: &Manifest,
    new: &Path,
    staging: &Path,
    pairs: &[(Vec<u8>, Vec<u8>)],
) -> Result<Vec<PathBuf>, String> {
    let checkout = ignite_os::paths::canonicalize(pack.checkout)
        .unwrap_or_else(|_| pack.checkout.to_path_buf());
    let mut placed = Vec::new();
    for entry in &manifest.outside {
        let paths = [&entry.dir, &entry.home].into_iter().chain(&entry.stamps);
        if let Some(bad) = paths.into_iter().find(|path| !relative_inside(path)) {
            return Err(format!(
                "the pack's {MANIFEST} names {bad:?} for {:?}, which is not a relative path \
                 inside its folder",
                entry.dir
            ));
        }
        let from = new.join(&entry.dir);
        if !from.is_dir() {
            continue;
        }
        let to = pack.home.join(&entry.home);
        let mut pairs = pairs.to_vec();
        pairs.push(path_pair(
            Path::new(entry.built_at.trim_end_matches('/')),
            &to,
        ));
        rewrite_target(&from, &pairs).map_err(|e| format!("rewriting {}: {e}", entry.dir))?;
        for stamp in &entry.stamps {
            fs::write(from.join(stamp), format!("{}\n", checkout.display()))
                .map_err(|e| format!("writing {stamp} in {}: {e}", entry.dir))?;
        }
        let aside = staging.join("old-outside").join(&entry.dir);
        if to.exists() {
            fs::create_dir_all(aside.parent().unwrap_or(staging))
                .and_then(|()| fs::rename(&to, &aside))
                .map_err(|e| format!("moving {} aside: {e}", to.display()))?;
        }
        if let Some(parent) = to.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(error) = fs::rename(&from, &to) {
            let _ = fs::rename(&aside, &to);
            return Err(format!(
                "moving the pack's {} to {}: {error}",
                entry.dir,
                to.display()
            ));
        }
        placed.push(to);
    }
    Ok(placed)
}

/// Whether `path` is a non-empty relative path with no `..`, so that it stays inside the
/// directory it is joined to.
fn relative_inside(path: &str) -> bool {
    !path.is_empty()
        && Path::new(path)
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

/// The directories of `dirs` that lie inside no other of them.
fn outermost(dirs: &[String]) -> Vec<String> {
    dirs.iter()
        .filter(|dir| {
            !dirs
                .iter()
                .any(|outer| outer != *dir && dir.starts_with(&format!("{outer}/")))
        })
        .cloned()
        .collect()
}

/// The directory beside the checkout where a pack is downloaded and unpacked: on the same
/// volume, so the unpacked directories move in by rename, and outside the worktree.
pub(super) fn staging(checkout: &Path) -> PathBuf {
    let name = checkout
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    checkout.with_file_name(format!(".{name}.cloud-pack"))
}

/// Empties `staging`, which a process killed during an earlier unpack may have left full.
pub(super) fn clear(staging: &Path) -> Result<(), String> {
    match fs::remove_dir_all(staging) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!("{}: {error}", staging.display()));
        }
        _ => {}
    }
    fs::create_dir_all(staging).map_err(|e| format!("{}: {e}", staging.display()))
}

/// `rustc -V` in the checkout, whose toolchain file may choose the compiler.
pub(super) fn rustc_version(checkout: &Path) -> Result<String, String> {
    let out = Command::new("rustc")
        .arg("-V")
        .current_dir(checkout)
        .output()
        .map_err(|e| format!("rustc -V: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "rustc -V: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// This machine's `CARGO_HOME`: the variable, or `.cargo` in the home directory.
pub(super) fn cargo_home() -> Result<PathBuf, String> {
    if let Some(home) = std::env::var_os("CARGO_HOME").filter(|h| !h.is_empty()) {
        return Ok(PathBuf::from(home));
    }
    Ok(home()?.join(".cargo"))
}

/// The home directory: `HOME`, or `USERPROFILE` on Windows.
pub(super) fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| "neither HOME nor USERPROFILE is set".to_owned())
}

#[path = "seed_lock.rs"]
mod directories;
pub(super) use directories::Blocker;
use directories::{PackLock, lock_for_pack};

#[path = "seed_lookup.rs"]
mod lookup;

#[path = "seed_extra.rs"]
mod extra;
pub(super) use extra::PackBuilds;
#[path = "seed_repack.rs"]
mod repack;
pub use repack::NextBuild;
#[cfg(test)]
pub(crate) use repack::tests::{behind_its_mirror, local_pack_kind, running};

#[path = "seed_outside.rs"]
mod outside;
#[path = "seed_outside_reclaim.rs"]
mod outside_reclaim;
pub(crate) use outside_reclaim::{OutsideCleanup, OutsideReclaim};

#[path = "seed_room.rs"]
mod room;
#[path = "seed_stream.rs"]
mod stream;

#[path = "seed_fit.rs"]
mod fit;
#[path = "seed_times.rs"]
mod times;

#[cfg(test)]
#[path = "seed_pack_tests.rs"]
mod tests;
