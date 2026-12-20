//! macOS uninstaller: removes the installed `Vellum.app` bundle (when running from one) and all
//! per-user Vellum state under `~/Library/` (`Application Support`, `Caches`, `Logs`,
//! `Preferences`, and `Saved Application State`).
//!
//! Invoked either from the `Vellum → Uninstall Vellum…` application menu item (after a native
//! confirmation alert and clean shutdown of the game library) or from the command line via
//! `--uninstall`.

use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

/// The app's macOS bundle identifier, which names its folders under `~/Library/`.
pub const BUNDLE_ID: &str = "com.playvellum";

/// Error message returned when `--uninstall` is run while another Vellum instance holds a lock.
pub const RUNNING_ERROR: &str = "Quit Vellum before uninstalling.";

/// Prefix for uninstall failures so startup error formatting passes them through unchanged.
pub const ERROR_PREFIX: &str = "Vellum could not finish uninstalling:";

/// Every on-disk path removed by a macOS uninstall.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Targets {
    /// `~/Library/Application Support/com.playvellum` (or `--data-dir` in test builds).
    pub data_dir: PathBuf,
    /// `~/Library/Caches/com.playvellum`.
    pub cache_dir: PathBuf,
    /// `~/Library/Logs/com.playvellum`.
    pub logs_dir: PathBuf,
    /// `~/Library/Preferences/com.playvellum.plist`.
    pub preferences_plist: PathBuf,
    /// `~/Library/Saved Application State/com.playvellum.savedState`.
    pub saved_state_dir: PathBuf,
    /// The enclosing `.app` bundle when running from `<bundle>.app/Contents/MacOS/<exe>`.
    pub app_bundle: Option<PathBuf>,
}

/// Computes all paths a macOS uninstall removes for `home`, `data_dir`, and `current_exe`.
#[must_use]
pub fn targets(home: &Path, data_dir: PathBuf, current_exe: Option<&Path>) -> Targets {
    let library = home.join("Library");
    Targets {
        data_dir,
        cache_dir: library.join("Caches").join(BUNDLE_ID),
        logs_dir: library.join("Logs").join(BUNDLE_ID),
        preferences_plist: library
            .join("Preferences")
            .join(format!("{BUNDLE_ID}.plist")),
        saved_state_dir: library
            .join("Saved Application State")
            .join(format!("{BUNDLE_ID}.savedState")),
        app_bundle: current_exe.and_then(app_bundle_for_exe),
    }
}

/// Returns the enclosing `.app` bundle when `exe` is `<bundle>.app/Contents/MacOS/<binary>`,
/// and `None` for loose executables such as `target/debug/vellum_desktop`.
#[must_use]
pub fn app_bundle_for_exe(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    if macos.file_name()?.to_str()? != "MacOS" {
        return None;
    }
    let contents = macos.parent()?;
    if contents.file_name()?.to_str()? != "Contents" {
        return None;
    }
    let bundle = contents.parent()?;
    if bundle.extension()?.to_str()? != "app" {
        return None;
    }
    Some(bundle.to_path_buf())
}

/// Refuses to uninstall if another Vellum process currently holds the `.lock` file in `data_dir`
/// or any named profile under `data_dir/profiles/`. Does not create any files or directories.
pub fn ensure_not_running(data_dir: &Path) -> Result<(), String> {
    check_lock_file(&data_dir.join(".lock"))?;
    let profiles = data_dir.join("profiles");
    if let Ok(entries) = fs::read_dir(&profiles) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                check_lock_file(&entry.path().join(".lock"))?;
            }
        }
    }
    Ok(())
}

fn check_lock_file(path: &Path) -> Result<(), String> {
    let Ok(file) = File::options().write(true).open(path) else {
        return Ok(());
    };
    match file.try_lock() {
        Err(TryLockError::WouldBlock) => Err(RUNNING_ERROR.to_owned()),
        Ok(()) | Err(TryLockError::Error(_)) => Ok(()),
    }
}

/// Hard-removes every existing path in `targets`. Attempts all targets even if one fails, and
/// returns a combined error listing anything that could not be removed.
pub fn uninstall(targets: &Targets) -> Result<(), String> {
    let mut failures = Vec::new();
    for dir in [
        &targets.data_dir,
        &targets.cache_dir,
        &targets.logs_dir,
        &targets.saved_state_dir,
    ] {
        remove_dir(dir, false, &mut failures);
    }
    remove_file(&targets.preferences_plist, &mut failures);
    if let Some(bundle) = &targets.app_bundle {
        remove_dir(bundle, true, &mut failures);
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!("{ERROR_PREFIX}\n{}", failures.join("\n")))
    }
}

fn remove_dir(path: &Path, is_bundle: bool, failures: &mut Vec<String>) {
    match fs::remove_dir_all(path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) if is_bundle && error.kind() == io::ErrorKind::PermissionDenied => {
            failures.push(format!(
                "could not remove {}: {error} (drag it to the Trash manually)",
                path.display()
            ));
        }
        Err(error) => {
            failures.push(format!("could not remove {}: {error}", path.display()));
        }
    }
}

fn remove_file(path: &Path, failures: &mut Vec<String>) {
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => {
            failures.push(format!("could not remove {}: {error}", path.display()));
        }
    }
}

/// Resolves the current user's macOS targets and removes them.
#[cfg(target_os = "macos")]
pub fn run(data_dir: PathBuf) -> Result<(), String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| format!("{ERROR_PREFIX} no home folder"))?;
    let current_exe = std::env::current_exe().ok();
    let targets = targets(&home, data_dir, current_exe.as_deref());
    uninstall(&targets)
}

#[cfg(target_os = "macos")]
mod appkit {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
    use objc2_app_kit::{
        NSAlert, NSAlertSecondButtonReturn, NSAlertStyle, NSApplication, NSMenu, NSMenuItem,
    };
    use objc2_foundation::{NSObject, NSString};
    use winit::event_loop::EventLoopProxy;

    use crate::window::UserEvent;

    struct Ivars {
        proxy: EventLoopProxy<UserEvent>,
    }

    define_class!(
        // SAFETY: `define_class!` declares an Objective-C subclass of `NSObject` with no
        // subclassing requirements, and `Target` does not implement `Drop`.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "VellumDesktopUninstallTarget"]
        #[ivars = Ivars]
        struct Target;

        impl Target {
            // SAFETY: `uninstallVellum:` is the standard `IBAction` signature `(id)sender`.
            #[unsafe(method(uninstallVellum:))]
            fn uninstall_vellum(&self, _sender: Option<&AnyObject>) {
                let _ = self.ivars().proxy.send_event(UserEvent::Uninstall);
            }
        }
    );

    impl Target {
        #[expect(unsafe_code, reason = "NSObject's `init` through Objective-C")]
        fn new(proxy: EventLoopProxy<UserEvent>, mtm: MainThreadMarker) -> Retained<Target> {
            let this = Self::alloc(mtm).set_ivars(Ivars { proxy });
            // SAFETY: `NSObject`'s `init` on a freshly allocated object.
            unsafe { msg_send![super(this), init] }
        }
    }

    /// Keeps the `Vellum → Uninstall Vellum…` menu item wired to the winit event loop until
    /// dropped.
    pub(crate) struct UninstallMenu {
        _target: Retained<Target>,
        menu: Retained<NSMenu>,
        item: Retained<NSMenuItem>,
        separator: Retained<NSMenuItem>,
    }

    impl UninstallMenu {
        /// Adds `Uninstall Vellum…` to the application menu above `Quit`, or returns `None` if
        /// called off the main thread or if no application menu exists yet.
        #[expect(
            unsafe_code,
            reason = "wiring NSMenuItem target/action on the AppKit main menu"
        )]
        pub(crate) fn install(proxy: EventLoopProxy<UserEvent>) -> Option<Self> {
            let mtm = MainThreadMarker::new()?;
            let app = NSApplication::sharedApplication(mtm);
            let main_menu = app.mainMenu()?;
            let app_item = main_menu.itemAtIndex(0)?;
            let menu = app_item.submenu()?;

            let target = Target::new(proxy, mtm);
            let item = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(mtm),
                    &NSString::from_str("Uninstall Vellum…"),
                    Some(sel!(uninstallVellum:)),
                    &NSString::from_str(""),
                )
            };
            let target_obj: &AnyObject = &target;
            unsafe {
                item.setTarget(Some(target_obj));
            }
            let separator = NSMenuItem::separatorItem(mtm);

            // Place right above Quit (the last item in winit's default application menu).
            let count = menu.numberOfItems();
            let index = (count - 1).max(0);
            menu.insertItem_atIndex(&item, index);
            menu.insertItem_atIndex(&separator, index + 1);

            Some(Self {
                _target: target,
                menu,
                item,
                separator,
            })
        }
    }

    impl Drop for UninstallMenu {
        fn drop(&mut self) {
            if self.menu.indexOfItem(&self.item) >= 0 {
                self.menu.removeItem(&self.item);
            }
            if self.menu.indexOfItem(&self.separator) >= 0 {
                self.menu.removeItem(&self.separator);
            }
        }
    }

    /// Shows a native confirmation alert before uninstalling. Returns `true` only if the user
    /// explicitly confirms `Uninstall`.
    pub(crate) fn confirm() -> bool {
        if std::env::var_os(vellum_dialog::NO_DIALOG).is_some() {
            return false;
        }
        let Some(mtm) = MainThreadMarker::new() else {
            return false;
        };
        let alert = NSAlert::new(mtm);
        alert.setAlertStyle(NSAlertStyle::Warning);
        alert.setMessageText(&NSString::from_str("Uninstall Vellum?"));
        alert.setInformativeText(&NSString::from_str(
            "This will permanently remove Vellum and all local data, including saved decks, \
             replays, settings, downloaded updates, caches, and logs. This cannot be undone.",
        ));
        // Put Cancel first so pressing Return never accidentally wipes local state.
        alert.addButtonWithTitle(&NSString::from_str("Cancel"));
        let uninstall = alert.addButtonWithTitle(&NSString::from_str("Uninstall"));
        uninstall.setHasDestructiveAction(true);
        alert.runModal() == NSAlertSecondButtonReturn
    }
}

#[cfg(target_os = "macos")]
pub(crate) use appkit::{UninstallMenu, confirm};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_app_bundle_only_for_macos_bundle_layout() {
        assert_eq!(
            app_bundle_for_exe(Path::new("/Applications/Vellum.app/Contents/MacOS/Vellum")),
            Some(PathBuf::from("/Applications/Vellum.app"))
        );
        assert_eq!(
            app_bundle_for_exe(Path::new(
                "/Users/me/Desktop/Vellum.app/Contents/MacOS/Vellum"
            )),
            Some(PathBuf::from("/Users/me/Desktop/Vellum.app"))
        );
        assert_eq!(
            app_bundle_for_exe(Path::new("/Users/me/vellum/target/debug/vellum_desktop")),
            None
        );
        assert_eq!(
            app_bundle_for_exe(Path::new("/Applications/Vellum/Contents/MacOS/Vellum")),
            None
        );
        assert_eq!(
            app_bundle_for_exe(Path::new(
                "/Applications/Vellum.app/Contents/Resources/Vellum"
            )),
            None
        );
    }

    #[test]
    fn targets_cover_all_macos_library_paths_and_bundle() {
        let home = Path::new("/Users/test");
        let data = home.join("Library/Application Support/com.playvellum");
        let exe = Path::new("/Applications/Vellum.app/Contents/MacOS/Vellum");
        let resolved = targets(home, data.clone(), Some(exe));
        assert_eq!(resolved.data_dir, data);
        assert_eq!(
            resolved.cache_dir,
            PathBuf::from("/Users/test/Library/Caches/com.playvellum")
        );
        assert_eq!(
            resolved.logs_dir,
            PathBuf::from("/Users/test/Library/Logs/com.playvellum")
        );
        assert_eq!(
            resolved.preferences_plist,
            PathBuf::from("/Users/test/Library/Preferences/com.playvellum.plist")
        );
        assert_eq!(
            resolved.saved_state_dir,
            PathBuf::from("/Users/test/Library/Saved Application State/com.playvellum.savedState")
        );
        assert_eq!(
            resolved.app_bundle,
            Some(PathBuf::from("/Applications/Vellum.app"))
        );
    }

    #[test]
    fn uninstall_removes_all_local_state_and_bundle_and_tolerates_missing_paths() {
        let scratch = crate::support::Scratch::new("macos-uninstall");
        let home = scratch.path().join("home");
        let data = home.join("Library/Application Support/com.playvellum");
        let bundle = scratch.path().join("Applications/Vellum.app");
        let exe = bundle.join("Contents/MacOS/Vellum");
        let resolved = targets(&home, data, Some(&exe));

        // Populate every target path with nested files.
        fs::create_dir_all(resolved.data_dir.join("update/versions/abc")).unwrap();
        fs::write(
            resolved.data_dir.join("update/versions/abc/manifest.json"),
            "{}",
        )
        .unwrap();
        fs::create_dir_all(resolved.data_dir.join("bugs")).unwrap();
        fs::write(resolved.data_dir.join("bugs/report.md"), "bug").unwrap();
        fs::create_dir_all(resolved.cache_dir.join("art")).unwrap();
        fs::write(resolved.cache_dir.join("art/card.jpg"), "img").unwrap();
        fs::create_dir_all(&resolved.logs_dir).unwrap();
        fs::write(resolved.logs_dir.join("vellum.jsonl"), "{}\n").unwrap();
        fs::create_dir_all(resolved.preferences_plist.parent().unwrap()).unwrap();
        fs::write(&resolved.preferences_plist, "plist").unwrap();
        fs::create_dir_all(&resolved.saved_state_dir).unwrap();
        fs::write(resolved.saved_state_dir.join("data.data"), "state").unwrap();
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, "binary").unwrap();

        uninstall(&resolved).unwrap();

        assert!(!resolved.data_dir.exists());
        assert!(!resolved.cache_dir.exists());
        assert!(!resolved.logs_dir.exists());
        assert!(!resolved.preferences_plist.exists());
        assert!(!resolved.saved_state_dir.exists());
        assert!(!bundle.exists());

        // Running a second time when nothing exists still succeeds.
        uninstall(&resolved).unwrap();
    }

    #[test]
    fn ensure_not_running_detects_active_lock_without_creating_data_dir() {
        let scratch = crate::support::Scratch::new("macos-uninstall-lock");
        let missing = scratch.path().join("never-created");
        ensure_not_running(&missing).unwrap();
        assert!(!missing.exists());

        // Default profile lock blocks uninstall.
        let held = crate::instance::lock(&missing).unwrap().unwrap();
        assert_eq!(ensure_not_running(&missing).unwrap_err(), RUNNING_ERROR);
        drop(held);
        ensure_not_running(&missing).unwrap();

        // Named profile lock also blocks uninstall.
        let profile_dir = missing.join("profiles/seat-1");
        fs::create_dir_all(&profile_dir).unwrap();
        let profile_lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(profile_dir.join(".lock"))
            .unwrap();
        profile_lock.try_lock().unwrap();
        assert_eq!(ensure_not_running(&missing).unwrap_err(), RUNNING_ERROR);
        drop(profile_lock);
        ensure_not_running(&missing).unwrap();
    }
}
