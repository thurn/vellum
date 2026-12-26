//! The paths from a build script's `OUT_DIR` to the crate it writes sources for, which must
//! still hold after a target directory is moved.
//!
//! It uses the standard library alone, because its test compiles this file into the build
//! script of a package of its own.

use std::path::{Path, PathBuf};

/// `to` as a path from the directory `from`, with `/` between its parts; `to` itself where
/// they share no root, as on two drives. Both are resolved first: the compiler follows the
/// `..` of the result through the real directories, so a link on the way would mislead it.
pub(crate) fn relative(from: &Path, to: &Path) -> String {
    let resolved = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let (from, to) = (resolved(from), resolved(to));
    let (from, to): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    if shared == 0 {
        return to.iter().collect::<PathBuf>().display().to_string();
    }
    let up = std::iter::repeat_n("..".to_string(), from.len() - shared);
    let down = to[shared..]
        .iter()
        .map(|part| part.as_os_str().to_string_lossy().into_owned());
    up.chain(down).collect::<Vec<_>>().join("/")
}

/// Tells Cargo to run the script again when the [`relative`] path from `out_dir` no longer
/// reaches the crate at `crate_dir`.
///
/// A generated source names the crate's files by that path, and it depends on where the target
/// directory is as well as where the checkout is: a cloud build pack's count-gate folder is
/// built beside one checkout and restored into a home directory at another depth from the
/// container's. Cargo sees no changed input there, so it kept the old source, and the crate
/// failed to compile with "file not found for module". The watched path is the crate's
/// manifest as reached from `OUT_DIR`. Cargo rewrites the `OUT_DIR` at its start to where the
/// folder is now, so the manifest is missing exactly when the relative path no longer holds,
/// and a missing watched file makes Cargo run the script.
pub(crate) fn watch_location(out_dir: &Path, crate_dir: &Path) {
    let manifest = out_dir
        .join(relative(out_dir, crate_dir))
        .join("Cargo.toml");
    println!("cargo:rerun-if-changed={}", manifest.display());
}
