//! The hidden offscreen mode the check families use: the client draws into an offscreen
//! target with no window, for a set time, and the host then closes it and exits.

use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use vellum_update::Layout;

use crate::client::{Client, Libraries, Start};
use crate::ffi::Api;
use crate::frames::{self, Clock, plan};
use crate::library::Validator;
use crate::requests::{Clipboard, Outcome, carry_out};
use crate::swap::{Kind, Swapper, Version, live::Live};
use crate::wake::WakeCell;

/// The offscreen target's size in pixels, the window's default size at one pixel a point.
const SIZE: (u32, u32) = (1600, 900);
/// The rate frames are asked for, which no display paces.
const HZ: f32 = 60.0;

/// How long to run, and the swap to make on the way.
pub struct Plan {
    pub seed: Option<crate::library::SeedAnchor>,
    pub channel: Option<String>,
    pub for_ms: u64,
    /// On macOS, attach a standalone `CAMetalLayer` with no window instead of offscreen.
    pub layer: bool,
    /// The commit to swap to after frame `after_frames`.
    pub swap_to: Option<String>,
    pub after_frames: u64,
    /// The handoff the first client starts with, so that its start screen's form holds values
    /// that differ from every default (`test-hooks` builds only).
    #[cfg(feature = "test-hooks")]
    pub first_handoff: Option<String>,
    /// The commits to swap to in turn, each asked for when the previous swap has finished.
    #[cfg(feature = "test-hooks")]
    pub swap_chain: Vec<String>,
    /// Print resident bytes after the first and the last swap of `swap_chain`.
    #[cfg(feature = "test-hooks")]
    pub measure_memory: bool,
    /// Swap only once the first client's music plays, and run on until the next client's music
    /// plays, so that the check can measure the silence between them.
    #[cfg(feature = "test-hooks")]
    pub after_music: bool,
    /// Let startup calibration save its result before requesting the swap.
    #[cfg(feature = "test-hooks")]
    pub after_settings_save: bool,
    /// Recovery reason to pass on initial client startup, if any.
    pub recovery_reason: Option<String>,
    #[cfg(feature = "test-hooks")]
    pub fault: Option<Fault>,
}

/// The single failure to provoke in a recovery smoke test.
#[cfg(feature = "test-hooks")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    PanicAfter(u64),
    HangFrame,
}

/// Either an offscreen target or, on macOS under `test-hooks`, a standalone `CAMetalLayer`.
enum Target {
    Offscreen,
    #[cfg(all(target_os = "macos", feature = "test-hooks"))]
    Layer(crate::macos::HeadlessLayer),
}

impl Target {
    #[cfg_attr(
        all(target_os = "macos", feature = "test-hooks"),
        expect(
            clippy::unnecessary_wraps,
            reason = "non-macOS and release builds return Err for --layer"
        )
    )]
    fn new(layer: bool) -> Result<Target, String> {
        if !layer {
            return Ok(Target::Offscreen);
        }
        #[cfg(all(target_os = "macos", feature = "test-hooks"))]
        {
            Ok(Target::Layer(crate::macos::HeadlessLayer::new(
                SIZE.0, SIZE.1,
            )))
        }
        #[cfg(not(all(target_os = "macos", feature = "test-hooks")))]
        {
            Err("--layer is only supported on macOS test-hooks builds".into())
        }
    }

    fn attach(&self, client: &mut Client) -> Result<(), String> {
        match self {
            Target::Offscreen => client.offscreen(SIZE.0, SIZE.1),
            #[cfg(all(target_os = "macos", feature = "test-hooks"))]
            Target::Layer(layer) => layer.attach(client, SIZE),
        }
    }
}

/// A wake callback for the client that sets the flag in `woken` and signals the host loop.
fn wake_cell(woken: &Arc<(Mutex<bool>, Condvar)>) -> &'static WakeCell {
    let woken = Arc::clone(woken);
    WakeCell::leak(move || {
        let (flag, signal) = &*woken;
        if let Ok(mut flag) = flag.lock() {
            *flag = true;
            signal.notify_one();
        }
    })
}

/// Runs the plan and ends cleanly, giving the commit still on trial at the end, if any, for
/// `main` to pass to [`crate::guard::clean_exit`], as the window does when it closes.
pub fn run(
    api: &Api,
    validator: &Validator,
    data_dir: &Path,
    version: Version,
    fixture: Option<&str>,
    mut run: Plan,
) -> Result<Option<String>, String> {
    // Declared before `client` so that `client` always drops while any layer is still alive.
    let target = Target::new(run.layer)?;
    let woken = Arc::new((Mutex::new(false), Condvar::new()));
    let cell = wake_cell(&woken);
    #[cfg(feature = "test-hooks")]
    let mut hooks = TestHooks::new(&run, data_dir)?;
    let mut client = start_offscreen_client(api, data_dir, &version, fixture, &run, cell, &target)?;
    let mut live = Live::new(Swapper::new(Layout::running(data_dir), version, run.seed));
    #[cfg(feature = "test-hooks")]
    live.probe
        .enable(run.first_handoff.is_some() && run.swap_to.is_some());
    let mut libraries = Libraries {
        windowed: false,
        validator,
        data_dir,
        fixture,
        display_hz: HZ,
        wake: cell,
        channel: run.channel.as_deref(),
        attach: |client: &mut Client| target.attach(client),
    };
    let clock = Clock::start();
    let end = Instant::now() + Duration::from_millis(run.for_ms);
    let mut clipboard = Clipboard::default();
    let mut frames = 0_u64;
    let tick = Duration::from_secs_f64(1.0 / f64::from(HZ));
    // `--for` bounds how long the host idles, not the swap: on a loaded machine the first
    // library can use the whole budget before frame `--after-frames`, and the run then ended
    // before the second library drew anything. So a swap that is asked for, or whose new version
    // has not drawn its first frame, keeps the run going. A swap that fails ends its trial, and
    // a version that never draws is ended by the caller's timeout.
    let mut waiting = true;
    #[cfg(feature = "test-hooks")]
    let after_music = run.after_music;
    #[cfg(not(feature = "test-hooks"))]
    let after_music = false;
    #[cfg(feature = "test-hooks")]
    let mut chain =
        crate::chain::Chain::new(std::mem::take(&mut run.swap_chain), run.measure_memory);
    while waiting || Instant::now() < end {
        let now = clock.now();
        #[cfg(feature = "test-hooks")]
        hooks.before_frame(frames, &mut client)?;
        #[cfg(feature = "test-hooks")]
        live.probe.before_frame(&mut client);
        let (wake, drawn) = client.frame(now, false);
        frames += 1;
        #[cfg(feature = "test-hooks")]
        hooks.after_frame(drawn, &mut client);
        let drawn_at = drawn.then(|| clock.now());
        live.after_frame(&mut libraries, &mut client, drawn_at)?;
        let swap_ready = run.swap_to.is_some()
            && frames >= run.after_frames
            && music_ready(after_music, &mut client);
        #[cfg(feature = "test-hooks")]
        let swap_ready = swap_ready && hooks.settings_saved();
        let mut asked = run.swap_to.take_if(|_| swap_ready).map(Kind::Swap);
        #[cfg(feature = "test-hooks")]
        if asked.is_none() && !live.busy() && frames >= run.after_frames {
            asked = chain.poll(&live.swapper, &mut client)?;
        }
        if asked.is_none() {
            match drain_requests(&mut client, &mut clipboard) {
                Step::Continue(next) => asked = next,
                Step::Quit => return Ok(live.swapper.trial_commit().map(str::to_owned)),
            }
        }
        #[cfg(feature = "test-hooks")]
        let is_recovery = TestHooks::before_request(asked.as_ref(), data_dir);
        live.between(&mut libraries, &mut client, asked, now, SIZE, 1.0)?;
        live.present(&mut libraries, &mut client, clock, false)?;
        #[cfg(feature = "test-hooks")]
        hooks.after_reload(is_recovery);
        if client.failed() {
            return Err("the library failed; its error log says why".into());
        }
        #[cfg(feature = "test-hooks")]
        let chaining = chain.busy();
        #[cfg(not(feature = "test-hooks"))]
        let chaining = false;
        waiting = run.swap_to.is_some()
            || live.busy()
            || live.swapper.awaiting_first_frame()
            || !music_ready(after_music, &mut client)
            || chaining;
        #[cfg(feature = "test-hooks")]
        {
            waiting |= hooks.waiting();
        }
        let until = next_sleep_until(
            wake,
            now,
            &clock,
            end,
            tick,
            live.ticking() || run.swap_to.is_some() || chaining,
        );
        sleep_until(&woken, if waiting { until } else { until.min(end) })?;
    }
    #[cfg(feature = "test-hooks")]
    print_final_state(&mut client);
    drop(client);
    println!("offscreen: {frames} frames in {} ms", run.for_ms);
    Ok(live.swapper.trial_commit().map(str::to_owned))
}

fn start_offscreen_client(
    api: &Api,
    data_dir: &Path,
    version: &Version,
    fixture: Option<&str>,
    run: &Plan,
    wake: &'static WakeCell,
    target: &Target,
) -> Result<Client, String> {
    let mut client = Client::start(
        api,
        &Start {
            windowed: false,
            data_dir,
            version_dir: version.located.version_dir.as_deref(),
            fixture,
            display_hz: HZ,
            wake,
            handoff: first_handoff(run),
            channel: run.channel.as_deref(),
            recovery_reason: run.recovery_reason.as_deref(),
        },
    )?;
    target.attach(&mut client)?;
    Ok(client)
}

fn next_sleep_until(
    wake: crate::ffi::VellumWake,
    now: u64,
    clock: &Clock,
    end: Instant,
    tick: Duration,
    polling: bool,
) -> Instant {
    match plan(wake, now, HZ) {
        _ if polling => Instant::now() + tick,
        frames::Plan::Run => Instant::now() + tick,
        frames::Plan::Pause => end,
        frames::Plan::PauseUntil(at) => clock.instant(at),
    }
}

enum Step {
    Continue(Option<Kind>),
    Quit,
}

fn drain_requests(client: &mut Client, clipboard: &mut Clipboard) -> Step {
    let mut asked = None;
    while asked.is_none()
        && let Some(request) = client.next_request()
    {
        match carry_out(None, clipboard, request) {
            Outcome::Done | Outcome::UseVersion(_) => {}
            Outcome::Paste(text) => client.paste(&text),
            Outcome::Quit | Outcome::Uninstall => return Step::Quit,
            Outcome::Swap(commit) => asked = Some(Kind::Swap(commit)),
            Outcome::Reload(reason) => asked = Some(Kind::Reload(reason)),
        }
    }
    Step::Continue(asked)
}

#[cfg(feature = "test-hooks")]
struct TestHooks {
    fault: Option<Fault>,
    check_recovery_frame: bool,
    settings_path: std::path::PathBuf,
    initial_settings: Option<Vec<u8>>,
}

#[cfg(feature = "test-hooks")]
impl TestHooks {
    fn new(run: &Plan, data_dir: &Path) -> Result<Self, String> {
        let settings_path = data_dir.join("settings.json");
        let initial_settings = run
            .after_settings_save
            .then(|| std::fs::read(&settings_path))
            .transpose()
            .map_err(|error| format!("reading settings before offscreen startup: {error}"))?;
        Ok(Self {
            fault: run.fault,
            check_recovery_frame: run.recovery_reason.is_some(),
            settings_path,
            initial_settings,
        })
    }

    fn settings_saved(&self) -> bool {
        self.initial_settings.as_ref().is_none_or(|initial| {
            std::fs::read(&self.settings_path).is_ok_and(|saved| saved != *initial)
        })
    }

    fn before_frame(&mut self, frames: u64, client: &mut Client) -> Result<(), String> {
        match self.fault {
            Some(Fault::HangFrame) => client.hang_next_frame()?,
            Some(Fault::PanicAfter(at)) if frames >= at => client.panic_on_next_call()?,
            _ => return Ok(()),
        }
        self.fault = None;
        Ok(())
    }

    fn after_frame(&mut self, drawn: bool, client: &mut Client) {
        if self.check_recovery_frame && drawn {
            self.check_recovery_frame = false;
            if let Some(open) = client.console_open() {
                println!("test-hook: console-open-on-first-frame {open}");
            }
        }
    }

    fn before_request(kind: Option<&Kind>, data_dir: &Path) -> bool {
        if matches!(kind, Some(Kind::Swap(_))) {
            before_swap(data_dir);
        }
        matches!(
            kind,
            Some(Kind::Reload(Some(reason))) if reason == vellum_update::RELOAD_REASON_RECOVERY
        )
    }

    fn after_reload(&mut self, is_recovery: bool) {
        if is_recovery {
            println!("test-hook: reloaded-recovery");
            self.check_recovery_frame = true;
        }
    }

    fn waiting(&self) -> bool {
        self.fault.is_some() || self.check_recovery_frame
    }
}

/// Whether the client's music plays, when `after_music` (`--after-music`) asks to wait for it:
/// its handoff then says where the music is.
fn music_ready(after_music: bool, client: &mut Client) -> bool {
    !after_music
        || client.handoff().is_some_and(|bytes| {
            serde_json::from_slice::<serde_json::Value>(&bytes)
                .is_ok_and(|handoff| handoff.get("music").is_some())
        })
}

/// Waits until `until` or until the library's wake call arrives, whichever is first.
fn sleep_until(woken: &(Mutex<bool>, Condvar), until: Instant) -> Result<(), String> {
    let (flag, signal) = woken;
    let mut signalled = flag.lock().map_err(|_| "the wake lock is poisoned")?;
    let timeout = until.saturating_duration_since(Instant::now());
    if !*signalled {
        signalled = signal
            .wait_timeout(signalled, timeout)
            .map_err(|_| "the wake lock is poisoned")?
            .0;
    }
    *signalled = false;
    Ok(())
}

/// Prints the build info and handoff of the library that ends the run, for the swap check, and
/// how many threads each closed library still runs, waiting up to two seconds for them to end.
/// A closed library's audio thread plays on until the next library's music starts.
#[cfg(feature = "test-hooks")]
#[expect(unsafe_code, reason = "calls the closed libraries' thread counters")]
fn print_final_state(client: &mut Client) {
    let counters = crate::client::CLOSED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    for count in counters {
        let until = Instant::now() + Duration::from_secs(2);
        // SAFETY: `vellum_threads_running` takes no client and may be called after close, and
        // the library is never unloaded.
        let mut running = unsafe { count() };
        while running > 0 && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(10));
            // SAFETY: as above.
            running = unsafe { count() };
        }
        println!("test-hook: closed-threads-later {running}");
    }
    if let Some(info) = client.build_info() {
        println!("test-hook: build-info {info}");
    }
    if let Some(handoff) = client.handoff() {
        println!("test-hook: handoff {}", String::from_utf8_lossy(&handoff));
    }
}

/// The bytes the first client starts with: the handoff `--start-handoff` gave.
#[cfg(feature = "test-hooks")]
fn first_handoff(run: &Plan) -> Option<&[u8]> {
    run.first_handoff.as_deref().map(str::as_bytes)
}

/// A release build starts the first client from nothing.
#[cfg(not(feature = "test-hooks"))]
fn first_handoff(_: &Plan) -> Option<&[u8]> {
    None
}

/// Prints what the first client holds immediately before the swap is issued: its handoff and
/// the bytes of `settings.json` in hexadecimal (`none` when the file is missing). The check
/// compares these with the replacement's handoff and with the file after the swap.
#[cfg(feature = "test-hooks")]
fn before_swap(data_dir: &Path) {
    use std::fmt::Write as _;
    let settings = std::fs::read(data_dir.join("settings.json")).map_or_else(
        |_| "none".to_owned(),
        |bytes| {
            bytes.iter().fold(String::new(), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            })
        },
    );
    println!("test-hook: settings-before {settings}");
}
