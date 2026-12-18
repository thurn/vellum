//! `run`, which runs the desktop app under the winit host or the windowless one, and the
//! helpers that start its source and finish its frame log.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use app_client::settings::Settings;
use std::path::{Path, PathBuf};

use app_client::{Client, Config, Input};
use vellum_host::{Inbox, Windowless, WindowlessOptions};
#[cfg(all(
    feature = "winit-host",
    not(any(target_os = "ios", target_os = "android"))
))]
use vellum_host::{WindowMode, WinitHost};
use vellum_link::{Link, LinkError};
use vellum_link_iroh::{Identity, IrohHost, IrohLink};
#[cfg(feature = "tools")]
use vellum_session::protocol::Side;
use vellum_shell::Dirs;

#[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
use super::LIVE_SOCKET;
use super::installed::Installed;
use super::{
    AppFeed, Exit, Finish, Finished, IMAGES_STARTED, Logged, SIZE, Source, WINDOWLESS_HZ, game,
    journal, saved, telemetry,
};
#[cfg(feature = "tools")]
use crate::fixture::Fixture;
use crate::multiplayer::{Dial, Endpoint, Guest};
use crate::options::{Options, Window};
use crate::places::frames_dir;
use crate::session::{self, Live};

/// Runs the app as `options` say, until its window closes or `--for` has passed.
///
/// # Errors
///
/// When an option's value names nothing, the host cannot start, or the frame log cannot be
/// written.
pub fn run(options: &Options) -> Result<Finished, String> {
    run_in(options, Installed::for_run(options), None)
}

/// Runs the windowless desktop app with an isolated profile and caller-supplied telemetry.
///
/// # Errors
///
/// When `options` requests a window or the app cannot run.
#[cfg(feature = "tools")]
pub fn run_windowless_with_telemetry(
    options: &Options,
    dirs: &Dirs,
    telemetry: telemetry::Hooks,
) -> Result<Finished, String> {
    if options.window != Some(Window::None) {
        return Err("this run requires --window none".to_owned());
    }
    run_in(options, Installed::in_dirs(dirs), Some((dirs, telemetry)))
}

fn run_in(
    options: &Options,
    mut installed: Installed,
    isolated: Option<(&Dirs, telemetry::Hooks)>,
) -> Result<Finished, String> {
    let pause_at = pause_at(options)?;
    let settings = installed.settings.clone();
    let window = saved::window_of(options, settings.as_ref());
    let run = game::run_of(options, window, pause_at);
    // Started before the host, from the main thread, and stopped when the run ends.
    let _load = options
        .load
        .map(|(threads, class)| crate::load::start(threads, class));
    #[cfg(feature = "tools")]
    let drive = options
        .drive
        .as_deref()
        .map(crate::options::drive_script)
        .transpose()?;
    let (dirs, telemetry) = isolated.map_or_else(
        || (None, telemetry::Hooks::for_run(options, settings.as_ref())),
        |(dirs, telemetry)| (Some(dirs), telemetry),
    );
    telemetry.queue_reports(installed.bugs.folder());
    let data = crate::data::embedded()?;
    #[cfg(feature = "tools")]
    let (data, reload) = crate::data::initial(data, options.watch);
    let (setup, tier) = crate::tier::setup(settings.as_ref(), options.probe, Arc::clone(&data));
    // Runs with no window, or with a window behind the others, are agents' and checks' runs
    // while a person works, so they make no sound.
    let audio = installed.audio(matches!(window, Window::None | Window::Background));
    let log = Rc::new(RefCell::new(None));
    // Only the winit host draws the screen saver's controls.
    #[cfg(all(
        feature = "winit-host",
        not(any(target_os = "ios", target_os = "android"))
    ))]
    let saver_present = installed.saver.is_some();
    let client = build_client(data, &mut installed)?;
    let Installed { saver, bugs, .. } = installed;
    let mut feed = AppFeed {
        source: None,
        #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
        opening_socket: None,
        log: Rc::clone(&log),
        log_dir: dirs.map_or_else(frames_dir, |dirs| dirs.logs.clone()),
        finish: finish_when(options),
        ended: false,
        // A developer's run resumes the newest game at every launch: it writes no quit marker.
        exit: Exit::default(),
        run: run.clone(),
        searching: false,
        shown_first: false,
        audio: Some(audio),
        saver,
        bugs,
        telemetry,
        measures: crate::field::Measures::default(),
        clock: 0,
        tier,
        swap: None,
        console: None,
        pending_console: Vec::new(),
        console_history_path: None,
        last_screen: None,
        console_ops: crate::live::FrameOps::new(crate::places::out_dir()),
        pending_console_ops: Vec::new(),
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        console_socket: None,
    };
    // Tools that start the app read this line to check that a smoke asked for no image host.
    println!("{IMAGES_STARTED}{}", options.images.name());
    let hosted = match window {
        Window::None => {
            let host = windowless(options, pause_at);
            #[cfg(feature = "tools")]
            let host = host.driven(drive).with_images(options.images);
            feed.attach(options, host.inbox(), window, settings.as_ref(), dirs)?;
            #[cfg(feature = "tools")]
            let _watch = start_tools(reload, &host.inbox())?;
            host.run(client, Box::new(feed), setup)
        }
        // A phone's app is its Swift or Kotlin host, which calls `crate::ffi`.
        #[cfg(any(target_os = "ios", target_os = "android"))]
        _ => Err(
            "a phone has no desktop window: its host calls vellum_client's C functions".to_owned(),
        ),
        // The desktop library, built without the winit host, is given its window by the
        // program that loads it.
        #[cfg(not(any(feature = "winit-host", target_os = "ios", target_os = "android")))]
        _ => Err("this build has no window of its own: run it with --window none".to_owned()),
        #[cfg(all(
            feature = "winit-host",
            not(any(target_os = "ios", target_os = "android"))
        ))]
        _ => {
            let saved = settings.as_ref();
            let host = winit_host(options, window, saver_present, saved, pause_at)?;
            #[cfg(feature = "tools")]
            let host = host.driven(drive);
            feed.attach(options, host.inbox(), window, settings.as_ref(), dirs)?;
            #[cfg(feature = "tools")]
            let _watch = start_tools(reload, &host.inbox())?;
            host.run(client, Box::new(feed), setup)
        }
    };
    let log = log.borrow_mut().take();
    finish_run(log, hosted)
}

fn windowless(options: &Options, pause_at: Option<u64>) -> Windowless {
    Windowless::new(WindowlessOptions {
        size: SIZE,
        scale: f32::from(options.scale),
        hz: WINDOWLESS_HZ,
        pause_at,
        end_after: options.run_for,
        slow_gpu: options.slow_gpu.unwrap_or_default(),
    })
}

fn finish_when(options: &Options) -> Finish {
    if options.exit_at_first_frame {
        Finish::AtFirstFrame
    } else if options.agent.is_some() {
        Finish::GameOver
    } else {
        Finish::AtExit
    }
}

fn build_client(
    data: Arc<kit_base::data::Data>,
    installed: &mut Installed,
) -> Result<Client, String> {
    let mut client = Client::new(data, Config::LARGEST);
    if let Some(words) = locale_from_env()? {
        client.set_words(words);
    }
    client.set_build_commit(env!("VELLUM_COMMIT"));
    client.handle(Input::Stories(story_sources()));
    installed.hand_over(&mut client);
    Ok(client)
}

/// The test locale named by `VELLUM_CLIENT_LOCALE`, if set. Follows `VELLUM_CLIENT_SCANS` so a
/// headless run can override the locale without a CLI flag.
fn locale_from_env() -> Result<Option<vellum_words::Words>, String> {
    let Ok(value) = std::env::var("VELLUM_CLIENT_LOCALE") else {
        return Ok(None);
    };
    let trimmed = value.trim();
    match trimmed {
        "" | "en" | "en-US" => Ok(None),
        #[cfg(feature = "tools")]
        "doubled" => Ok(Some(vellum_words::Words::doubled())),
        other => Err(format!(
            "VELLUM_CLIENT_LOCALE={other:?}: unknown locale; expected en-US{}",
            if cfg!(feature = "tools") {
                " or doubled"
            } else {
                ""
            }
        )),
    }
}

/// The desktop window `options` ask for, opened as `window` says, following the saved Full
/// Screen setting when `follow_saved_mode`, which stops the clock at `pause_at` and adds
/// `slow_gpu` to each frame.
#[cfg(all(
    feature = "winit-host",
    not(any(target_os = "ios", target_os = "android"))
))]
fn winit_host(
    options: &Options,
    window: Window,
    follow_saved_mode: bool,
    settings: Option<&app_client::settings::Settings>,
    pause_at: Option<u64>,
) -> Result<WinitHost, String> {
    let mode = match window {
        Window::Background => WindowMode::Background,
        Window::Foreground => WindowMode::Foreground,
        _ => WindowMode::Fullscreen,
    };
    WinitHost::new(vellum_host::Options {
        mode,
        follow_saved_mode,
        title: "Vellum".to_owned(),
        size: (f64::from(SIZE.width), f64::from(SIZE.height)),
        saved_size: settings
            .map_or_else(Default::default, Clone::clone)
            .window_size
            .size(),
        pause_at,
        end_after: options.run_for,
        slow_gpu: options.slow_gpu.unwrap_or_default(),
        fixed_hz: options.fixed_hz.map(f32::from),
        images: options.images,
    })
}

/// A tools build lists the recordings, so its start screen offers the testing screen. Listing
/// hashes every source file the recordings pack depends on, which cost about 250 million of the
/// startup's instructions on the main thread, so a worker thread does it and sends the names to
/// the client's inbox once it has them.
#[cfg(feature = "tools")]
fn start_tools(
    reload: Option<crate::data::Reload>,
    inbox: &vellum_host::Inbox,
) -> Result<Option<vellum_host::WatchingData>, String> {
    list_recordings(inbox.clone());
    crate::data::start_watch(reload, inbox.clone())
}

#[cfg(feature = "tools")]
fn list_recordings(inbox: vellum_host::Inbox) {
    // The thread is left running: a run that ends first takes it down with the process.
    drop(vellum_host::spawn_named("recordings", move || {
        match vellum_inspect::recordings::listed() {
            Ok(names) => {
                // False only once the host has ended, when nobody needs the names.
                let _ = inbox.send(Input::Recordings(names));
            }
            Err(error) => eprintln!("vellum: the testing screen has no recordings: {error}"),
        }
    }));
}

#[cfg(feature = "tools")]
fn story_sources() -> Arc<[app_client::stories::Source]> {
    vellum_inspect::gallery_sources().unwrap_or_else(|why| {
        eprintln!("vellum: could not load checkout stories: {why}");
        app_client::stories::embedded()
    })
}

#[cfg(not(feature = "tools"))]
use app_client::stories::embedded as story_sources;

/// Finishes the frame log after the host exits, keeping the host's error if it failed. A host
/// that called `Feed::exiting` has written the summary already, and `FrameLog::finish` then
/// writes nothing more.
fn finish_run(log: Option<Logged>, hosted: Result<(), String>) -> Result<Finished, String> {
    if let Err(error) = hosted {
        // The log still gets its summary, so that the frames before the error can be read.
        if let Some(Ok(log)) = log {
            let _ = log.finish();
        }
        return Err(error);
    }
    let log = log.ok_or("the host ended before it opened")??;
    let path = log.path().to_owned();
    let summary = log
        .finish()
        .map_err(|error| format!("the frame log could not be written: {error}"))?;
    let run = crate::frame_log::read_run(&path)?;
    Ok(Finished { summary, run, path })
}

/// The session thread, or with `--fixture` the recording. With `--agent`, the session starts a
/// fresh game that the agent plays for the viewer, and keeps no replay or ledger, so that
/// neither app has an unfinished game of it to resume. With `--replay`, it resumes that file's
/// game and likewise keeps none. Each finished game's replay is uploaded through `replays`, the
/// run's telemetry, which a run nobody plays has none of.
// Only the recording can fail to start, and only a build with `tools` has one.
#[cfg_attr(not(feature = "tools"), expect(clippy::unnecessary_wraps))]
pub(super) fn source(
    options: &Options,
    inbox: Inbox,
    telemetry: &telemetry::Hooks,
    window: Window,
    settings: Option<&Settings>,
    dirs: Option<&Dirs>,
) -> Result<Source, String> {
    #[cfg(feature = "tools")]
    if let Some(name) = &options.fixture {
        return Fixture::new(name, Side::YOU).map(|fixture| Source::Fixture(Box::new(fixture)));
    }
    #[cfg(not(feature = "tools"))]
    let _ = options;
    let resume = options.replay.clone();
    // A resumed replay or table, like a game an agent plays, keeps no replay or ledger.
    let data = journal::folders_for(options, || dirs.cloned().or_else(saved::data_dirs));
    journal::report_write_failures(inbox.clone());
    let played_by = options.agent.as_ref().map(|agent| {
        (
            agent.clone(),
            options.opponent.clone(),
            options.deck.clone(),
            options.seed,
        )
    });
    let offer = options.offer.clone();
    let calibrate = window != Window::None && data.is_some();
    let settings = settings.cloned();
    let analytics = telemetry.weak_telemetry();
    let replays = telemetry.replays();
    Ok(Source::Live(session::spawn(
        options.search_class,
        {
            let inbox = inbox.clone();
            move || {
                let mut live = Live::new(data.clone(), inbox.clone())
                    .offering(&offer)
                    .uploading(replays.clone());
                if let Some(path) = resume.clone() {
                    live = live.resuming(path);
                }
                live = live.hosting_with(open_endpoint).joining_as({
                    let data = data.as_ref().map(|dirs| dirs.data.clone());
                    move || guest(data.clone())
                });
                if calibrate {
                    live = live.calibrating(
                        settings.as_ref(),
                        analytics.clone(),
                        Box::new(|| Some(crate::calibration::measure())),
                    );
                }
                match &played_by {
                    Some((agent, opponent, deck, seed)) => live
                        .played_by(agent, opponent, deck, *seed)
                        .expect("validated deck"),
                    None => live,
                }
            }
        },
        inbox,
    )))
}

/// Opens the endpoint a hosted room's guests reach, with the key kept in the file at `key`
/// (`Identity::open` makes the key if the file is new).
fn open_endpoint(key: &Path) -> Result<Endpoint, LinkError> {
    let identity = Identity::open(key)?;
    let (host, invite) = IrohHost::open(identity)?;
    let accepting = host.clone();
    Ok(Endpoint {
        invite,
        accept: Box::new(move || {
            accepting
                .accept()
                .map(|link| Box::new(link) as Box<dyn Link>)
        }),
        close: Box::new(move || {
            let _ = host.close();
        }),
    })
}

/// A guest that dials over iroh with the install's one guest key,
/// `<data>/multiplayer/guest.key`. Without a data folder it has no key file and cannot dial.
/// `Joining` sets its name from the command.
fn guest(data: Option<PathBuf>) -> Guest {
    let key = data
        .as_ref()
        .map(|data| data.join("multiplayer").join("guest.key"));
    let dial: Dial = Box::new(move |invite| {
        let key = key.as_ref().ok_or(LinkError::Closed)?;
        if let Some(folder) = key.parent() {
            std::fs::create_dir_all(folder).map_err(|e| LinkError::Io(e.to_string()))?;
        }
        let link = IrohLink::connect(Identity::open(key)?, invite)?;
        Ok(Box::new(link) as Box<dyn Link>)
    });
    Guest::new(String::new(), data, dial)
}

/// Where `--pause-at` stops the clock, in nanoseconds.
fn pause_at(options: &Options) -> Result<Option<u64>, String> {
    let Some(text) = &options.pause_at else {
        return Ok(None);
    };
    #[cfg(feature = "tools")]
    return crate::fixture::moment(text, options.fixture.as_deref(), SIZE).map(Some);
    #[cfg(not(feature = "tools"))]
    Err(format!("--pause-at {text}: this build cannot pause"))
}

/// Opens the console socket for this process and prints its path. A socket that cannot be made
/// leaves the app running without one.
#[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
pub(super) fn start_console_socket(
    console: &crate::console::ConsoleService,
    inbox: Inbox,
) -> Option<crate::console::socket::ConsoleSocket> {
    open_socket(console.handle()?, inbox)
}

#[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
pub(super) fn open_socket(
    handle: crate::console::ConsoleHandle,
    inbox: Inbox,
) -> Option<crate::console::socket::ConsoleSocket> {
    let pid = std::process::id();
    let dir = crate::console::socket::socket_dir();
    match crate::console::socket::ConsoleSocket::start(&dir, pid, handle, inbox) {
        Ok(socket) => {
            println!("{LIVE_SOCKET} {}", socket.path().display());
            Some(socket)
        }
        Err(error) => {
            eprintln!("vellum: {error}");
            None
        }
    }
}
