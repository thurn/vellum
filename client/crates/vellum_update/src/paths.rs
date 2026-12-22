//! Where the update folder and the files in it are.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use crate::confined;

/// The text of the desktop entry that starts `host`. A path with a space is quoted as the
/// Desktop Entry specification's `Exec` rules say.
#[must_use]
pub fn linux_menu_entry(host: &Path) -> String {
    let mut quoted = String::from("\"");
    for ch in host.to_string_lossy().chars() {
        // Inside a quoted argument these characters need a backslash, and a backslash itself
        // needs two because the file is unescaped once before `Exec` is parsed.
        match ch {
            '\\' => quoted.push_str("\\\\\\\\"),
            '"' | '`' | '$' => {
                quoted.push_str("\\\\");
                quoted.push(ch);
            }
            '%' => quoted.push_str("%%"),
            _ => quoted.push(ch),
        }
    }
    quoted.push('"');
    format!(
        "[Desktop Entry]\nType=Application\nName=Vellum\nComment=Magic: The Gathering\n\
         Exec={quoted}\nIcon=com.playvellum\nTerminal=false\nCategories=Game;CardGame;\n"
    )
}

/// The update folder and the player data used to recover interrupted games.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    root: PathBuf,
    data: PathBuf,
}

impl Layout {
    /// The update folder under the data folder `data`.
    pub fn new(data: &Path) -> Layout {
        Layout {
            root: data.join("update"),
            data: data.to_owned(),
        }
    }

    /// The desktop host, its helper processes and the loaded library must all
    /// find the same versions, even when launched directly from the desktop menu.
    pub fn running(data: &Path) -> Self {
        #[cfg(all(target_os = "linux", feature = "updater"))]
        if let Ok(exe) = std::env::current_exe() {
            return Self::for_linux_host(data, &exe);
        }
        Self::new(data)
    }

    /// Resolve the installer's update location independently of player data.
    #[cfg(feature = "updater")]
    pub fn for_linux_host(data: &Path, exe: &Path) -> Self {
        use crate::host_replace::{HOST_VERSION, HostVersion};
        if let Some(dir) = exe.parent()
            && let Ok(bytes) = fs::read(dir.join(HOST_VERSION))
            && let Ok(version) = serde_json::from_slice::<HostVersion>(&bytes)
            && version.local_updates
        {
            return Self {
                root: dir.join("update"),
                data: data.to_owned(),
            };
        }
        Self::new(data)
    }

    /// `update/` itself.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The player data folder, which can be on a different drive.
    pub fn data_dir(&self) -> &Path {
        &self.data
    }

    /// `update/current.json`, which says which version runs.
    pub fn current_file(&self) -> PathBuf {
        self.root.join("current.json")
    }

    /// Locks writers of `current.json` across the host and library until the file is dropped.
    ///
    /// # Errors
    ///
    /// When the lock file cannot be opened or locked.
    pub fn lock_current(&self) -> io::Result<File> {
        confined::lock_current(&self.root)
    }

    /// `update/launches.json`, the host's log of its recent launches ([`crate::Launches`]).
    pub fn launches_file(&self) -> PathBuf {
        self.root.join("launches.json")
    }

    /// `update/versions/`, which holds one folder per version.
    pub fn versions(&self) -> PathBuf {
        self.root.join("versions")
    }

    /// `update/versions/<sha>/`, the folder of the version `sha`.
    pub fn version(&self, sha: &str) -> PathBuf {
        self.versions().join(sha)
    }

    /// `update/versions/<sha>/manifest.json`. It is written last, so a version folder that has
    /// one is complete.
    pub fn manifest(&self, sha: &str) -> PathBuf {
        self.version(sha).join(MANIFEST)
    }

    /// `update/versions/<sha>/manifest.sig`, the detached minisign signature of the manifest.
    pub fn signature(&self, sha: &str) -> PathBuf {
        self.version(sha).join(MANIFEST_SIG)
    }

    /// Whether the folder of version `sha` is complete: its manifest has been written as a
    /// regular file without traversing any symbolic link or reparse point in the update tree.
    pub fn is_complete(&self, sha: &str) -> bool {
        is_name(sha)
            && self
                .metadata_confined(&Path::new("versions").join(sha).join(MANIFEST))
                .is_ok_and(|meta| meta.file_type().is_file())
    }

    /// `update/store/`, which holds downloaded files by content hash.
    pub fn store(&self) -> PathBuf {
        self.root.join("store")
    }

    /// `update/store/<sha256>`, the downloaded file whose SHA-256 is `sha256`.
    pub fn stored(&self, sha256: &str) -> PathBuf {
        self.store().join(sha256)
    }

    /// `update/staging/`, which holds downloads in progress.
    pub fn staging(&self) -> PathBuf {
        self.root.join("staging")
    }

    /// `update/staging/<sha256>.part`, the download in progress of the file `sha256`.
    pub fn partial(&self, sha256: &str) -> PathBuf {
        self.staging().join(format!("{sha256}.part"))
    }

    /// `update/staging/<sha256>.zst.part`, the download in progress of the zstd-compressed copy
    /// of the file `sha256`.
    pub fn compressed_partial(&self, sha256: &str) -> PathBuf {
        self.staging().join(format!("{sha256}.zst.part"))
    }

    /// Relative path `versions/<sha>/<relative>` inside `update/`.
    pub(crate) fn version_rel(sha: &str, relative: &str) -> PathBuf {
        Path::new("versions").join(sha).join(relative)
    }

    /// Relative path `store/<sha256>` inside `update/`.
    pub(crate) fn stored_rel(sha256: &str) -> PathBuf {
        Path::new("store").join(sha256)
    }

    /// Relative path `staging/<sha256>.part` inside `update/`.
    #[cfg(feature = "updater")]
    pub(crate) fn partial_rel(sha256: &str) -> PathBuf {
        Path::new("staging").join(format!("{sha256}.part"))
    }

    /// `update/staging/<sha256>.from-<base>.part`, the download in progress of the patch that
    /// makes the file `sha256` from the stored file `base`.
    pub fn patch_partial(&self, sha256: &str, base: &str) -> PathBuf {
        self.staging().join(format!("{sha256}.from-{base}.part"))
    }

    /// Relative path `staging/<sha256>.<suffix>.part` inside `update/`, the download in progress
    /// of a compressed form of the file `sha256`: `zst` for its copy, `from-<base>` for a patch.
    #[cfg(feature = "updater")]
    pub(crate) fn compressed_partial_rel(sha256: &str, suffix: &str) -> PathBuf {
        Path::new("staging").join(format!("{sha256}.{suffix}.part"))
    }

    #[cfg(feature = "updater")]
    pub(crate) fn ensure_dir_confined(&self, rel: &Path) -> io::Result<PathBuf> {
        confined::ensure_dir(&self.root, rel)
    }

    pub(crate) fn open_read_confined(&self, rel: &Path) -> io::Result<File> {
        confined::open_read(&self.root, rel)
    }

    #[cfg(feature = "updater")]
    pub(crate) fn read_confined(&self, rel: &Path) -> io::Result<Vec<u8>> {
        confined::read_bytes(&self.root, rel)
    }

    pub(crate) fn read_confined_capped(&self, rel: &Path, max_bytes: u64) -> io::Result<Vec<u8>> {
        confined::read_bytes_capped(&self.root, rel, max_bytes)
    }

    pub(crate) fn resolve_file_confined(&self, rel: &Path) -> io::Result<PathBuf> {
        confined::resolve_file(&self.root, rel)
    }

    pub(crate) fn resolve_dir_confined(&self, rel: &Path) -> io::Result<PathBuf> {
        confined::resolve_dir(&self.root, rel)
    }

    pub(crate) fn metadata_confined(&self, rel: &Path) -> io::Result<fs::Metadata> {
        confined::metadata(&self.root, rel)
    }

    #[cfg(feature = "updater")]
    pub(crate) fn open_write_confined(&self, rel: &Path, append: bool) -> io::Result<File> {
        confined::open_write(&self.root, rel, append)
    }

    pub(crate) fn write_atomic_confined(&self, rel: &Path, bytes: &[u8]) -> io::Result<()> {
        confined::write_atomic(&self.root, rel, bytes)
    }

    #[cfg(feature = "updater")]
    pub(crate) fn rename_confined(&self, from_rel: &Path, to_rel: &Path) -> io::Result<()> {
        confined::rename_file(&self.root, from_rel, to_rel)
    }

    pub(crate) fn link_or_copy_confined(&self, from_rel: &Path, to_rel: &Path) -> io::Result<()> {
        confined::link_or_copy(&self.root, from_rel, to_rel)
    }

    pub(crate) fn remove_file_confined(&self, rel: &Path) -> io::Result<()> {
        confined::remove_file(&self.root, rel)
    }

    pub(crate) fn remove_dir_all_confined(&self, rel: &Path) -> io::Result<()> {
        confined::remove_dir_all(&self.root, rel)
    }

    pub(crate) fn read_dir_confined(&self, rel: &Path) -> io::Result<Vec<(String, PathBuf)>> {
        confined::read_dir_entries(&self.root, rel)
    }
}

/// The name of a version's manifest in its folder.
pub const MANIFEST: &str = "manifest.json";

/// The name of a version's detached minisign signature in its folder.
pub const MANIFEST_SIG: &str = "manifest.sig";

/// Whether `name` can name a version or a stored file: 1 to 128 ASCII letters and digits. A
/// name read from `current.json` or a manifest is checked with this before it becomes a path, so
/// that no name reaches outside the update folder.
pub fn is_name(name: &str) -> bool {
    (1..=128).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// The installed app's data folder, named for its bundle identifier:
/// `~/Library/Application Support/com.playvellum` on macOS, `%APPDATA%\com.playvellum` on
/// Windows, and on Linux `$XDG_DATA_HOME/com.playvellum`, or `~/.local/share/com.playvellum`
/// when `XDG_DATA_HOME` is unset, empty or relative (the XDG Base Directory Specification
/// ignores a relative path). None when the environment names no home folder. It is the folder
/// `vellum_shell` chooses for the installed app, written again here because the host must not
/// depend on the session crates that `vellum_shell` does; a test checks that the two agree.
pub fn installed_base() -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").map(PathBuf::from);
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join(IDENTIFIER))
    } else if cfg!(target_os = "linux") {
        match std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
            Some(dir) if dir.is_absolute() => Some(dir.join(IDENTIFIER)),
            _ => home().map(|home| home.join(".local").join("share").join(IDENTIFIER)),
        }
    } else {
        home().map(|home| {
            home.join("Library")
                .join("Application Support")
                .join(IDENTIFIER)
        })
    }
}

/// The app's bundle identifier.
const IDENTIFIER: &str = "com.playvellum";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_base_is_the_shells() {
        let default = vellum_shell::Profile::default();
        let shell = vellum_shell::Dirs::for_installed_app(&default).map(|dirs| dirs.data);
        assert_eq!(installed_base(), shell);
    }

    #[test]
    fn paths_are_under_the_update_folder() {
        let layout = Layout::new(Path::new("data"));
        let root = Path::new("data").join("update");
        assert_eq!(layout.current_file(), root.join("current.json"));
        assert_eq!(layout.version("abc"), root.join("versions").join("abc"));
        assert_eq!(layout.stored("f00"), root.join("store").join("f00"));
        assert_eq!(layout.partial("f00"), root.join("staging").join("f00.part"));
    }

    #[test]
    fn names_never_leave_the_folder() {
        assert!(is_name("0123abcdef"));
        for bad in ["", "..", "a/b", "a\\b", "C:", "a.b", &"a".repeat(129)] {
            assert!(!is_name(bad), "{bad:?}");
        }
    }
}
