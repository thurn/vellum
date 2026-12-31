//! Every action on the Start screen, pressed in a client built the way the installed app builds
//! it. Host game, Join and Rejoin were once refused in the shipped `Vellum.app` while every test
//! passed, because the multiplayer tests built their own `Live` and the tests that did start the
//! library's client never pressed those buttons.
//!
//! This test starts the client as `vellum_client_new` does, but with the installed modes, in
//! `VELLUM_MODE_COMPUTER`, as the desktop host does, so its session is built by `app/feeds.rs`.
//! Only the network differs:
//! `connect_this_thread_with` gives it endpoints in memory in place of iroh. It then walks the
//! Start screen and every page and sheet a press opens from it, pressing each element the frame
//! says a player can press (`kit_probe::agent::pressable`). The list comes from the frame, so a
//! button added later is pressed without editing this test. A press that leaves the Start
//! screen, such as one that starts a game, is checked but not walked further. Rejoin and Resume
//! are offered only after this app joined or hosted a game, so a new data folder shows neither.
//!
//! After each press the test fails if the session refused a command ("the session refused a
//! command" in the journal, from `app/failures.rs`) or if a failure notice is shown.

use std::collections::{BTreeMap, HashSet};
use std::ffi::{CString, c_void};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use super::ffi::{key_value, press as press_key};
use app_screens::failure::NOTICE;
use app_screens::screens::Screen;
use glam::Vec2;
use kit_frame::frame::{Role, StateBits};
use kit_probe::agent::{press_point, pressable};
use kit_ui::input::KeyCode;
use vellum_client::ffi::{
    VELLUM_BUTTON_PRIMARY, VELLUM_MODE_COMPUTER, VELLUM_PHASE_DOWN, VELLUM_PHASE_UP,
    VELLUM_PHASE_WHEEL, VELLUM_POINTER_MOUSE, VellumClient, VellumConfig, VellumPointer,
    VellumRequest, awaiting_reply, last_frame, screen, shows, start_from_config,
    vellum_client_close, vellum_client_frame, vellum_client_next_request, vellum_client_offscreen,
    vellum_client_pointer,
};
use vellum_client::multiplayer::connect::connect_this_thread_with;
use vellum_client::multiplayer::{Attempt, Endpoint, Guest, connect};
use vellum_client::session::Live;
use vellum_link::{Invite, Link, LinkError};
use vellum_session::journal;

/// Presses the walk skips, by the title of their page (empty for any page) and the name the
/// frame gives them.
const SKIPPED: [(&str, &str); 2] = [
    // Asks the host to quit the app, which would end the walk.
    ("", "Quit Game"),
    // Starts a four-player game whose three AI seats search their first decisions on the
    // session thread. That takes minutes in a test build, and closing the app waits for it.
    // The other formats' Start buttons, and Host game's, are pressed.
    ("Commander", "Start"),
];

/// Buttons the walk must reach, so that a walk broken by a change in navigation fails rather
/// than passing with nothing pressed.
const MUST_PRESS: [&str; 6] = [
    "Single Player",
    "Multiplayer",
    "Host game",
    "Add seat",
    "Join game",
    "Settings",
];

/// The window the app draws in, in points: the desktop window's default size.
const WIDTH: u32 = 1600;
const HEIGHT: u32 = 900;

/// The clock moves a second each frame, so that every animation a press starts has ended by
/// the next frame.
const SECOND: u64 = 1_000_000_000;

/// How long the test waits for the session's reply to a press. Only a hang reaches it.
const HANG: Duration = Duration::from_secs(120);

/// How long the test waits for the Start screen when it starts the app. Only a hang reaches it.
const START_LIMIT: Duration = Duration::from_secs(120);

/// The message `app/failures.rs` journals for a command the session refused.
const REFUSED: &str = "the session refused a command";

/// The name of a menu card's header, which holds the page's title (`amethyst::Card::header`).
const HEADER: &str = "menu header";

/// How far the walk turns the wheel to scroll a page, in points: less than a page, so that no
/// row is skipped.
const SCROLL: f32 = 300.0;

/// One thing a player can press, as the frame names it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Target {
    role: String,
    name: String,
}

impl Target {
    /// Not an element: the wheel turned down over the middle of the window, which scrolls the
    /// page there to show what lies below it.
    fn scroll() -> Self {
        Self {
            role: "Wheel".to_owned(),
            name: "scroll down".to_owned(),
        }
    }
}

/// What the app shows: its screen, the title of its page and everything on it a player can
/// press.
#[derive(Clone, Debug, PartialEq, Eq)]
struct View {
    /// The screen, as `Screen`'s `Debug` names it.
    screen: String,
    /// The title of the page or sheet on top, as its menu header shows it, or empty.
    title: String,
    targets: Vec<Target>,
}

impl View {
    fn on_start(&self) -> bool {
        self.screen == format!("{:?}", Some(Screen::Start))
    }
}

/// The wake callback: it sends on the channel its context points to.
#[allow(unsafe_code)]
unsafe extern "C" fn woken(context: *mut c_void, _generation: u64) {
    // SAFETY: the context is the test's sender, alive until the app is closed.
    let sender = unsafe { &*context.cast::<Sender<()>>() };
    let _ = sender.send(());
}

/// The installed app, started through the C functions on a data folder of its own.
struct App {
    handle: *mut VellumClient,
    clock: u64,
    woke: Receiver<()>,
    /// The wake callback's context points here, so it stays boxed until the app is closed.
    _sender: Box<Sender<()>>,
    _data: tempfile::TempDir,
}

impl App {
    /// Starts the app on a new, empty data folder and waits for the Start screen.
    #[allow(unsafe_code)]
    fn start() -> Self {
        let data = tempfile::tempdir().expect("a data folder");
        let path = CString::new(data.path().to_str().expect("UTF-8 path")).expect("no NUL");
        let (sender, woke) = channel();
        let sender = Box::new(sender);
        let config = VellumConfig {
            size: u32::try_from(size_of::<VellumConfig>()).expect("the config is small"),
            fixture: std::ptr::null(),
            data_dir: path.as_ptr(),
            stand_in: std::ptr::null(),
            stand_in_deck: std::ptr::null(),
            stand_in_opponent: std::ptr::null(),
            stand_in_seed: 0,
            display_hz: 60.0,
            wake: Some(woken),
            context: std::ptr::from_ref(sender.as_ref()).cast_mut().cast(),
            mode: VELLUM_MODE_COMPUTER,
            version_dir: std::ptr::null(),
            handoff: std::ptr::null(),
            handoff_len: 0,
            wake_generation: 0,
            channel: std::ptr::null(),
            host_commit: std::ptr::null(),
            host_interface: 0,
            launch_wait_ms: 0,
            host_ms: 0,
            recovery_reason: std::ptr::null(),
            device_model: std::ptr::null(),
            memory_bytes: 0,
            native_text_entry: 0,
        };
        vellum_client::ffi::disable_updater_for_test();
        // SAFETY: the config's strings live for the call, and the wake context is boxed and
        // outlives the app, which `Drop` closes.
        let app = unsafe {
            start_from_config(
                crate::installed_modes::modes(),
                &raw const config,
                std::ptr::null(),
                false,
                false,
                None,
            )
        };
        assert!(!app.is_null(), "the installed app starts");
        let mut started = Self {
            handle: app,
            clock: SECOND,
            woke,
            _sender: sender,
            _data: data,
        };
        // SAFETY: `app` came from `start_from_config` and is used on this thread only.
        unsafe { vellum_client_offscreen(app, WIDTH, HEIGHT) };
        // The Start screen opens when the session thread's list of agents arrives, which wakes
        // the host.
        let deadline = Instant::now() + START_LIMIT;
        loop {
            started.frame();
            let view = started.view();
            if view.on_start() && !view.targets.is_empty() {
                break;
            }
            assert!(Instant::now() < deadline, "the Start screen never opened");
            let _ = started.woke.recv_timeout(Duration::from_millis(50));
        }
        started.settle("opening Start");
        started
    }

    /// Draws a frame and takes every request the app made, as a host does after each frame.
    /// The test carries out none of them: a link to open or a request to paste does nothing.
    #[allow(unsafe_code)]
    fn frame(&mut self) {
        let mut request = VellumRequest {
            kind: 0,
            haptic: 0,
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
            text: std::ptr::null(),
        };
        // SAFETY: the app is open and used on this thread only, and `request` is writable.
        unsafe {
            vellum_client_frame(self.handle, self.clock);
            while vellum_client_next_request(self.handle, &raw mut request) {}
        }
        self.clock += SECOND;
    }

    /// Draws frames until no command the client sent awaits its reply, and the reply has been
    /// drawn: two frames in a row after which nothing awaits one. Every command gets exactly one
    /// reply, so this does not depend on how long the session takes.
    #[allow(unsafe_code)]
    fn settle(&mut self, after: &str) {
        let deadline = Instant::now() + HANG;
        let mut quiet = 0;
        while quiet < 2 {
            self.frame();
            // SAFETY: the app is open and used on this thread only.
            if unsafe { awaiting_reply(self.handle) } {
                quiet = 0;
                assert!(
                    Instant::now() < deadline,
                    "the session never replied after {after}"
                );
                let _ = self.woke.recv_timeout(Duration::from_millis(10));
            } else {
                quiet += 1;
            }
        }
    }

    /// The screen and everything a player can press on it, with where a press lands.
    #[allow(unsafe_code)]
    fn pressable(&self) -> (Option<Screen>, String, BTreeMap<Target, Vec2>) {
        // SAFETY: the app is open and used on this thread only.
        let (screen, frame) = unsafe { (screen(self.handle), last_frame(self.handle)) };
        let frame = frame.expect("the app has not failed");
        // The title is the text in the last-drawn menu header (`amethyst::Card::header`): a
        // sheet's, over the page behind it.
        let header =
            (frame.resolved.iter()).rposition(|element| frame.name(element.name) == HEADER);
        let title = header
            .and_then(|header| {
                (frame.resolved.iter())
                    .find(|element| element.role == Role::Text && element.parent as usize == header)
            })
            .map_or_default(|element| frame.name(element.name).to_owned());
        let mut targets = BTreeMap::new();
        for index in pressable(&frame) {
            let element = &frame.resolved[index as usize];
            let name = frame.name(element.name);
            if name.is_empty() {
                continue;
            }
            // Something else covers it, such as the Start screen behind a sheet.
            let Some(mut at) = press_point(&frame, index) else {
                continue;
            };
            // A slider is pressed at its lowest end. The AI effort slider then sets the least
            // search, so that a game the walk starts never keeps the session thread busy for
            // long, which closing the app would wait for.
            if element.role == Role::Slider {
                let left =
                    (element.corners.iter()).fold(f32::MAX, |left, corner| left.min(corner.x));
                at.x = left + 1.0;
            }
            let target = Target {
                role: format!("{:?}", element.role),
                name: name.to_owned(),
            };
            targets.entry(target).or_insert(at);
        }
        (screen, title, targets)
    }

    fn view(&self) -> View {
        let (screen, title, targets) = self.pressable();
        View {
            screen: format!("{screen:?}"),
            title,
            targets: targets.into_keys().collect(),
        }
    }

    /// Presses `target` with the mouse where the frame draws it, and waits for what follows.
    #[allow(unsafe_code)]
    fn press(&mut self, target: &Target) {
        if *target == Target::scroll() {
            let middle = Vec2::new(WIDTH as f32 / 2.0, HEIGHT as f32 / 2.0);
            self.pointer(VELLUM_PHASE_WHEEL, middle, -SCROLL);
            self.settle(&target.name);
            return;
        }
        if target.name == "Start" {
            self.prepare_game();
        }
        self.click(target);
    }

    fn click(&mut self, target: &Target) {
        let (_, _, targets) = self.pressable();
        let Some(&at) = targets.get(target) else {
            panic!("{target:?} is not on the page; it has {:?}", targets.keys());
        };
        self.pointer(VELLUM_PHASE_DOWN, at, 0.0);
        self.pointer(VELLUM_PHASE_UP, at, 0.0);
        self.settle(&target.name);
    }

    /// Returning to a deck page can restart the app and restore the default settings.
    /// Set the lowest effort and turn off Fair deal just before Start, so the session
    /// does not play out games to judge the deal while the walk waits for its reply.
    fn prepare_game(&mut self) {
        let targets = self.view().targets;
        if let Some(effort) = targets
            .iter()
            .find(|t| t.name == "AI effort" && t.role == "Slider")
        {
            self.click(effort);
        }
        if self.fair_deal_enabled() {
            let fair = targets
                .iter()
                .find(|t| t.name == "Fair deal" && t.role == "Toggle");
            self.click(fair.expect("the Fair deal toggle is reachable"));
            assert!(!self.fair_deal_enabled(), "Fair deal is still on");
        }
    }

    #[allow(unsafe_code)]
    fn fair_deal_enabled(&self) -> bool {
        // SAFETY: the app is open and used on this thread only.
        let frame = unsafe { last_frame(self.handle) }.expect("the app has not failed");
        frame.resolved.iter().any(|element| {
            element.role == Role::Toggle
                && frame.name(element.name) == "Fair deal"
                && element.state.has(StateBits::SELECTED)
        })
    }

    /// Whether `target` can be pressed on the page the app shows. The wheel always can.
    fn offers(&self, target: &Target) -> bool {
        *target == Target::scroll() || self.view().targets.contains(target)
    }

    /// A mouse event at `at` with the primary button, turning the wheel by `wheel_y` points.
    #[allow(unsafe_code)]
    fn pointer(&mut self, phase: u32, at: Vec2, wheel_y: f32) {
        let event = VellumPointer {
            id: 0,
            kind: VELLUM_POINTER_MOUSE,
            phase,
            x: at.x,
            y: at.y,
            button: VELLUM_BUTTON_PRIMARY,
            wheel_x: 0.0,
            wheel_y,
            modifiers: 0,
        };
        // SAFETY: the app is open and used on this thread only.
        unsafe { vellum_client_pointer(self.handle, event) };
    }

    /// Presses Escape, which goes back a page, and waits for what follows.
    #[allow(unsafe_code)]
    fn back(&mut self) {
        // SAFETY: the app is open and used on this thread only.
        unsafe { press_key(self.handle, key_value(KeyCode::Escape)) };
        self.settle("Escape");
    }

    /// Whether a failure notice is shown.
    #[allow(unsafe_code)]
    fn shows_notice(&self) -> bool {
        // SAFETY: the app is open and used on this thread only.
        unsafe { shows(self.handle, NOTICE) }
    }
}

impl App {
    /// Closes the app and starts a new one on a new data folder. The old one closes first: two
    /// installed apps never run in one process.
    fn restart(&mut self) {
        self.close();
        *self = Self::start();
    }

    #[allow(unsafe_code)]
    fn close(&mut self) {
        if !self.handle.is_null() {
            // SAFETY: the app came from `start_from_config`, and is closed once.
            unsafe { vellum_client_close(self.handle) };
            self.handle = std::ptr::null_mut();
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.close();
    }
}

/// The walk over the Start screen's pages: the app, the presses that led from the Start screen
/// to the page it shows, and what has been walked and pressed so far.
struct Walk {
    app: App,
    /// Each page on the way to the current one, and the press that left it.
    path: Vec<(View, Target)>,
    /// Each action pressed or tried, with the title of its page.
    done: HashSet<(String, Target)>,
    /// Every press made, as `Start > page > press` lines, for the failure messages.
    pressed: Vec<String>,
    /// The presses a new app could not reach again, as `pressed` names them.
    unreached: Vec<String>,
    /// Where this walk's journal records start: older ones belong to earlier tests.
    since: u64,
}

impl Walk {
    /// Presses each action of the page the app shows that has not been pressed on a page of
    /// the same title, and walks every page a press opens that has such an action left. An
    /// action is pressed once per page, not once per state of the page: a setting that shows
    /// another row or a list scrolled further gives the page new targets, and walking each such
    /// state again would press the same buttons hundreds of times.
    fn walk(&mut self) {
        let here = self.app.view();
        if !here.on_start() {
            return;
        }
        // Try the page's toggles and sliders before its buttons.
        // Last, the wheel, so that what a page shows below its first view is walked too.
        let mut order = here.targets.clone();
        order.sort_by_key(|target| !matches!(target.role.as_str(), "Toggle" | "Slider"));
        order.push(Target::scroll());
        for target in order {
            let scroll = target == Target::scroll();
            if skipped(&here.title, &target)
                || (!scroll && !self.done.insert((here.title.clone(), target.clone())))
            {
                continue;
            }
            let line = format!("{} > {}", self.trail(), target.name);
            if !self.return_to(&here, &target) {
                self.unreached.push(line);
                continue;
            }
            self.app.press(&target);
            self.check(&line);
            self.pressed.push(line);
            // A press that went back to a page on the path, such as close, leaves that page's
            // actions to its own turn of this loop.
            let now = self.app.view();
            let back = now.title != here.title
                && (self.path.iter()).any(|(page, _)| page.title == now.title);
            if now != here && !back && self.has_new(&now) {
                self.path.push((here.clone(), target));
                self.walk();
                self.path.pop();
            }
        }
    }

    /// Whether `view` is on the Start screen and has an action not yet pressed on its page.
    fn has_new(&self, view: &View) -> bool {
        view.on_start()
            && (view.targets.iter()).any(|target| {
                !skipped(&view.title, target)
                    && !self.done.contains(&(view.title.clone(), target.clone()))
            })
    }

    /// The presses that lead to the current page, for messages.
    fn trail(&self) -> String {
        let mut trail = String::from("Start");
        for (_, target) in &self.path {
            trail.push_str(" > ");
            trail.push_str(&target.name);
        }
        trail
    }

    /// Fails if the session refused a command since the walk began, or a notice is shown.
    fn check(&self, after: &str) {
        let thread = std::thread::current().name().map(str::to_owned);
        let refused: Vec<_> = journal::recent(journal::CAPACITY)
            .into_iter()
            .filter(|record| {
                record.uptime_ms >= self.since
                    && record.thread == thread
                    && record.message == REFUSED
            })
            .collect();
        if let Some(record) = refused.first() {
            panic!(
                "the session refused a command after {after}: {}",
                record.data
            );
        }
        assert!(
            !self.app.shows_notice(),
            "a failure notice is shown after {after}"
        );
    }

    /// Brings the app back to the page `here` at the end of the current path, to press `next`
    /// on it: back a page at a time, then along the path from the first page on it the app
    /// reaches. When neither gets there, as after a press that changes what its pages show, or
    /// when a press left the Start screen (a game started, whose Start screen behind it is not a
    /// fresh one), it starts a new app and presses the whole path again. The path holds only
    /// the presses that opened a page, not choices such as a seat count, so the new app's page
    /// may differ from `here`: it is enough that it has `next`. False when it does not.
    fn return_to(&mut self, here: &View, next: &Target) -> bool {
        for _ in 0..4 {
            let now = self.app.view();
            if &now == here {
                return true;
            }
            if !now.on_start() {
                break;
            }
            if let Some(from) = self.path.iter().position(|(page, _)| *page == now)
                && self.replay(from)
                && &self.app.view() == here
            {
                return true;
            }
            self.app.back();
        }
        self.app.restart();
        self.replay(0) && self.app.offers(next)
    }

    /// Presses the path's presses from the `from`th on. False when one of them is not on the
    /// page the app shows.
    fn replay(&mut self, from: usize) -> bool {
        let presses: Vec<Target> = (self.path[from..].iter())
            .map(|(_, target)| target.clone())
            .collect();
        for target in presses {
            if !self.app.offers(&target) {
                return false;
            }
            self.app.press(&target);
            self.check(&format!("{} (again)", self.trail()));
        }
        true
    }
}

/// Whether the walk skips `target` on the page titled `title` (`SKIPPED`).
fn skipped(title: &str, target: &Target) -> bool {
    (SKIPPED.iter()).any(|&(page, name)| (page.is_empty() || page == title) && name == target.name)
}

/// Connects each app this thread starts to endpoints in memory: a hosted room's endpoint that
/// no guest reaches, and a guest whose dial finds no host. Nothing reaches the network.
fn connect_in_memory() {
    connect_this_thread_with(Arc::new(|live: Live, data: Option<PathBuf>| {
        connect(
            live,
            data,
            |_: &Path| -> Result<Endpoint, LinkError> {
                let closed = Arc::new(AtomicBool::new(false));
                let shut = Arc::clone(&closed);
                let accept = move || -> Result<Box<dyn Link>, LinkError> {
                    while !shut.load(Ordering::SeqCst) {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Err(LinkError::Closed)
                };
                Ok(Endpoint {
                    invite: Invite {
                        relay: 0,
                        key: [7; 32],
                    },
                    accept: Box::new(accept),
                    close: Box::new(move || closed.store(true, Ordering::SeqCst)),
                    online: Box::new(|| true),
                })
            },
            |data| {
                let dial = |_: &Invite, _: &Attempt| -> Result<Box<dyn Link>, LinkError> {
                    Err(LinkError::Closed)
                };
                Guest::new(String::new(), data, Box::new(dial))
            },
            |_, _| Err(LinkError::Closed),
        )
    }));
}

#[test]
fn every_start_screen_action_works_in_the_installed_app() {
    // Each restart replaces the process-wide hook that reports failed saves to the live app.
    let _hook = super::write_failures::hook_lock();
    connect_in_memory();
    let since = journal::recent(1)
        .last()
        .map_or(0, |record| record.uptime_ms + 1);
    let mut walk = Walk {
        app: App::start(),
        path: Vec::new(),
        done: HashSet::new(),
        pressed: Vec::new(),
        unreached: Vec::new(),
        since,
    };
    walk.walk();
    for name in MUST_PRESS {
        assert!(
            (walk.pressed.iter()).any(|line| line.ends_with(&format!("> {name}"))),
            "the walk never pressed {name}; it pressed:\n{}\nand could not reach again:\n{}",
            walk.pressed.join("\n"),
            walk.unreached.join("\n")
        );
    }
}
