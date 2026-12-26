//! Vellum's shipped desktop host: a small program that owns the window and loads the game, the
//! `vellum_client` library, through its C interface (`vellum_client/include/vellum_client.h`).
//! Keeping the game in a library lets the app replace it with a newer version while it runs.
//!
//! Before it loads a version, the host's launch guard (`guard`) chooses it, so that a version
//! that crashes the process is not loaded again. `--channel public` or `--channel canary`
//! puts the install on that release channel. On macOS, `--uninstall` removes the app bundle and
//! all per-user Vellum data under `~/Library/`.
//!
//! The host links no Vellum crate but `vellum_update`, which says where versions are on disk. The
//! developer's static `vellum` binary keeps its own host (`vellum_host`'s winit host), from which
//! this one was ported.
//!
//! A build with the `test-hooks` feature also takes these flags, which no release build has:
//! `--library <path>` loads that library in place of the installed version, `--public-key <path>`
//! injects a minisign public key file for verifying signed test updates, `--data-dir <path>`
//! and `--fixture <name>` set the client's data folder and recording, `--offscreen` with
//! `--for <milliseconds>` draws offscreen with no window for that long and exits, `--layer`
//! (macOS only) attaches a standalone `CAMetalLayer` instead of an offscreen target, and
//! `--swap-to <commit>` with `--after-frames <n>` swaps the offscreen client to the version of
//! that commit in the update folder after its `n`th frame, as if the library had asked.
//! `--after-settings-save` also waits until the first client rewrites `settings.json`.
//! `--swap-chain a,b,c` swaps to each commit in turn, asking for the next only when the previous
//! swap has finished its trial, and `--measure-memory` prints the process's resident bytes after
//! the first and the last of them. `--after-music` holds the swap until the first library's
//! music plays, and runs on until the next library's music plays. `--hang-frame` makes the
//! first offscreen frame sleep for 25 seconds to exercise the recovery watchdog.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod bootstrap_ui;
#[cfg(feature = "test-hooks")]
mod chain;
mod check_resume;
mod client;
mod collect;
#[cfg(test)]
#[path = "collect_tests.rs"]
mod collect_tests;
mod crash_monitor;
mod display;
mod events;
mod ffi;
mod focus;
mod frames;
mod gamepad;
mod guard;
mod instance;
mod invite;
mod library;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod linux_motion;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_invite;
#[cfg(target_os = "macos")]
mod macos_motion;
#[cfg(any(target_os = "macos", test))]
mod macos_uninstall;
#[cfg(feature = "test-hooks")]
mod memory;
mod offscreen;
mod pacer;
mod requests;
#[cfg(any(target_os = "macos", test))]
mod safe_area;
mod startup;
#[cfg(test)]
#[path = "stub_tests.rs"]
mod stub_tests;
#[cfg(test)]
#[path = "../tests/support.rs"]
mod support;
mod swap;
mod uninstall;
mod wake;
mod window;
mod window_settings;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windows_pipe;

use std::path::PathBuf;
use std::process::ExitCode;

use vellum_update::Layout;
#[cfg(feature = "test-hooks")]
use vellum_update::{Keys, PublicKey};

use crate::client::library_commit;
use crate::ffi::Api;
use crate::guard::{Files, Run};
use crate::library::{Source, ValidatedLibrary, Validator, seed_anchor, seed_facts};
use crate::swap::Version;

/// What the command line asked for.
#[cfg_attr(
    feature = "test-hooks",
    expect(
        clippy::struct_excessive_bools,
        reason = "independent command-line flags"
    )
)]
#[derive(Debug, Default, PartialEq, Eq)]
struct Options {
    #[cfg(feature = "test-hooks")]
    library: Option<PathBuf>,
    #[cfg(feature = "test-hooks")]
    public_key: Option<PathBuf>,
    #[cfg(feature = "test-hooks")]
    update_origin: Option<String>,
    data_dir: Option<PathBuf>,
    fixture: Option<String>,
    offscreen: bool,
    layer: bool,
    for_ms: Option<u64>,
    swap_to: Option<String>,
    after_frames: Option<u64>,
    /// The commits to swap to one after another, each once the previous swap has finished.
    #[cfg(feature = "test-hooks")]
    swap_chain: Vec<String>,
    /// Print the process's resident bytes after the first and the last swap of `swap_chain`.
    #[cfg(feature = "test-hooks")]
    measure_memory: bool,
    /// The handoff to start the first client with, as if a previous version had handed it over.
    #[cfg(feature = "test-hooks")]
    start_handoff: Option<String>,
    /// Swap once the music plays, and run until the next version's music plays.
    #[cfg(feature = "test-hooks")]
    after_music: bool,
    #[cfg(feature = "test-hooks")]
    after_settings_save: bool,
    /// The release channel to write into `current.json`.
    channel: Option<String>,
    /// Remove the installed macOS app bundle and all local Vellum state, then exit.
    #[cfg(target_os = "macos")]
    uninstall: bool,
    /// Start directly in recovery mode (`--recovery`).
    recovery: Option<vellum_update::RecoveryReason>,
    #[cfg(feature = "test-hooks")]
    fault: Option<offscreen::Fault>,
}

/// Reads the command line. A release build takes `--recovery`, `--channel public` or `--channel canary`
/// (also `--uninstall` on macOS and `--offscreen` or `--headless` on Linux).
/// It ignores any other flag, as the system may pass some of its
/// own (macOS's `-psn_` for a launch from the Finder). A test build also takes the test flags,
/// and refuses any other.
fn options(arguments: impl IntoIterator<Item = String>) -> Result<Options, String> {
    let mut options = Options::default();
    let mut arguments = arguments.into_iter();
    while let Some(flag) = arguments.next() {
        #[cfg(target_os = "linux")]
        if matches!(flag.as_str(), "--headless" | "--offscreen") {
            options.offscreen = true;
            continue;
        }
        if flag == "--channel" {
            let value = arguments.next().ok_or("--channel needs a value")?;
            if !CHANNELS.contains(&value.as_str()) {
                return Err(format!("--channel takes public or canary, not {value}"));
            }
            options.channel = Some(value);
            continue;
        }
        #[cfg(target_os = "macos")]
        if flag == "--uninstall" {
            options.uninstall = true;
            continue;
        }
        if flag == "--recovery" {
            options.recovery = Some(vellum_update::RecoveryReason::Asked);
            continue;
        }
        test_flag(&mut options, &flag, &mut arguments)?;
    }
    Ok(options)
}

/// The release channels an install can follow.
const CHANNELS: [&str; 2] = [vellum_update::PUBLIC_CHANNEL, vellum_update::CANARY_CHANNEL];

/// A release build ignores flags it does not know.
#[cfg(not(feature = "test-hooks"))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same signature as the test build's"
)]
fn test_flag(_: &mut Options, _: &str, _: &mut impl Iterator<Item = String>) -> Result<(), String> {
    Ok(())
}

/// Reads one of the test flags.
#[cfg(feature = "test-hooks")]
fn test_flag(
    options: &mut Options,
    flag: &str,
    arguments: &mut impl Iterator<Item = String>,
) -> Result<(), String> {
    let mut value = || {
        arguments
            .next()
            .ok_or_else(|| format!("{flag} needs a value"))
    };
    match flag {
        "--library" => options.library = Some(PathBuf::from(value()?)),
        "--public-key" => options.public_key = Some(PathBuf::from(value()?)),
        "--update-origin" => options.update_origin = Some(value()?),
        "--data-dir" => options.data_dir = Some(PathBuf::from(value()?)),
        "--fixture" => options.fixture = Some(value()?),
        "--offscreen" => options.offscreen = true,
        "--layer" => options.layer = true,
        "--for" => {
            let text = value()?;
            let ms = text
                .parse()
                .map_err(|_| format!("--for takes milliseconds, not {text}"))?;
            options.for_ms = Some(ms);
        }
        "--swap-to" => options.swap_to = Some(value()?),
        "--swap-chain" => {
            options.swap_chain = value()?.split(',').map(str::to_owned).collect();
        }
        "--measure-memory" => options.measure_memory = true,
        "--after-music" => options.after_music = true,
        "--after-settings-save" => options.after_settings_save = true,
        "--start-handoff" => options.start_handoff = Some(value()?),
        "--after-frames" => {
            let text = value()?;
            let frames = text
                .parse()
                .map_err(|_| format!("--after-frames takes a number, not {text}"))?;
            options.after_frames = Some(frames);
        }
        "--hang-frame" => options.fault = Some(offscreen::Fault::HangFrame),
        "--panic-after-frames" => {
            let text = value()?;
            let frames = text
                .parse()
                .map_err(|_| format!("--panic-after-frames takes a number, not {text}"))?;
            options.fault = Some(offscreen::Fault::PanicAfter(frames));
        }
        _ => return Err(format!("unknown argument {flag}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    startup::record();
    if let Some(result) = check_resume::run_if_requested() {
        return match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("vellum: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if let Some(result) = crash_monitor::run_if_requested() {
        return match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("vellum: {error}");
                ExitCode::FAILURE
            }
        };
    }
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // The Linux installer already displayed the download failure.
            let reported =
                cfg!(target_os = "linux") && error.starts_with("could not download Vellum:");
            let passthrough = error == instance::ALREADY_RUNNING || is_uninstall_error(&error);
            let message = if passthrough {
                error
            } else {
                vellum_dialog::friendly(&error)
            };
            if reported
                // The quiet uninstall command that Windows package managers run has `--silent`.
                || std::env::args_os()
                    .any(|arg| arg == "--offscreen" || arg == "--headless" || arg == "--silent")
            {
                eprintln!("vellum: {message}");
            } else {
                vellum_dialog::error("Vellum", &message);
            }
            ExitCode::FAILURE
        }
    }
}

/// Returns no options when a running instance accepted the invitation.
fn launch_options() -> Result<Option<Options>, String> {
    // A link from the operating system (`vellum://j/<code>`) is a launch argument on Windows and
    // Linux. Where Vellum already runs, Windows hands it to that app and this process exits.
    let (link, arguments) = invite::split_arguments(std::env::args().skip(1));
    if let Some(link) = &link {
        #[cfg(windows)]
        if windows_pipe::forward(link) {
            return Ok(None);
        }
        invite::push(link);
    }
    let mut options = options(arguments)?;
    if cfg!(target_os = "linux") && std::env::var_os(vellum_dialog::NO_DIALOG).is_some() {
        options.offscreen = true;
    }
    Ok(Some(options))
}

fn run() -> Result<(), String> {
    #[cfg(windows)]
    if std::env::args_os().skip(1).any(|arg| arg == "--uninstall") {
        // The Windows Apps list runs this command, which the installer put there.
        return uninstall::run(&vellum_update::installed_base().ok_or("no home folder")?);
    }
    let Some(options) = launch_options()? else {
        return Ok(());
    };
    #[cfg(target_os = "macos")]
    macos_invite::install();
    let data_dir = match options.data_dir.as_ref() {
        Some(dir) => dir.clone(),
        None => vellum_update::installed_base().ok_or("no home folder")?,
    };
    #[cfg(target_os = "macos")]
    if options.uninstall {
        return uninstall::run(&data_dir);
    }
    log_panics(&data_dir.join("logs").join("vellum.log"));
    let lock = if options.fixture.is_none() && !options.offscreen {
        instance::lock(&data_dir)?
    } else {
        None
    };
    #[cfg(windows)]
    if lock.is_some() {
        windows_pipe::serve();
    }
    let validator = make_validator(Layout::running(&data_dir), &options)?;
    // Only the host that holds the default profile's lock deletes old versions: a host on a
    // named profile shares `update/` with the default one, which may be running.
    let owns_update = lock.is_some() && instance::is_default_profile();
    let mut startup = bootstrap_ui::Startup::default();
    let LoadOutcome::Loaded(loaded) = load(&validator, &options, owns_update, &mut startup)? else {
        return Ok(());
    };
    let Loaded {
        api,
        version,
        seed,
        guarded,
        recovery,
    } = *loaded;
    // The library also checks the active profile's marker when the launch guard was skipped.
    let recovery_reason = recovery
        .or(options.recovery)
        .map(|reason| reason.as_str().to_owned());
    let channel = followed_channel(
        validator.layout(),
        &version.source,
        options.channel.as_deref(),
    );
    let (window_guard, offscreen_guard) = if options.offscreen {
        (None, guarded)
    } else {
        (guarded, None)
    };
    let mut trial = None;
    let result = if options.offscreen {
        offscreen::run(
            &api,
            &validator,
            &data_dir,
            version,
            options.fixture.as_deref(),
            offscreen_plan(&options, seed, channel, recovery_reason),
        )
        .map(|commit| {
            trial = commit;
            window::Exit::Quit
        })
    } else {
        window::run(
            startup.into_events()?,
            window::Launch {
                api,
                validator,
                data_dir: data_dir.clone(),
                version,
                seed,
                fixture: options.fixture,
                channel,
                recovery_reason,
                guarded: window_guard,
            },
        )
    };
    if matches!(result, Ok(window::Exit::Uninstall)) {
        drop(lock);
        return uninstall::run(&data_dir);
    }
    // A clean offscreen run is recorded as the window's is (`window::App::exiting`), which
    // records its own, since on macOS Cmd+Q never returns here.
    if result.is_ok()
        && let Some((mut files, started_ms)) = offscreen_guard
        && let Err(error) = guard::clean_exit(&mut files, started_ms, trial.as_deref())
    {
        eprintln!("guard: the clean exit could not be recorded: {error}");
    }
    result.map(|_| ())
}

fn offscreen_plan(
    options: &Options,
    seed: Option<library::SeedAnchor>,
    channel: Option<String>,
    recovery_reason: Option<String>,
) -> offscreen::Plan {
    offscreen::Plan {
        seed,
        channel,
        for_ms: options.for_ms.unwrap_or(2000),
        layer: options.layer,
        swap_to: options.swap_to.clone(),
        after_frames: options.after_frames.unwrap_or(60),
        #[cfg(feature = "test-hooks")]
        first_handoff: options.start_handoff.clone(),
        #[cfg(feature = "test-hooks")]
        swap_chain: options.swap_chain.clone(),
        #[cfg(feature = "test-hooks")]
        measure_memory: options.measure_memory,
        #[cfg(feature = "test-hooks")]
        after_music: options.after_music,
        #[cfg(feature = "test-hooks")]
        after_settings_save: options.after_settings_save,
        recovery_reason,
        #[cfg(feature = "test-hooks")]
        fault: options.fault,
    }
}

fn is_uninstall_error(error: &str) -> bool {
    error == uninstall::RUNNING_ERROR || error.starts_with(uninstall::ERROR_PREFIX)
}

/// Appends the host's own panics to `log`, the error log the library also writes, then runs the
/// default hook, which prints to standard error.
///
/// The library's panic hook does not cover the host: the library links its own copy of the
/// standard library, whose hook sees only panics in library code. Before this, a panic in the
/// host (in winit, say) reached only standard error, which an app opened from the Finder
/// shows to nobody.
fn log_panics(log: &std::path::Path) {
    let log = log.to_owned();
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        use std::io::Write as _;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log)
        {
            let _ = writeln!(file, "host panic: {info}");
        }
        default(info);
    }));
}

/// A library chosen, validated and loaded at startup.
struct Loaded {
    api: Api,
    version: Version,
    seed: Option<library::SeedAnchor>,
    /// The launch to mark in the launch log once it has run, when the guard chose the version.
    guarded: Option<(Files, u64)>,
    /// Recovery reason chosen by the launch guard, if any.
    recovery: Option<vellum_update::RecoveryReason>,
}

enum LoadOutcome {
    Loaded(Box<Loaded>),
    Cancelled,
}

/// Resolves the library to run, bootstrapping the latest signed release from the update channel
/// when no usable local version or bundled seed exists, and runs garbage collection
/// ([`collect::collect`]): at this point no library is mapped in this process and no updater
/// is downloading from it.
fn load(
    validator: &Validator,
    options: &Options,
    owns_update: bool,
    startup: &mut bootstrap_ui::Startup,
) -> Result<LoadOutcome, String> {
    let mut guarded = None;
    let mut recovery = None;
    let (mut source, seed, fallback) =
        choose_source(validator, options, &mut guarded, &mut recovery)?;
    if owns_update && guarded.is_some() {
        collect::collect(validator, &source);
    }
    match maybe_bootstrap(startup, validator, options, &source)? {
        BootstrapResolution::Use(resolved) => source = resolved,
        BootstrapResolution::Cancelled => return Ok(LoadOutcome::Cancelled),
    }
    let opened = open(validator, &source);
    let (validated, api) = match (opened, fallback) {
        (Ok(opened), _) => opened,
        // A version on trial at launch that cannot be loaded is marked bad, and the launch
        // runs what it would have run without it.
        (Err(error), Some(fallback)) => {
            if let (Source::Version(sha), Some((files, _))) = (&source, &mut guarded) {
                guard::abandon_trial(files, sha, &error);
            }
            match maybe_bootstrap(startup, validator, options, &fallback)? {
                BootstrapResolution::Use(resolved) => source = resolved,
                BootstrapResolution::Cancelled => return Ok(LoadOutcome::Cancelled),
            }
            open(validator, &source)?
        }
        (Err(error), None) => return Err(error),
    };
    let version = Version {
        commit: validated
            .commit()
            .map(str::to_owned)
            .or_else(|| library_commit(&api)),
        located: validated.located(),
        source,
    };
    Ok(LoadOutcome::Loaded(Box::new(Loaded {
        api,
        version,
        seed,
        guarded,
        recovery,
    })))
}

enum BootstrapResolution {
    Use(Source),
    Cancelled,
}

/// When `source` is a packaged seed that is not present on disk (thin installer), downloads the
/// latest signed release from the update channel and returns it as `Source::Version`.
fn maybe_bootstrap(
    startup: &mut bootstrap_ui::Startup,
    validator: &Validator,
    options: &Options,
    source: &Source,
) -> Result<BootstrapResolution, String> {
    let Source::Seed(anchor) = source else {
        return Ok(BootstrapResolution::Use(source.clone()));
    };
    if anchor.library_dir.join(library::LIBRARY).exists() {
        return Ok(BootstrapResolution::Use(source.clone()));
    }
    let origin = bootstrap_origin(options)?;
    let channel = followed_channel(validator.layout(), source, options.channel.as_deref())
        .unwrap_or_else(|| vellum_update::PUBLIC_CHANNEL.to_owned());
    let Some(config) = validator.bootstrap_config(origin, channel) else {
        return Ok(BootstrapResolution::Use(source.clone()));
    };
    let ua_commit = option_env!("VELLUM_COMMIT").unwrap_or("bootstrap");
    match bootstrap_ui::run(startup, &config, ua_commit, options.offscreen) {
        Ok(sha) => Ok(BootstrapResolution::Use(Source::Version(sha))),
        Err(vellum_update::BootstrapError::Cancelled) => Ok(BootstrapResolution::Cancelled),
        Err(vellum_update::BootstrapError::Failed(why)) => {
            Err(format!("could not download Vellum: {why}"))
        }
    }
}

#[cfg(feature = "test-hooks")]
fn bootstrap_origin(options: &Options) -> Result<String, String> {
    if let Some(origin) = &options.update_origin {
        return Ok(origin.trim_end_matches('/').to_owned());
    }
    if vellum_update::UPDATE_HOST.is_empty() {
        return Err("could not download Vellum: no update server configured".to_owned());
    }
    Ok(format!("https://{}", vellum_update::UPDATE_HOST))
}

#[cfg(not(feature = "test-hooks"))]
fn bootstrap_origin(_options: &Options) -> Result<String, String> {
    if vellum_update::UPDATE_HOST.is_empty() {
        return Err("could not download Vellum: no update server configured".to_owned());
    }
    Ok(format!("https://{}", vellum_update::UPDATE_HOST))
}

/// Validates the library of `source` and loads it.
fn open(validator: &Validator, source: &Source) -> Result<(ValidatedLibrary, Api), String> {
    let validated = validator.validate(source)?;
    let api = Api::load(&validated)?;
    Ok((validated, api))
}

/// Builds the host's pre-load validator. Shipped builds always use the compiled release keys.
#[cfg(not(feature = "test-hooks"))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the same signature as the test-hooks build's"
)]
fn make_validator(layout: Layout, _options: &Options) -> Result<Validator, String> {
    Ok(Validator::production(layout))
}

/// Builds the host's pre-load validator, allowing `--public-key` in `test-hooks` builds.
#[cfg(feature = "test-hooks")]
fn make_validator(layout: Layout, options: &Options) -> Result<Validator, String> {
    let Some(path) = &options.public_key else {
        return Ok(Validator::production(layout));
    };
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("--public-key {} could not be read: {error}", path.display()))?;
    let key = PublicKey::parse(&text)
        .map_err(|error| format!("--public-key {} is invalid: {error}", path.display()))?;
    Ok(Validator::with_keys(layout, Keys::one(key)))
}

/// Picks the library source to validate and load at startup, and when that is a version on
/// trial, the source to load instead if it cannot be loaded.
fn choose_source(
    validator: &Validator,
    options: &Options,
    guarded: &mut Option<(Files, u64)>,
    recovery: &mut Option<vellum_update::RecoveryReason>,
) -> Result<(Source, Option<library::SeedAnchor>, Option<Source>), String> {
    #[cfg(feature = "test-hooks")]
    if let Some(library) = &options.library {
        return Ok((Source::Explicit(library.clone()), None, None));
    }
    let exe = std::env::current_exe().map_err(|error| format!("no executable: {error}"))?;
    let anchor = seed_anchor(&exe);
    let mut files = Files {
        validator: validator.clone(),
    };
    let launch_clock = std::time::Instant::now();
    let chosen = guard::guard(
        &mut files,
        &seed_facts(&anchor),
        options.channel.as_deref(),
        guard::now_ms(),
    );
    for note in &chosen.notes {
        eprintln!("guard: {note}");
    }
    mark_after(files.clone(), chosen.started_ms, launch_clock);
    *guarded = Some((files, chosen.started_ms));
    *recovery = chosen.recovery;
    let source = |run: Run| match run {
        Run::Version(sha) => Source::Version(sha),
        Run::Seed => Source::Seed(anchor.clone()),
    };
    let fallback = chosen.fallback.map(source);
    Ok((source(chosen.run), Some(anchor), fallback))
}

/// The update channel this launch follows, or `None` when the library was loaded explicitly
/// rather than installed by the updater.
#[cfg_attr(
    not(feature = "test-hooks"),
    expect(
        clippy::unnecessary_wraps,
        reason = "test-hooks returns None for an explicit library"
    )
)]
fn followed_channel(layout: &Layout, source: &Source, requested: Option<&str>) -> Option<String> {
    #[cfg(feature = "test-hooks")]
    if matches!(source, Source::Explicit(_)) {
        return None;
    }
    let _ = source;
    let current = vellum_update::Current::read(&layout.current_file())
        .ok()
        .flatten();
    Some(
        requested
            .unwrap_or_else(|| vellum_update::followed_channel(current.as_ref()))
            .to_owned(),
    )
}

/// Marks the launch as having survived once [`guard::CRASH_WINDOW`] has passed,
/// from a thread of its own, so that the window's loop is not involved. If the process dies
/// first, the entry stays unmarked and counts as a crash.
fn mark_after(mut files: Files, started_ms: u64, clock: std::time::Instant) {
    std::thread::spawn(move || {
        std::thread::sleep(guard::CRASH_WINDOW.saturating_sub(clock.elapsed()));
        if let Err(error) = guard::observe(&mut files, started_ms, clock.elapsed(), false) {
            eprintln!("guard: launches.json could not be written: {error}");
        }
    });
}

#[cfg(all(test, feature = "test-hooks"))]
mod tests {
    use super::*;

    fn parse(arguments: &[&str]) -> Result<Options, String> {
        options(arguments.iter().map(|&text| text.to_owned()))
    }

    #[test]
    fn the_test_flags_are_read() {
        let options = parse(&["--library", "/l.dylib", "--offscreen", "--for", "2000"]).unwrap();
        assert_eq!(options.library, Some(PathBuf::from("/l.dylib")));
        assert!(options.offscreen);
        #[cfg(target_os = "linux")]
        assert!(parse(&["--headless"]).unwrap().offscreen);
        assert_eq!(
            parse(&["--hang-frame"]).unwrap().fault,
            Some(offscreen::Fault::HangFrame)
        );
        assert_eq!(options.recovery, None);
        assert_eq!(
            parse(&["--recovery"]).unwrap().recovery,
            Some(vellum_update::RecoveryReason::Asked)
        );
        assert_eq!(options.for_ms, Some(2000));
        assert!(parse(&["--for", "soon"]).is_err());
        assert!(parse(&["--library"]).is_err());
        assert!(parse(&["--swap"]).is_err());
        let swap = parse(&["--swap-to", "abc123", "--after-frames", "30", "--layer"]).unwrap();
        assert_eq!(swap.swap_to.as_deref(), Some("abc123"));
        assert_eq!(swap.after_frames, Some(30));
        assert!(swap.layer);
        assert!(parse(&["--after-frames", "many"]).is_err());
        let handoff = parse(&["--start-handoff", "{}"]).unwrap();
        assert_eq!(handoff.start_handoff.as_deref(), Some("{}"));
        assert!(parse(&["--start-handoff"]).is_err());
        let chain = parse(&["--swap-chain", "a,b", "--measure-memory"]).unwrap();
        assert_eq!(chain.swap_chain, ["a", "b"]);
        assert!(chain.measure_memory);
        let channel = parse(&["--channel", "canary", "--offscreen"]).unwrap();
        assert_eq!(channel.channel.as_deref(), Some("canary"));
        assert!(parse(&["--channel", "beta"]).is_err());
        let key = parse(&["--public-key", "/tmp/pub.key", "--offscreen"]).unwrap();
        assert_eq!(key.public_key, Some(PathBuf::from("/tmp/pub.key")));
        assert!(parse(&["--public-key"]).is_err());
        #[cfg(target_os = "macos")]
        {
            let uninstall = parse(&["--uninstall"]).unwrap();
            assert!(uninstall.uninstall);
        }
    }

    #[test]
    fn followed_channel_reads_current_json_and_returns_none_for_explicit_library() {
        let scratch = support::Scratch::new("followed-channel");
        let layout = Layout::new(scratch.path());
        let seed = Source::Seed(crate::library::SeedAnchor {
            library_dir: scratch.path().to_path_buf(),
            version_dir: scratch.path().to_path_buf(),
        });
        assert_eq!(
            followed_channel(&layout, &seed, None).as_deref(),
            Some("public")
        );
        let canary = vellum_update::Current::new("abc".into(), 1, "canary".into());
        std::fs::create_dir_all(layout.root()).unwrap();
        canary.write(&layout.current_file()).unwrap();
        assert_eq!(
            followed_channel(&layout, &seed, None).as_deref(),
            Some("canary")
        );
        assert_eq!(
            followed_channel(&layout, &Source::Explicit(PathBuf::from("/l.dylib")), None),
            None
        );
    }
}
