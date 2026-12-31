//! The feeds of the app that `vellum_client`'s C functions hand a phone's or a desktop's host:
//! one that replays a recording and one that plays a live game.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use vellum_host::{Feed, Inbox, Opened};

use super::process::ProcessClaim;
use super::{AppFeed, Exit, Finish, Installed, Source, StandIn, game, journal, swap, telemetry};
use crate::audio::Audio;
use crate::bugs::Bugs;
use crate::console::ConsoleService;
use crate::fixture::Fixture;
use crate::frame_log::{FrameLog, Run};
use crate::multiplayer::connect::installed_connector;
use crate::places::{checkout, now_ms};
use crate::session;
use crate::settings::Saver;

impl AppFeed {
    pub(super) fn open_frame_log(&mut self, opened: &Opened) {
        self.run.display_hz = opened.display_hz;
        self.run.adapter.clone_from(&opened.adapter);
        let log = FrameLog::create(&self.log_dir, &self.run)
            .map_err(|error| format!("the frame log could not be written: {error}"));
        let tiered = self.tier.borrow_mut().take();
        self.telemetry.opened(
            opened,
            tiered.as_ref(),
            log.as_ref().ok().map(FrameLog::path),
        );
        if let (Ok(log), Some(tiered)) = (&log, tiered) {
            log.tier(tiered);
        }
        *self.log.borrow_mut() = Some(log);
    }
}

/// The feed of a phone's app (`vellum_client`'s C functions): it replays `fixture`, the recording
/// `name`, writes its frame log in `log_dir`, and summarizes it when the replay ends. The
/// log counts frames against `display_hz`, the display's highest rate, where the host's rate
/// rule starts.
pub(crate) fn surface_fixture_feed(
    name: &str,
    fixture: Fixture,
    log_dir: PathBuf,
    display_hz: f32,
    inbox: Inbox,
    tier: crate::tier::Pending,
) -> Box<dyn Feed> {
    let mut bugs = Bugs::new(vellum_session::bugs::dir());
    bugs.attach(inbox);
    surface_app_feed(
        Source::Fixture(Box::new(fixture)),
        Some(name.to_owned()),
        None,
        log_dir,
        display_hz,
        Parts {
            finish: Finish::AtFixtureEnd,
            bugs,
            telemetry: telemetry::Hooks::off(),
            audio: None,
            saver: None,
            tier,
            swap: None,
            quit_marker: None,
            console: None,
            #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
            console_socket: None,
            console_history_path: None,
        },
    )
}

/// Where the app that plays a live game runs, and what that changes.
pub(crate) enum Place {
    /// A phone, whose host names its data folder. A game a person plays has the settings saved
    /// there and their writer (`installed`); an agent's stand-in game has neither, so that it
    /// changes nothing the player saved. Its host uploads the bug reports it saves.
    Mobile {
        data_dir: PathBuf,
        tier: crate::tier::Pending,
        installed: Option<Box<Installed>>,
        channel: Option<String>,
    },
    /// A desktop, run as the whole app (`VELLUM_MODE_COMPUTER`).
    Computer(Box<Computer>),
}

impl Place {
    fn into_parts(
        self,
    ) -> (
        vellum_shell::Dirs,
        PathBuf,
        Option<Installed>,
        crate::tier::Pending,
        Option<swap::SwapWatch>,
        Option<String>,
        u32,
    ) {
        match self {
            Place::Mobile {
                data_dir,
                tier,
                installed,
                channel,
            } => (
                super::installed::mobile_dirs(&data_dir),
                data_dir,
                installed.map(|installed| *installed),
                tier,
                None,
                channel,
                0,
            ),
            Place::Computer(computer) => {
                let Computer {
                    dirs,
                    log_dir,
                    installed,
                    tier,
                    swap,
                    channel,
                    host_interface,
                } = *computer;
                (
                    dirs,
                    log_dir,
                    Some(installed),
                    tier,
                    swap,
                    channel,
                    host_interface,
                )
            }
        }
    }
}

/// The desktop app, as the C functions start it.
pub(crate) struct Computer {
    /// Its folders: the installed app's, or those under the data folder the host named.
    pub(crate) dirs: vellum_shell::Dirs,
    /// Where its frame log is written: the data folder the host named, or else the cache's
    /// frames folder, as the static binary's is.
    pub(crate) log_dir: PathBuf,
    /// Its saved settings, their writer and its bugs folder.
    pub(crate) installed: Installed,
    /// Where the host's setup leaves how it chose the tier, for the frame log.
    pub(crate) tier: crate::tier::Pending,
    /// Watches for safe moments to request a library swap, when the updater is running.
    pub(crate) swap: Option<swap::SwapWatch>,
    /// The update channel the host follows, or `None` when not installed by the updater.
    pub(crate) channel: Option<String>,
    /// The desktop host's interface version determines which recovery commands it can run.
    pub(crate) host_interface: u32,
}

/// The feed of an app that plays a live game: the session thread keeps its replays and its
/// ledger of games in the data folder of `place`, as the web app keeps them in its data folder,
/// and sends its views to `inbox`. A phone writes its frame log there too. With `stand_in`, that agent answers the person's
/// decisions in a fresh game. The log names `display_hz`, as `surface_fixture_feed`'s does.
#[expect(
    clippy::too_many_arguments,
    reason = "startup inputs for the native feed"
)]
pub(crate) fn surface_live_feed(
    modes: session::ModeFactory,
    place: Place,
    stand_in: Option<StandIn>,
    display_hz: f32,
    resume: Option<crate::audio::Resume>,
    monitor_version: Option<(&Path, &Path)>,
    recovery: Option<vellum_update::RecoveryMarker>,
    inbox: Inbox,
    staged: bool,
) -> Box<dyn Feed> {
    // Only the desktop app writes the quit marker, and not for an agent's stand-in game: a
    // phone cannot tell the player closing its app from the system stopping it.
    let computer = matches!(place, Place::Computer(_));
    let (dirs, log_dir, installed, tier, swap, channel, host_interface) = place.into_parts();
    let quit_marker = (computer && stand_in.is_none()).then(|| dirs.quit_marker());
    // A library that a live update prepares (`staged`) builds all of this while the old library
    // still runs. The old library closes only after the new one is activated. What one process
    // can hold only once waits for `AppFeed::retired`, where it takes a `ProcessClaim`: the
    // console endpoint, the crash handler and sending from the telemetry spool (`process`
    // lists them). The settings writer takes its lock again at each save
    // (`settings::Saver::open`). The rest can be shared for that moment. The journal and the
    // ledger are appended one line at a time. A swap waits for no game to be in progress, so
    // the old library adds no game to the ledger and leaves no pending record for the new one's
    // recovery. The bugs folder and the spool are written by renaming finished files into place.
    // The audio output is a second stream on the same device, and the old library's music
    // plays on only until the new one takes it over (`Audio::hand_over`). The multiplayer host
    // key in `<data>/multiplayer/` is opened only when the player hosts or resumes a room.
    let claim = ProcessClaim::at_start(staged);
    journal::open_player_dirs(&dirs);
    journal::report_write_failures(inbox.clone());
    let mut telemetry = telemetry::Hooks::for_surface(
        dirs.data.clone(),
        installed.as_ref().and_then(|app| app.settings.as_ref()),
        stand_in.is_some(),
        channel.as_deref(),
        computer,
        monitor_version,
        claim,
    );
    telemetry.set_modes(modes);
    let calibrate = installed.is_some();
    let resolved = stand_in.map(resolve_stand_in);
    let game = resolved.as_ref().map(|(agent, deck, opponent, seed)| {
        game::description(agent, opponent, deck, *seed, vellum_host::Class::Default)
    });
    // A person's live game plays sound at the saved levels. An agent's stand-in game stays
    // silent, so that smoke runs make no noise, as `Audio::start_with` does for a desktop run
    // with no window. Safe mode (recovery mode) also disables audio.
    let silent = game.is_some() || recovery.is_some();
    let (mut bugs, saver, settings) = match installed {
        Some(installed) => (installed.bugs, installed.saver, installed.settings),
        None => (Bugs::new(dirs.bugs.clone()), None, None),
    };
    telemetry.queue_reports(bugs.folder());
    bugs.attach(inbox.clone());
    let audio = (!silent).then(|| {
        let mut audio = Audio::start_with(false, settings.as_ref());
        // The desktop host's `--offscreen` mode is how checks run the whole app with no
        // window (the swap, package and recovery checks). Its output stays open so that those
        // checks still see the music play, but at no volume, so that they make no noise.
        if offscreen_host() {
            audio = audio.muted();
        }
        if let Some(resume) = resume {
            audio.resume(resume);
        }
        audio
    });
    let replays_dir = dirs.data.join("replays");
    let console_history_path = Some(load_console_history(&dirs.data, &inbox));
    let console_inbox = inbox.clone();
    let setup = session::Setup {
        modes,
        data: Some(dirs.clone()),
        replays: telemetry.replays(),
        recovery: recovery.is_some(),
        // Only the command line can name agents to offer (`--offer`).
        offered: Vec::new(),
        // Only the command line can resume a replay file (`--replay`). This app resumes its
        // newest game from the data folder.
        resume: None,
        played_by: resolved.map(|(agent, deck, opponent, seed)| session::PlayedBy {
            agent,
            opponent,
            deck,
            seed,
        }),
        // An installed app has saved settings to keep the result in. A phone's unattended
        // runs, which have none, measure nothing.
        always_relay: settings.as_ref().is_some_and(|s| s.always_relay),
        calibration: calibrate.then(|| session::Calibration {
            settings: settings.clone(),
            telemetry: telemetry.weak_telemetry(),
        }),
    };
    let recovery_reason = recovery.map(|marker| marker.reason.as_str().to_owned());
    let connect = installed_connector(setup.always_relay);
    let commands = session::spawn(
        vellum_host::Class::Default,
        {
            let inbox = inbox.clone();
            // Over iroh, unless a test on this thread chose otherwise
            // (`connect_this_thread_with`).
            move || setup.build_connected(inbox.clone(), &connect)
        },
        inbox,
    );
    let live_console = start_live_console(
        commands.sessions(),
        console_inbox,
        replays_dir,
        host_interface,
        recovery_reason,
        claim,
    );
    let parts = Parts {
        finish: Finish::AtSuspend,
        bugs,
        telemetry,
        audio,
        saver,
        tier,
        swap,
        quit_marker,
        console: Some(live_console.service),
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        console_socket: live_console.socket,
        console_history_path,
    };
    surface_app_feed(
        Source::Live(commands),
        None,
        game,
        log_dir,
        display_hz,
        parts,
    )
}

fn resolve_stand_in(stand_in: StandIn) -> (String, String, String, u64) {
    let deck = stand_in
        .deck
        .unwrap_or_else(|| crate::options::DECK.to_owned());
    let opponent = stand_in
        .opponent
        .unwrap_or_else(|| crate::options::OPPONENT.to_owned());
    let seed = stand_in.seed.unwrap_or_else(session::clock_seed);
    (stand_in.agent, deck, opponent, seed)
}

struct LiveConsole {
    service: ConsoleService,
    #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
    socket: Option<crate::console::socket::ConsoleSocket>,
}

fn load_console_history(data_dir: &std::path::Path, inbox: &Inbox) -> PathBuf {
    let path = data_dir.join(vellum_console::HISTORY_FILE_NAME);
    if let Ok(text) = std::fs::read_to_string(&path) {
        inbox.send(app_client::Input::ConsoleHistory(text));
    }
    path
}

fn start_live_console(
    sessions: crate::session::SharedSessions,
    inbox: Inbox,
    replays_dir: PathBuf,
    host_interface: u32,
    recovery_reason: Option<String>,
    claim: Option<ProcessClaim>,
) -> LiveConsole {
    #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
    let socket_inbox = inbox.clone();
    let service = ConsoleService::new(sessions, inbox, Some(replays_dir));
    service.set_recovery_reason(recovery_reason);
    service.attach_host(host_interface);
    #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
    let socket =
        claim.and_then(|claim| super::run::start_console_socket(&service, socket_inbox, claim));
    #[cfg(any(target_os = "ios", target_os = "android"))]
    let _ = claim;
    LiveConsole {
        service,
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        socket,
    }
}

/// What differs between the feeds `surface_app_feed` makes.
struct Parts {
    /// When the frame log is summarized.
    finish: Finish,
    /// Where bug reports go.
    bugs: Bugs,
    telemetry: telemetry::Hooks,
    /// The audio thread, in a game a person plays.
    audio: Option<Audio>,
    /// The writer of the settings the client asks to save.
    saver: Option<Saver>,
    /// How the tier was chosen, which the host's setup leaves for the frame log.
    tier: crate::tier::Pending,
    /// Watches for safe moments to request a library swap, when the updater is running.
    swap: Option<swap::SwapWatch>,
    /// The file written when the player quits the desktop app (`Dirs::quit_marker`).
    quit_marker: Option<PathBuf>,
    /// The debug console service thread for live feeds.
    console: Option<ConsoleService>,
    /// The desktop console socket listener for live feeds.
    #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
    console_socket: Option<crate::console::socket::ConsoleSocket>,
    /// Path to `console_history.txt` in the app's data folder, when running live.
    console_history_path: Option<PathBuf>,
}

/// The feed of `source` that the C functions' host holds, writing its frame log in `log_dir`
/// against `display_hz`, with the rest of what it holds in `parts`.
fn surface_app_feed(
    source: Source,
    fixture: Option<String>,
    game: Option<String>,
    log_dir: PathBuf,
    display_hz: f32,
    parts: Parts,
) -> Box<dyn Feed> {
    let Parts {
        finish,
        bugs,
        telemetry,
        audio,
        saver,
        tier,
        swap,
        quit_marker,
        console,
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        console_socket,
        console_history_path,
    } = parts;
    Box::new(AppFeed {
        source: Some(source),
        #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
        opening_socket: None,
        log: Rc::new(RefCell::new(None)),
        log_dir,
        finish,
        ended: false,
        exit: Exit {
            marker: quit_marker,
            ..Exit::default()
        },
        run: Run {
            checkout: checkout(),
            pid: std::process::id(),
            started_ms: now_ms(),
            window: "phone".to_owned(),
            display_hz,
            adapter: String::new(),
            load: None,
            fixture,
            pause_at_ms: None,
            drive: None,
            load_threads: None,
            slow_gpu_ms: None,
            game,
        },
        searching: false,
        shown_first: false,
        audio,
        saver,
        bugs,
        telemetry,
        measures: crate::field::Measures::default(),
        clock: 0,
        tier,
        swap,
        console,
        pending_console: Vec::new(),
        console_history_path,
        last_screen: None,
        last_table_scene: None,
        console_ops: crate::live::FrameOps::new(crate::places::out_dir()),
        pending_console_ops: Vec::new(),
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        console_socket,
    })
}

#[cfg(test)]
mod telemetry_test;

/// Whether the desktop host runs this library in its hidden offscreen mode, which only checks
/// and tools use. The host takes `--offscreen` on its command line, and the C interface does
/// not pass it on.
fn offscreen_host() -> bool {
    std::env::args_os().any(|arg| arg == "--offscreen")
}
