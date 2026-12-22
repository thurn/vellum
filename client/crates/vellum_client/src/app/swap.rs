//! Watches for safe moments on the start screen to ask the host to swap to a newly downloaded
//! version of the library (`Request::SwapLibrary`), and tells the client while an update is on
//! its way (`Input::Updating`).
//!
//! The first safe frame on Start is one with no live session, active
//! control, pending decision or unsaved edit (`Client::ready_for_swap`).
//! The library handoff keeps the player's draft and place on the menu.
//! The updater wakes the app when a download starts, ends or becomes ready.
//!
//! During an engine game, a ready version is checked against the game's save and swapped to at
//! a turn's beginning when it resumes the game exactly as it was played ([`check`]).
//!
//! Idle checks, once every [`IDLE_INTERVAL_NS`] while the start screen sits with no user input,
//! tell the updater to install a newer desktop host it has ready (`UpdateSource::install_host`),
//! which takes effect at the next launch, and the watch counts the installs that failed for
//! telemetry ([`SwapWatch::take_host_failures`]).

use std::path::PathBuf;

use app_client::command::Request;
use app_client::{Client, Input, Screen};
use kit_frame::frame::Wake;
use kit_ui::input::Input as DeviceInput;
use vellum_session::protocol::Status;

pub mod check;

use check::{InGame, Moment};

/// How long the start screen must sit with no user input before an idle check installs a ready
/// host, and how often idle checks repeat: ten seconds, in nanoseconds (the host clock's unit).
pub const IDLE_INTERVAL_NS: u64 = 10_000_000_000;

/// The handoff key that holds the release number of the library that wrote it.
pub const HANDOFF_SERIAL: &str = "serial";

/// Where [`SwapWatch`] asks which downloaded version is ready and reports whether a game is in
/// progress.
pub trait UpdateSource: Send {
    /// The commit of a complete, verified version on disk, if any.
    fn ready(&self) -> Option<String>;

    /// Tells the updater whether a game is in progress so downloads throttle during play.
    fn set_playing(&self, _playing: bool) {}

    /// Whether the updater is downloading a newer version now.
    fn fetching(&self) -> bool {
        false
    }

    /// Whether a newer desktop host is downloaded and verified, waiting for a safe moment.
    fn host_ready(&self) -> bool {
        false
    }

    /// Says this is a safe moment to install the ready host.
    fn install_host(&self) {}

    /// How many host installs have failed in this run.
    fn host_failures(&self) -> u64 {
        0
    }

    /// How many polls in this run refused the published version because it is marked bad.
    fn refused_bad(&self) -> u64 {
        0
    }

    /// Asks for a poll now rather than at the next scheduled one.
    fn check_now(&self) {}
}

impl UpdateSource for vellum_update::Signals {
    fn ready(&self) -> Option<String> {
        vellum_update::Signals::ready(self)
    }

    fn set_playing(&self, playing: bool) {
        vellum_update::Signals::set_playing(self, playing);
    }

    fn fetching(&self) -> bool {
        vellum_update::Signals::fetching(self)
    }

    fn host_ready(&self) -> bool {
        vellum_update::Signals::host_ready(self)
    }

    fn install_host(&self) {
        vellum_update::Signals::install_host(self);
    }

    fn host_failures(&self) -> u64 {
        vellum_update::Signals::host_failures(self)
    }

    fn refused_bad(&self) -> u64 {
        vellum_update::Signals::refused_bad(self)
    }

    fn check_now(&self) {
        vellum_update::Signals::check_now(self);
    }
}

/// What the client was last told about an update on its way.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Told {
    Idle,
    Updating,
}

/// Whether the client was last told that a newer version is ready (`Input::UpdateReady`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ready {
    No,
    Yes,
}

/// Decides when the library may ask the host to swap to a downloaded version.
pub struct SwapWatch {
    source: Box<dyn UpdateSource>,
    /// The commit of the running build; a ready version with this commit is never swapped to.
    running: String,
    /// Path to `current.json`, read only when a ready version is about to be requested so that
    /// commits marked `bad` are skipped.
    current_file: Option<PathBuf>,
    previous_screen: Option<Screen>,
    /// Whether a match has been active or finished since the last return to the start screen.
    seen_game: bool,
    /// Whether a user input arrived since the previous frame.
    saw_input: bool,
    /// Host clock (ns) of the most recent user input, or of the first frame observed.
    last_input: Option<u64>,
    /// Host clock (ns) of the last check performed while safe on the start screen.
    last_check: Option<u64>,
    /// Next host clock at which an idle check is due, or `Wake::Never` when not waiting on Start.
    next_wake: Wake,
    /// Commit queued to be returned once by [`Self::take_request`].
    pending: Option<String>,
    /// Commit already requested, so the same version is never requested twice.
    requested: Option<String>,
    /// Whether `Request::Quit` has been seen or is pending; once set, no swap is ever requested.
    quit: bool,
    /// What the client is to be told about an update on its way, returned by
    /// [`Self::take_inputs`].
    inputs: Vec<Input>,
    /// The updater's count of failed host installs that [`Self::take_host_failures`] has seen.
    host_failures: u64,
    /// The updater's count of refusals of a bad version that [`Self::take_refused_bad`] has seen.
    refused_bad: u64,
    /// What the client was last told by `Input::Updating`.
    told: Told,
    told_ready: Ready,
    /// The running version's release number (its manifest's serial), or zero when unknown.
    pub(super) serial: u64,
    /// A ready commit already looked up in `current.json`, and whether it is listed as `bad`
    /// there, so the file is read once per commit rather than on every frame.
    checked: Option<(String, bool)>,
    /// The watch that swaps in the middle of an engine game, when the host can run the check.
    in_game: Option<InGame>,
}

impl SwapWatch {
    /// Starts watching `source` for a ready version whose commit differs from `running` and is
    /// not listed as `bad` in `current_file`.
    #[must_use]
    pub fn new(
        source: Box<dyn UpdateSource>,
        running: impl Into<String>,
        current_file: Option<PathBuf>,
    ) -> Self {
        Self {
            source,
            running: running.into(),
            current_file,
            previous_screen: None,
            seen_game: false,
            saw_input: false,
            last_input: None,
            last_check: None,
            next_wake: Wake::Never,
            pending: None,
            requested: None,
            quit: false,
            inputs: Vec::new(),
            host_failures: 0,
            refused_bad: 0,
            told: Told::Idle,
            told_ready: Ready::No,
            checked: None,
            serial: 0,
            in_game: None,
        }
    }

    /// The same watch, also swapping in the middle of an engine game through `in_game`.
    #[must_use]
    pub fn with_in_game(mut self, in_game: InGame) -> Self {
        self.in_game = Some(in_game);
        self
    }

    /// The same watch, for a running version whose release number is `serial`.
    #[must_use]
    pub fn with_serial(mut self, serial: u64) -> Self {
        self.serial = serial;
        self
    }

    /// Writes the running version's release number into the handoff to the next library, which
    /// says it updated only when its own number is higher. The host starts the previous version
    /// again with the same handoff when the new one fails to load, and that version must not
    /// say it updated.
    pub fn handoff(&self, handoff: &mut serde_json::Map<String, serde_json::Value>) {
        if self.serial > 0 {
            handoff.insert(HANDOFF_SERIAL.to_owned(), self.serial.into());
        }
    }

    /// Asks the updater to poll now rather than at the next half hour (the console's
    /// `update check`). A version the poll finds is downloaded and swapped to like any other.
    pub fn check_now(&self) {
        self.source.check_now();
    }

    /// Notes every input before the client sees it, resetting the idle timer on user input and
    /// remembering when a match finishes.
    pub fn input(&mut self, input: &Input) {
        if is_user_input(input) {
            self.saw_input = true;
        }
        if let Input::Update(update) = input
            && matches!(update.view.status, Status::Over { .. })
        {
            self.seen_game = true;
        }
    }

    /// Notes a client request; `Request::Quit` permanently suppresses swapping, and
    /// `Request::UpdateNow` queues the swap to the ready version without waiting for a safe
    /// moment on the start screen.
    pub fn request(&mut self, request: &Request) {
        match request {
            Request::Quit | Request::Uninstall => {
                self.quit = true;
                self.pending = None;
                self.next_wake = Wake::Never;
            }
            Request::UpdateNow if !self.quit => {
                if let Some(commit) = self.newer() {
                    self.queue(commit, "update pressed");
                }
            }
            _ => {}
        }
    }

    /// Updates state after a frame at host clock `clock` (ns) and queues `Request::SwapLibrary`
    /// when it is safe and a newer valid version is ready.
    pub fn after(&mut self, client: &Client, clock: u64) {
        if self.quit || client.quit_pending() {
            self.quit = true;
            self.pending = None;
            self.next_wake = Wake::Never;
            return;
        }

        let playing = client.game_in_progress();
        self.source.set_playing(playing);
        if playing {
            self.seen_game = true;
        }

        let had_input = std::mem::take(&mut self.saw_input);
        let last_input = if had_input {
            clock
        } else {
            *self.last_input.get_or_insert(clock)
        };
        self.last_input = Some(last_input);
        self.tell_updating();

        let screen = client.screen();
        let match_ended =
            self.seen_game && self.previous_screen == Some(Screen::Game) && screen == Screen::Start;
        self.previous_screen = Some(screen);

        let safe = screen == Screen::Start && client.ready_for_swap();
        if !safe {
            self.last_check = None;
            self.next_wake = if playing && screen == Screen::Game && !client.sheet_open() {
                self.in_game(client, clock)
            } else {
                Wake::Never
            };
            return;
        }

        if match_ended {
            self.seen_game = false;
        }

        if self.pending.is_some() || self.check_ready() {
            self.next_wake = Wake::Never;
            return;
        }

        let idle_due = last_input.saturating_add(IDLE_INTERVAL_NS);
        let next_due = match self.last_check {
            Some(last) => idle_due.max(last.saturating_add(IDLE_INTERVAL_NS)),
            None => idle_due,
        };
        if match_ended || clock >= next_due {
            self.last_check = Some(clock);
            if self.source.host_ready() {
                self.source.install_host();
            }
            self.next_wake = Wake::At(clock.saturating_add(IDLE_INTERVAL_NS));
        } else {
            self.next_wake = Wake::At(next_due);
        }
    }

    /// Follows the in-game watch at a frame of an engine game at host clock `clock` (ns), queues
    /// the swap it allows, and returns when it next wants a frame.
    fn in_game(&mut self, client: &Client, clock: u64) -> Wake {
        let Some(view) = client.game_view() else {
            return Wake::Never;
        };
        let moment = Moment {
            turn: view.turn.number,
            deciding: matches!(view.status, Status::Deciding { .. }),
        };
        if self.in_game.is_none() {
            return Wake::Never;
        }
        let Some(commit) = self.newer() else {
            return Wake::Never;
        };
        let Some(in_game) = &mut self.in_game else {
            return Wake::Never;
        };
        let (swap, wake) = in_game.step(&commit, moment, clock);
        if let Some(commit) = swap {
            self.queue(commit, "game in progress");
            return Wake::Never;
        }
        wake
    }

    /// Tells the client when an update starts or stops being on its way: the updater is
    /// downloading a newer version, or has one ready that the watch has yet to ask the host to
    /// swap to. This runs before the frame's swap request, so the notice stays up until the host
    /// swaps. A host that cannot load the version marks it bad and keeps this library running,
    /// and the next frame takes the notice away.
    fn tell_updating(&mut self) {
        let told = if self.source.fetching() || self.newer().is_some() {
            Told::Updating
        } else {
            Told::Idle
        };
        if told != self.told {
            self.told = told;
            self.inputs.push(Input::Updating(told == Told::Updating));
        }
        let ready = if self.ready_newer().is_some() {
            Ready::Yes
        } else {
            Ready::No
        };
        if ready != self.told_ready {
            self.told_ready = ready;
            self.inputs.push(Input::UpdateReady(ready == Ready::Yes));
        }
    }

    /// How many host installs have failed since the last call, for the telemetry's
    /// `host_replace_failed`.
    pub fn take_host_failures(&mut self) -> u32 {
        let failures = self.source.host_failures();
        let new = failures.saturating_sub(self.host_failures);
        self.host_failures = failures;
        u32::try_from(new).unwrap_or(u32::MAX)
    }

    /// How many polls have refused the published version as marked bad since the last call, for
    /// the telemetry's `update_refused`.
    pub fn take_refused_bad(&mut self) -> u32 {
        let refused = self.source.refused_bad();
        let new = refused.saturating_sub(self.refused_bad);
        self.refused_bad = refused;
        u32::try_from(new).unwrap_or(u32::MAX)
    }

    /// What the client is to be told about an update on its way, once.
    pub fn take_inputs(&mut self) -> Vec<Input> {
        std::mem::take(&mut self.inputs)
    }

    /// The `Request::SwapLibrary` queued for the host, once.
    pub fn take_request(&mut self) -> Option<Request> {
        if self.quit {
            self.pending = None;
            return None;
        }
        self.pending.take().map(Request::SwapLibrary)
    }

    /// When the watch next needs a frame so an idle check can run.
    #[must_use]
    pub fn wake(&self) -> Wake {
        self.next_wake
    }

    /// Checks whether `source` reports a newer commit (`newer`), queueing it if so.
    fn check_ready(&mut self) -> bool {
        let Some(commit) = self.newer() else {
            return false;
        };
        self.queue(commit, "start screen");
        true
    }

    /// Queues the swap to `commit` and logs it with `why`, the moment that allowed it: the first
    /// safe frame on the start screen. With the updater's own lines, the log then shows how long
    /// a ready version waited for its swap.
    fn queue(&mut self, commit: String, why: &str) {
        vellum_session::journal::info(
            "update",
            "swap requested",
            serde_json::json!({ "from": self.running, "to": commit, "why": why }),
        );
        self.requested = Some(commit.clone());
        self.pending = Some(commit);
    }

    /// The commit `source` reports ready, unless it is the running one, already requested or
    /// marked `bad`.
    fn newer(&mut self) -> Option<String> {
        let commit = self.ready_newer()?;
        (self.requested.as_deref() != Some(commit.as_str())).then_some(commit)
    }

    /// The commit `source` reports ready, unless it is the running one or marked `bad`.
    fn ready_newer(&mut self) -> Option<String> {
        let commit = self.source.ready()?;
        if commit == self.running {
            return None;
        }
        let bad = match &self.checked {
            Some((checked, bad)) if *checked == commit => *bad,
            _ => {
                let bad = self.is_bad(&commit);
                self.checked = Some((commit.clone(), bad));
                bad
            }
        };
        (!bad).then_some(commit)
    }

    /// Whether `commit` is listed in `bad` in `current.json`.
    fn is_bad(&self, commit: &str) -> bool {
        let Some(path) = &self.current_file else {
            return false;
        };
        vellum_update::Current::read(path)
            .ok()
            .flatten()
            .is_some_and(|current| current.is_bad(commit))
    }
}

/// The release number to say the app updated to, when the running version's is `serial` and the
/// host started it with `handoff`. A handoff comes only from another version of the library, when
/// the host swapped to this one or, after a newer one failed, back to it, so the app updated when
/// this version is newer than the one that wrote the handoff ([`HANDOFF_SERIAL`]). A library from
/// before handoffs held a release number wrote none.
#[must_use]
pub fn updated_to(serial: u64, handoff: &serde_json::Value) -> Option<u64> {
    let handed = handoff
        .get(HANDOFF_SERIAL)
        .and_then(serde_json::Value::as_u64);
    (serial > 0 && handoff.is_object() && handed.is_none_or(|handed| serial > handed))
        .then_some(serial)
}

/// Whether `input` is a user interaction that resets the start screen's idle timer.
fn is_user_input(input: &Input) -> bool {
    matches!(
        input,
        Input::Device(
            DeviceInput::Pointer(_)
                | DeviceInput::Key(_)
                | DeviceInput::Nav(_)
                | DeviceInput::Pad(_)
                | DeviceInput::Text(_)
                | DeviceInput::Paste(_)
        )
    )
}
