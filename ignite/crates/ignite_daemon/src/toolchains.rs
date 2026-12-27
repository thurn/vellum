//! The compiler releases that rustup keeps on this machine, for the hub's inventory, and the
//! compiler that a checkout selects.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use ignite_core::toolchain::{Installed, is_release};
use ignite_core::traits::{Error, Result};

/// Every exact release installed on this machine, or `None` where rustup's directory cannot be
/// read. It reads a few small files and starts no process, so each heartbeat can carry it.
pub(crate) fn installed() -> Option<Vec<Installed>> {
    let var = |name: &str| std::env::var_os(name);
    let rustup = var("RUSTUP_HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .or_else(|| ignite_core::config::home_dir(var).map(|home| home.join(".rustup")))?;
    installed_in(&rustup)
}

fn installed_in(rustup: &Path) -> Option<Vec<Installed>> {
    let mut found: Vec<Installed> = std::fs::read_dir(rustup.join("toolchains"))
        .ok()?
        .flatten()
        .filter_map(|entry| {
            // A directory is named after its channel and the host, such as
            // `1.98.1-aarch64-apple-darwin`.
            let name = entry.file_name().into_string().ok()?;
            let (version, _host) = name.split_once('-')?;
            if !is_release(version) {
                return None;
            }
            // An interrupted installation has no list of components or no compiler.
            let dir = entry.path();
            let compiler = format!("rustc{}", std::env::consts::EXE_SUFFIX);
            if !dir.join("bin").join(compiler).is_file() {
                return None;
            }
            let components = std::fs::read_to_string(dir.join("lib/rustlib/components")).ok()?;
            Some(Installed {
                version: version.to_owned(),
                components: components
                    .lines()
                    .map(str::to_owned)
                    .collect::<BTreeSet<_>>(),
            })
        })
        .collect();
    found.sort_by(|a, b| a.version.cmp(&b.version));
    Some(found)
}

/// The compiler every input hash of the checkout at `repo` includes: `rustc --version`, run
/// there so that its toolchain file applies. Where it does not run there is no identity to
/// hash: an empty one would give trees with different compilers the same keys.
pub(crate) fn selected(repo: &Path) -> Result<String> {
    selected_by("rustc", repo)
}

fn selected_by(program: &str, repo: &Path) -> Result<String> {
    let failed = |why: &str| {
        Error::Invalid(format!(
            "cannot read the compiler of {}: {why}",
            repo.display()
        ))
    };
    let out = Command::new(program)
        .arg("--version")
        .current_dir(repo)
        .output()
        .map_err(|e| failed(&e.to_string()))?;
    let version = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if !out.status.success() || version.is_empty() {
        return Err(failed(String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let dir = ignite_core::test_files::temp_dir()
            .join(format!("ignite-toolchains-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn lists_whole_releases_and_leaves_out_channels_and_broken_installations() {
        let rustup = dir("installed");
        let compiler = format!("rustc{}", std::env::consts::EXE_SUFFIX);
        for (name, whole) in [
            ("1.98.1-aarch64-apple-darwin", true),
            ("1.101.0-aarch64-apple-darwin", true),
            ("1.102.0-aarch64-apple-darwin", false),
            ("stable-aarch64-apple-darwin", true),
        ] {
            let toolchain = rustup.join("toolchains").join(name);
            std::fs::create_dir_all(toolchain.join("lib/rustlib")).unwrap();
            std::fs::create_dir_all(toolchain.join("bin")).unwrap();
            std::fs::write(
                toolchain.join("lib/rustlib/components"),
                "rustc-aarch64-apple-darwin\nclippy-preview-aarch64-apple-darwin\n",
            )
            .unwrap();
            if whole {
                std::fs::write(toolchain.join("bin").join(&compiler), "").unwrap();
            }
        }

        let found = installed_in(&rustup).unwrap();

        let versions: Vec<_> = found.iter().map(|i| i.version.as_str()).collect();
        assert_eq!(versions, ["1.101.0", "1.98.1"]);
        assert!(
            found[0]
                .components
                .contains("clippy-preview-aarch64-apple-darwin")
        );
        assert_eq!(installed_in(&rustup.join("absent")), None);
        let _ = std::fs::remove_dir_all(&rustup);
    }

    #[test]
    fn a_compiler_that_does_not_run_is_an_error_and_not_an_empty_version() {
        let repo = dir("selected");
        let error = selected_by("ignite-no-such-compiler", &repo).unwrap_err();
        assert!(error.to_string().contains("cannot read the compiler of"));
        let _ = std::fs::remove_dir_all(&repo);
    }
}
