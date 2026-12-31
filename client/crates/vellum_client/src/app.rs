//! The running app (docs/vellum-3d.md, "Hosts", "Threads" and "Driving the running app"): the
//! client on the frame thread, under the desktop host or the windowless one, fed by the
//! session thread or by a replayed recording, writing its frame log.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use app_client::command::Request;
use app_client::{Client, Input};
use kit_frame::frame::Wake;
use kit_ui::input::{Input as DeviceInput, Lifecycle, Size};
use vellum_host::{Feed, Inbox, Opened, Reached, Ticked};
#[cfg(feature = "tools")]
use vellum_session::protocol::Side;
use vellum_session::protocol::Status;

use crate::audio::Audio;
use crate::bugs::Bugs;
use crate::console::ConsoleService;
use crate::fixture::Fixture;
use crate::frame_log::{FrameLog, Run, Summary};
use crate::options::Options;
use crate::session::Commands;
use crate::settings::Saver;

mod console;
mod failures;
mod feeds;
mod game;
mod installed;
pub mod journal;
mod process;
mod run;
mod saved;
pub mod swap;
pub mod sweep;
pub use saved::window_of;
pub mod telemetry;
mod timing;

pub use app_screens::screens::start::{FormatPick, ModeMenu};
pub(crate) use feeds::{Computer, Place, surface_fixture_feed, surface_live_feed};
pub(crate) use game::StandIn;
pub use installed::record_commit;
pub(crate) use installed::{Installed, platform};
pub use run::run;
#[cfg(feature = "tools")]
pub use run::run_windowless_with_telemetry;
#[cfg(all(
    feature = "winit-host",
    not(any(target_os = "ios", target_os = "android"))
))]
pub(crate) use run::run_with_modes;

mod mode_pick;
pub use mode_pick::mode_pick;

/// The menu descriptors to show and the game lookup supplied by the final assembly.
#[derive(Clone, Copy)]
pub struct AppModes {
    pub menu: fn() -> Result<&'static ModeMenu, &'static str>,
    pub games: crate::session::ModeFactory,
    pub clients: &'static [vellum_module_client::ClientRegistration],
}

impl Default for AppModes {
    fn default() -> Self {
        Self {
            menu: || Ok(ModeMenu::built_in()),
            games: crate::session::ModeFactory::default(),
            clients: &[],
        }
    }
}

impl AppModes {
    pub(crate) fn install_words(self, client: &mut Client) {
        let sources: Vec<_> = self
            .clients
            .iter()
            .filter_map(|entry| entry.words)
            .collect();
        if !sources.is_empty() {
            client.set_words(client.words().with_modules(&sources));
        }
    }
}

/// The window the app opens, and the windowless host stands in for, in logical points: the
/// size `just client` draws a recording at unless told otherwise.
const SIZE: Size = Size {
    width: 1600.0,
    height: 900.0,
};
/// The rate of the windowless host's ticks: the floor's displays are 60 Hz.
const WINDOWLESS_HZ: f32 = 60.0;
/// The line the app prints when its first frame is shown, which `just client smoke` waits for.
pub const FIRST_SHOWN: &str = "vellum: first frame shown";
/// What the app prints at start, followed by the image origin it will download from: `live`,
/// `nowhere` or a stub server's address.
pub const IMAGES_STARTED: &str = "images: ";
/// The line the app prints when it receives new tuning from `--watch`.
pub const DATA_RELOADED: &str = "vellum: data reloaded";
/// The line the app prints when a replayed recording's last script has ended.
pub const FIXTURE_ENDED: &str = "vellum: fixture ended";
/// The line the app prints when a view first says the game is over.
pub const GAME_OVER: &str = "vellum: game over";
/// The line the app prints, followed by the path, when its live socket is listening.
pub const LIVE_SOCKET: &str = "vellum: live socket";

/// What a finished run left.
pub struct Finished {
    pub summary: Summary,
    pub run: Run,
    pub path: PathBuf,
}

/// Where the client's inputs come from.
enum Source {
    /// The session thread, which takes the client's commands.
    Live(Commands),
    /// A recording, replayed on the frame thread; boxed, being several times the size of
    /// `Live`.
    Fixture(Box<Fixture>),
}

/// What the app adds to the host's frame loop.
struct AppFeed {
    source: Option<Source>,
    #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
    opening_socket:
        Option<std::sync::mpsc::Receiver<Option<crate::console::socket::ConsoleSocket>>>,
    /// The frame log, made when the host opens and read back after the run.
    log: Rc<RefCell<Option<Logged>>>,
    /// The folder the frame log is written in.
    log_dir: PathBuf,
    /// When the frame log is summarized.
    finish: Finish,
    /// Whether the recording or live game has ended.
    ended: bool,
    /// Whether the player asked to quit, and what the run's end writes.
    exit: Exit,
    /// The run as known before the host opened; the host fills in the display and adapter.
    run: Run,
    /// Whether the latest view says the AI is searching.
    searching: bool,
    shown_first: bool,
    audio: Option<Audio>,
    /// Writes the settings the client asks to save, in a live game.
    saver: Option<Saver>,
    /// The bug report's picture, tree and views, and where reports go.
    bugs: Bugs,
    /// The run's crash reports, analytics and their uploader, in a run a person plays.
    telemetry: telemetry::Hooks,
    /// The game in progress's frame and AI decision times, and the last finished game's
    /// measures for the telemetry's `game_finished` event.
    measures: crate::field::Measures,
    /// The host's clock at the latest frame, in nanoseconds.
    clock: u64,
    /// The host leaves the graphics choice here when its pipelines are ready.
    tier: crate::tier::Pending,
    /// Watches for safe moments on the start screen to request a library swap, in desktop library
    /// runs whose build has an updater.
    swap: Option<swap::SwapWatch>,
    /// The debug console service thread, owned by the client so console commands never block the
    /// frame thread.
    console: Option<ConsoleService>,
    /// In-flight console command replies waiting to be delivered to the overlay without blocking.
    pending_console: Vec<std::sync::mpsc::Receiver<vellum_console::Reply>>,
    /// Path to `console_history.txt` in the app's data folder, when running live.
    console_history_path: Option<PathBuf>,
    /// The screen last reported to `console`, so unchanged frames allocate nothing.
    last_screen: Option<app_screens::screens::Screen>,
    /// The gameplay backgrounds last reported to the console's `background list`.
    last_table_scene: Option<crate::console::TableSceneStatus>,
    /// Frame-thread runner for `tree`, `png`, and `do` console commands (available in all builds).
    console_ops: crate::live::FrameOps,
    /// Pending async replies from `console_ops` (`png`, `do`) waiting to be forwarded as console replies.
    pending_console_ops: Vec<(
        std::sync::mpsc::Receiver<crate::live::Answer>,
        std::sync::mpsc::Sender<vellum_console::Reply>,
    )>,
    /// The desktop console socket (`$TMPDIR/vellum-console-<pid>.sock`), available in both debug
    /// and release desktop builds.
    #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
    console_socket: Option<crate::console::socket::ConsoleSocket>,
}

/// How the run ends.
#[derive(Default)]
struct Exit {
    /// Whether the player asked to quit (`Request::Quit`), which ends the run.
    quit: bool,
    /// The file written when the player quits the desktop app (`Dirs::quit_marker`), in a
    /// desktop game a person plays.
    marker: Option<PathBuf>,
    /// Whether the host asked for this library's handoff, which it does only before it swaps
    /// in another library, so that the close that follows is not the player quitting.
    handed_off: bool,
}

/// When the frame log is finished and its summary written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Finish {
    /// When the run ends: on the desktop.
    AtExit,
    /// When a replayed recording ends: on a phone, whose app never exits by itself.
    AtFixtureEnd,
    /// When the run ends, which is when the game is over: with `--agent`, which plays a whole
    /// game with nobody at the table.
    GameOver,
    /// Never, since a phone's live game never exits by itself: instead its log is summarized
    /// each time the app is suspended and when the game ends, so that a run reading the log
    /// from outside (`just client phone-search`) finds the counts so far.
    AtSuspend,
    /// When the run ends, which is right after the first frame is shown: with
    /// `--exit-at-first-frame`, which the startup instruction count runs under Callgrind.
    AtFirstFrame,
}

/// The frame log, or why there is none.
type Logged = Result<FrameLog, String>;

impl AppFeed {
    /// Sends `frames_summary` for the frames of the game in progress and of the menus that no
    /// `game_finished` or earlier summary covered.
    fn send_frames_summaries(&mut self, reason: telemetry::Reason) {
        let summaries = ["game", "menus"].map(|screen| self.measures.summary(screen, None));
        self.telemetry
            .frames_summary(summaries.into_iter().flatten(), reason);
    }

    /// Connects the feed to the host's inbox: starts the session thread or the replay, and the
    /// live socket in a build that has one.
    fn attach(
        &mut self,
        modes: crate::session::ModeFactory,
        options: &Options,
        inbox: Inbox,
        window: crate::options::Window,
        settings: Option<&app_client::settings::Settings>,
        dirs: Option<&vellum_shell::Dirs>,
    ) -> Result<(), String> {
        self.bugs.attach(inbox.clone());
        self.telemetry.set_modes(modes);
        let console_inbox = inbox.clone();
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        let socket_inbox = inbox.clone();
        self.source = Some(run::source(
            modes,
            options,
            inbox,
            &self.telemetry,
            window,
            settings,
            dirs,
        )?);
        let (sessions, replays_dir) = match &self.source {
            Some(Source::Live(commands)) => {
                (commands.sessions(), dirs.map(|d| d.data.join("replays")))
            }
            _ => (crate::session::SharedSessions::default(), None),
        };
        self.console_history_path = dirs.map(|d| d.data.join(vellum_console::HISTORY_FILE_NAME));
        if let Some(path) = &self.console_history_path
            && let Ok(text) = std::fs::read_to_string(path)
        {
            console_inbox.send(Input::ConsoleHistory(text));
        }
        let console = ConsoleService::new(sessions, console_inbox, replays_dir);
        console.attach_frame_thread();
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        {
            let claim = process::ProcessClaim::sole();
            self.console_socket = run::start_console_socket(&console, socket_inbox, claim);
        }
        self.console = Some(console);
        Ok(())
    }

    /// Replays the recording `name` from its start as `seat` sees it, in place of the game or
    /// the recording that fed the client until now: the testing screen's press on a recording.
    /// A recording that cannot be had leaves the source as it was, and says why.
    #[cfg(feature = "tools")]
    fn replay(&mut self, name: &str, seat: Side) {
        match Fixture::new(name, seat) {
            Ok(fixture) => {
                self.source = Some(Source::Fixture(Box::new(fixture)));
                self.ended = false;
            }
            Err(error) => eprintln!("vellum: {error}"),
        }
    }

    /// Gives the client an input from the feed itself, noting what the view says first.
    fn give(&mut self, client: &mut Client, input: Input) {
        self.input(&input);
        client.handle(input);
    }

    /// Every input before the client sees it, with when the operating system stamped it where
    /// the host knows.
    fn seen_input(&mut self, input: &Input, stamped: Option<std::time::Instant>) {
        match input {
            Input::Data(_) => println!("{DATA_RELOADED}"),
            Input::DataError(error) => eprintln!("vellum: data reload failed: {error}"),
            Input::Update(update) => {
                if let Some(console) = &self.console {
                    console.set_last_view(update.view.clone());
                }
            }
            _ => {}
        }
        if let Some(Ok(log)) = self.log.borrow_mut().as_mut() {
            log.input_stamped(input, stamped);
        }
        self.bugs.seen(input);
        if matches!(input, Input::BugSaved(Ok(()))) {
            self.telemetry.queue_reports(self.bugs.folder());
        }
        self.telemetry.input(input);
        self.measures.input(input);
        if let Some(left) = self.measures.take_left() {
            self.telemetry
                .frames_summary([left], telemetry::Reason::LeftMatch);
        }
        if let Some(swap) = &mut self.swap {
            swap.input(input);
        }
        if matches!(input, Input::GameStarted { .. })
            && matches!(self.source, Some(Source::Live(_)))
        {
            self.ended = false;
            if let Some(console) = &self.console {
                console.set_recovery_reason(None);
            }
        }
        let mut summarize = false;
        if let Input::Update(update) = input {
            self.searching = matches!(update.view.status, Status::Thinking);
            // A replayed recording ends when its last script has played, not at its game's end.
            let live = matches!(self.source, Some(Source::Live(_)));
            if live
                && !self.ended
                && let Status::Over { outcome } = &update.view.status
            {
                self.ended = true;
                summarize = self.finish == Finish::AtSuspend;
                if let Some(Ok(log)) = self.log.borrow_mut().as_mut() {
                    log.result(
                        game::outcome_text(outcome),
                        u32::from(update.view.turn.number),
                    );
                }
                timing::game_over(&mut self.measures);
                self.telemetry.game_over(
                    update.session,
                    outcome,
                    u32::from(update.view.turn.number),
                    self.measures.finished(),
                    vellum_assets::take_failed_images(),
                );
                println!("{GAME_OVER}");
            }
        }
        if let Input::Device(DeviceInput::Lifecycle(Lifecycle::Suspended)) = input {
            summarize = self.finish == Finish::AtSuspend;
            self.send_frames_summaries(telemetry::Reason::Backgrounded);
            self.telemetry.flush();
        }
        if summarize && let Some(Ok(log)) = self.log.borrow_mut().as_mut() {
            log.summarize();
        }
    }
}

impl Drop for AppFeed {
    /// A phone's app, which nothing else holds the log of, finishes its log when it ends, and
    /// waits until it is written. The desktop's `run` holds the log too, and finishes it itself.
    fn drop(&mut self) {
        if Rc::strong_count(&self.log) > 1 {
            return;
        }
        if let Some(Ok(log)) = self.log.borrow_mut().take()
            && let Err(error) = log.finish()
        {
            eprintln!("vellum: the frame log could not be written: {error}");
        }
    }
}

impl AppFeed {
    fn record_after_frame(&mut self, client: &mut Client, ticked: &Ticked, summarize: bool) {
        let mut log = self.log.borrow_mut();
        let Some(Ok(log)) = log.as_mut() else {
            return;
        };
        while let Some(verb) = client.next_unbuilt() {
            log.unbuilt(verb.name());
        }
        log.unplaced(client.unplaced());
        log.assets(
            client.last_frame().faceless_cards(),
            client.missing_glyphs(),
        );
        timing::legacy_frame(log, client, ticked, self.searching);
        if summarize {
            log.summarize();
        }
        if !self.shown_first && ticked.shown.is_some() {
            self.shown_first = true;
            if let Some(reason) = self
                .console
                .as_ref()
                .and_then(ConsoleService::recovery_reason)
            {
                log.recovery(reason, client);
            }
            timing::first_frame(&mut self.measures);
            // One short line, once, which `just client smoke` waits for.
            println!("{FIRST_SHOWN} at {:.1} ms", ticked.tick as f64 / 1e6);
        }
        if ticked.assets_idle && client.console_open() {
            log.recovery_ready();
        }
    }
}

impl Feed for AppFeed {
    fn offscreen(&mut self) {
        self.audio = self.audio.take().and_then(Audio::for_offscreen);
    }

    fn handoff(&mut self, handoff: &mut serde_json::Map<String, serde_json::Value>) {
        self.exit.handed_off = true;
        if let Some(swap) = &self.swap {
            swap.handoff(handoff);
        }
        if let Some((position, release)) = self.audio.as_mut().and_then(Audio::hand_over) {
            crate::audio::handoff::write(position, Some(release), handoff);
        }
    }

    #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
    fn retired(&mut self, inbox: Inbox) {
        // A library that a live update prepared opens what one process can hold only once,
        // now that the old library is closed (`process`).
        let claim = process::ProcessClaim::retired();
        self.telemetry.retired(claim);
        let Some(handle) = self.console.as_ref().and_then(ConsoleService::handle) else {
            return;
        };
        let (send, receive) = std::sync::mpsc::channel();
        self.opening_socket = Some(receive);
        vellum_host::spawn_named("bind console", move || {
            let socket = run::open_socket(handle, inbox.clone(), claim);
            let _ = send.send(socket);
            inbox.send(Input::Nudge);
        });
    }

    fn activate(&mut self, handoff: &serde_json::Value) -> Option<Input> {
        if let (Some(audio), Some(resume)) = (&self.audio, crate::audio::handoff::read(handoff)) {
            audio.resume(resume);
        }
        swap::updated_to(self.swap.as_ref()?.serial, handoff).map(Input::Updated)
    }

    fn timing_started(&mut self, epoch: std::time::Instant) {
        timing::start(self, epoch);
    }

    fn timing(&mut self, event: &vellum_host::timing::Timing) {
        timing::record(self, event);
    }

    fn opened(&mut self, opened: &Opened) {
        self.open_frame_log(opened);
    }

    fn graphics_ready(&mut self) {
        if let Some(tiered) = self.tier.borrow_mut().take() {
            self.telemetry.tier_chosen(&tiered);
            if let Some(Ok(log)) = self.log.borrow().as_ref() {
                log.tier(tiered);
            }
        }
    }

    fn thermal_drop(&mut self) {
        self.telemetry.thermal_drop();
    }

    fn input(&mut self, input: &Input) {
        self.seen_input(input, None);
    }

    fn failed(&mut self, error: &vellum_protocol::SessionError) {
        failures::refused(error);
    }

    fn stamped_input(&mut self, input: &Input, stamped: std::time::Instant) {
        self.seen_input(input, Some(stamped));
    }

    fn before(&mut self, client: &mut Client, clock: u64) {
        #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
        if let Some(rx) = &self.opening_socket
            && let Ok(socket) = rx.try_recv()
        {
            self.console_socket = socket;
            self.opening_socket = None;
        }
        #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
        self.telemetry.poll_native();
        self.clock = clock;
        self.telemetry.tell(client);
        self.drain_console_replies(client);
        if let Some(Source::Fixture(fixture)) = &mut self.source {
            if let Some(cards) = fixture.cards() {
                client.handle(Input::Cards(Box::new(cards)));
            }
            for update in fixture.due(clock) {
                self.give(client, Input::Update(Box::new(update)));
            }
        }
    }

    fn presented(&mut self, reached: &Reached) {
        self.measures.presented(reached);
    }

    fn after(&mut self, client: &mut Client, ticked: &Ticked) {
        self.telemetry.frame(client.tier(), ticked);
        if let Some(hint) = self.telemetry.take_ai_silent_hint() {
            self.give(client, hint);
        }
        self.telemetry
            .set_overlay(telemetry::overlay_shown(client.last_frame()));
        self.measures.frame(ticked);
        self.bugs.after(client);
        // Whatever path fed the view (a local game, a prepared game, a replay or a guest's
        // game) owed the client the records of its cards first.
        for card in client.take_faceless() {
            vellum_session::journal::error(
                "faces",
                "a view named a card the client has no record of, so it is drawn as the card back",
                serde_json::json!({ "card": card }),
            );
        }
        if let Some(swap) = &mut self.swap {
            swap.after(client, ticked.clock);
            self.telemetry
                .host_replace_failed(swap.take_host_failures());
            self.telemetry.update_refused(swap.take_refused_bad());
        }
        let told = self.swap.as_mut().map(swap::SwapWatch::take_inputs);
        for input in told.into_iter().flatten() {
            self.give(client, input);
        }
        for sound in client.sounds() {
            if let Some(audio) = &self.audio {
                audio.play(*sound);
            }
            if let Some(Ok(log)) = self.log.borrow_mut().as_mut() {
                log.sound(sound.id);
            }
        }
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        if let Some(socket) = &mut self.console_socket {
            socket.drain_into(&mut self.console_ops);
        }
        self.console_ops.trees(client, ticked.clock);
        let client_commands: Vec<_> = self.console.as_ref().map_or_default(|console| {
            let screen = client.screen();
            if self.last_screen != Some(screen) {
                self.last_screen = Some(screen);
                console.set_screen(format!("{screen:?}").to_lowercase());
            }
            let scenes = crate::console::TableSceneStatus {
                active: client.table_scene(),
                drawn: client.drawn_table_scene(),
            };
            if self.last_table_scene != Some(scenes) {
                self.last_table_scene = Some(scenes);
                console.set_table_scene(scenes);
            }
            std::iter::from_fn(|| console.poll_client_command()).collect()
        });
        for cmd in client_commands {
            self.handle_console_client_command(client, ticked.clock, cmd);
        }
        while let Some(command) = client.next_command() {
            match &mut self.source {
                Some(Source::Live(commands)) => {
                    self.telemetry.command(&command);
                    commands.send(command);
                }
                Some(Source::Fixture(fixture)) => match fixture.answer(&command) {
                    Ok((reply, views)) => {
                        client.handle(Input::Reply(reply));
                        for update in views {
                            self.give(client, Input::Update(Box::new(update)));
                        }
                    }
                    Err(error) => eprintln!("vellum: {error}"),
                },
                None => {}
            }
        }
        if ticked.assets_idle
            && let Some(Source::Live(commands)) = &mut self.source
        {
            commands.start_screen_ready();
        }
        let mut summarize = false;
        if let Some(Source::Fixture(fixture)) = &mut self.source {
            fixture.settled(client);
            if !self.ended && fixture.ended(client) {
                self.ended = true;
                fixture.finished_at(ticked.clock);
                println!("{FIXTURE_ENDED} at {:.1} ms", ticked.clock as f64 / 1e6);
            }
            let due = fixture.summary_due(ticked.clock, client.missing_glyphs());
            summarize = due && self.finish == Finish::AtFixtureEnd;
        }
        self.record_after_frame(client, ticked, summarize);
    }

    fn platform_request(&mut self) -> Option<Request> {
        if self.exit.quit {
            return None;
        }
        // The library host drains requests instead of polling Frames::at_end.
        if self.finish == Finish::AtSuspend && self.ended() {
            self.exit.quit = true;
            return Some(Request::Quit);
        }
        if let Some(request) = self
            .console
            .as_ref()
            .and_then(ConsoleService::poll_platform_request)
        {
            return Some(request);
        }
        self.swap.as_mut().and_then(swap::SwapWatch::take_request)
    }

    fn request(&mut self, request: &Request) {
        self.telemetry.request(request);
        match request {
            Request::Music(music) => {
                if let Some(audio) = &self.audio {
                    audio.music(*music);
                }
            }
            Request::Audio {
                master,
                music,
                effects,
                muted,
            } => {
                if let Some(audio) = &self.audio {
                    audio.levels(*master, *music, *effects, *muted);
                }
            }
            Request::Quit | Request::Uninstall => {
                self.exit.quit = true;
                if let Some(swap) = &mut self.swap {
                    swap.request(request);
                }
            }
            Request::UpdateNow => {
                if let Some(swap) = &mut self.swap {
                    swap.request(request);
                }
            }
            Request::SaveSettings(settings) => {
                if let Some(saver) = &self.saver {
                    saver.save(settings.clone());
                }
            }
            #[cfg(feature = "tools")]
            Request::Replay { name, seat } => self.replay(name, *seat),
            Request::FreezeFrame => {
                let replayed = match &self.source {
                    Some(Source::Fixture(fixture)) => Some(fixture.replayed_at(self.clock)),
                    _ => None,
                };
                self.bugs.freeze(replayed);
                timing::freeze(self);
            }
            Request::SaveBug { .. } => timing::save(self, request),
            #[cfg(not(any(target_os = "ios", target_os = "android")))]
            Request::ConsoleRun(line) => {
                if let Some(console) = &self.console {
                    self.pending_console.push(console.submit(line.clone()));
                } else {
                    let registry = vellum_console::Registry::with_defaults(cfg!(feature = "tools"));
                    let reply = registry.run_line(line, None, &mut ());
                    let (tx, rx) = std::sync::mpsc::channel();
                    let _ = tx.send(reply);
                    self.pending_console.push(rx);
                }
            }
            Request::ConsoleSaveHistory(text) => {
                if let Some(path) = &self.console_history_path {
                    let _ = std::fs::write(path, text);
                }
            }
            _ => {}
        }
    }

    fn wake(&self) -> Wake {
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        if self
            .console_socket
            .as_ref()
            .is_some_and(crate::console::socket::ConsoleSocket::has_work)
        {
            return Wake::Now;
        }
        let fixture = match &self.source {
            Some(Source::Fixture(fixture)) => fixture.wake(),
            _ => Wake::Never,
        };
        let swap = self
            .swap
            .as_ref()
            .map_or(Wake::Never, swap::SwapWatch::wake);
        earlier(fixture, swap)
    }

    fn capture_wanted(&mut self) -> bool {
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        if let Some(socket) = &mut self.console_socket {
            socket.drain_into(&mut self.console_ops);
        }
        let console_png = self.console_ops.picture_wanted();
        self.bugs.capture_wanted(console_png)
    }

    fn gpu_fault(&mut self, fault: &vellum_render::GpuFault) {
        failures::gpu_fault(fault);
    }

    fn captured(&mut self, picture: Result<vellum_render::Picture, String>) {
        let picture = self.bugs.captured(picture);
        if let Some(picture) = picture {
            self.console_ops.picture(picture);
        }
    }

    fn scripts(&mut self) -> Vec<(u64, vellum_host::Drive)> {
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        if let Some(socket) = &mut self.console_socket {
            socket.drain_into(&mut self.console_ops);
        }
        self.console_ops.scripts()
    }

    fn script_done(&mut self, id: u64, result: Result<(), String>) {
        self.console_ops.script_done(id, result);
    }

    /// Besides the exit work, a desktop app the player closed (Quit Game, closing the window,
    /// Cmd+Q) writes the quit marker, so that the next launch opens the main menu with Continue
    /// rather than the game. A close that follows a handoff is a library swap, which writes
    /// none, and the host calls this for no client that failed.
    fn exiting(&mut self) {
        timing::exiting(self);
        if !self.exit.handed_off {
            self.send_frames_summaries(telemetry::Reason::Closed);
        }
        if self.exit.handed_off {
            self.telemetry.retire();
        } else {
            self.telemetry.exiting();
        }
        if let Some(marker) = self.exit.marker.as_ref().filter(|_| !self.exit.handed_off)
            && let Err(error) = std::fs::write(marker, b"")
        {
            vellum_session::journal::write_failed_io("quit marker", None, &error);
        }
    }

    fn shutdown_workers(&mut self) {
        #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
        if let Some(rx) = self.opening_socket.take() {
            drop(rx.recv());
        }
        // Release any console command waiting for a frame before joining the workers.
        self.pending_console_ops.clear();
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        drop(self.console_socket.take());
        if let Some(console) = self.console.take() {
            console.close();
        }
        if let Some(Source::Live(commands)) = self.source.take() {
            commands.close_and_join();
        }
        sweep::join();
    }

    fn awaiting_reply(&self) -> bool {
        matches!(&self.source, Some(Source::Live(commands)) if commands.awaiting_reply())
    }

    fn ended(&self) -> bool {
        #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
        if self
            .console_socket
            .as_ref()
            .is_some_and(crate::console::socket::ConsoleSocket::quit)
        {
            return true;
        }
        self.exit.quit
            || (self.finish == Finish::GameOver && self.ended)
            || (self.finish == Finish::AtFirstFrame && self.shown_first)
    }
}

/// The sooner of two wakes.
fn earlier(first: Wake, second: Wake) -> Wake {
    match (first, second) {
        (Wake::Now, _) | (_, Wake::Now) => Wake::Now,
        (Wake::At(a), Wake::At(b)) => Wake::At(a.min(b)),
        (Wake::At(at), Wake::Never) | (Wake::Never, Wake::At(at)) => Wake::At(at),
        (Wake::Never, Wake::Never) => Wake::Never,
    }
}
