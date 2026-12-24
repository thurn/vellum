//! Freeze reports. A player who sees the app stop responding usually force-quits it, and a
//! killed process reaches no panic hook and no crash handler, so without this the only trace of a
//! freeze was the next launch's `last_run_clean: false`.
//!
//! The library marks each call the host makes into it with [`enter`]. A watchdog thread
//! ([`HangWatch`]) looks at the mark twice a second. When one call has been running
//! for [`HANG_AFTER`], it writes one Sentry event, "Vellum froze", to the spool straight away, so
//! that it is sent at the next launch even when the player then kills the app. The event names
//! the call and carries the same journal, frame log and replay attachments as a panic report. On
//! macOS it also carries the frozen thread's stack as return addresses only, with the identifiers
//! of the binaries they fall in, which Sentry symbolicates from the uploaded debug files. Reading
//! a stack's addresses copies no other memory, so no player data leaves with them.
//!
//! At [`RESTART_AFTER`] (or [`SETUP_RESTART_AFTER`] for the call that makes the renderer) the app
//! saves the call site for recovery and exits, even when crash
//! reporting is disabled.
//!
//! The watchdog counts how long a call has run, not how long since the last frame: the host draws
//! no frames while nothing moves, and that is not a freeze. When the watchdog itself wakes much
//! later than it asked to, the whole process was paused (the machine slept, or the system stopped
//! scheduling the app), so the time the call has run starts again from then.

#[cfg(target_os = "macos")]
mod mac;

use std::borrow::Cow;
use std::panic::Location;
use std::sync::atomic::{AtomicPtr, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

use sentry::protocol::{DebugMeta, Event, Thread};
use serde_json::{Value, json};

use crate::crash::{AttachmentContext, Reporter, SpoolTransport, gather_from};
use crate::journal::Level;
use crate::lock;

/// How long one call into the library runs before it counts as a freeze. Long enough that a slow
/// first frame or a large load is not reported, short enough that the report is written before
/// most players give up and kill the app.
pub const HANG_AFTER: Duration = Duration::from_secs(10);

/// How long a single call may run before the app restarts in recovery mode.
pub const RESTART_AFTER: Duration = Duration::from_secs(20);

/// How long a call that makes the renderer may run before the app restarts in recovery mode.
/// The first surface or offscreen call creates the GPU device and compiles every shader, which on
/// a machine with a cold shader cache or one starved of CPU can take longer than
/// [`RESTART_AFTER`] without being stuck. The freeze report is still written at [`HANG_AFTER`].
pub const SETUP_RESTART_AFTER: Duration = Duration::from_secs(120);

/// The longest the watchdog waits between looks at the mark.
const POLL: Duration = Duration::from_millis(500);

/// How much later than asked the watchdog may wake before it takes the process to have been
/// paused.
const PAUSED_SLACK: Duration = Duration::from_secs(2);

/// The call the library is running for the host, if any.
static BUSY: Busy = Busy {
    since_ms: AtomicU64::new(0),
    call: AtomicPtr::new(std::ptr::null_mut()),
    restart_ms: AtomicU64::new(0),
    generation: AtomicU64::new(0),
    #[cfg(target_os = "macos")]
    thread: std::sync::atomic::AtomicU32::new(0),
};

/// The time the marks are measured from.
static EPOCH: OnceLock<Instant> = OnceLock::new();

struct Busy {
    /// When the running call started, in milliseconds since [`EPOCH`] plus one, or zero when no
    /// call is running.
    since_ms: AtomicU64,
    /// Where in the library the running call came in.
    call: AtomicPtr<Location<'static>>,
    /// How long the running call may run before the app restarts, in milliseconds.
    restart_ms: AtomicU64,
    /// Counts calls, so that the watchdog reports a call once and can tell one call from the
    /// next.
    generation: AtomicU64,
    /// The Mach port of the thread that made the running call.
    #[cfg(target_os = "macos")]
    thread: std::sync::atomic::AtomicU32,
}

fn now_ms() -> u64 {
    let epoch = EPOCH.get_or_init(Instant::now);
    u64::try_from(epoch.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// Marks the call that came in at `call` as running until the returned guard drops. A call made
/// while another runs, on the same thread, restores the outer call's mark when it returns.
#[must_use]
pub fn enter(call: &'static Location<'static>) -> Call {
    enter_within(call, RESTART_AFTER)
}

/// As [`enter`], for a call that may run for `restart_after` before the app restarts.
#[must_use]
pub fn enter_within(call: &'static Location<'static>, restart_after: Duration) -> Call {
    let restart = BUSY.restart_ms.swap(
        u64::try_from(restart_after.as_millis()).unwrap_or(u64::MAX),
        Ordering::Relaxed,
    );
    let site = BUSY
        .call
        .swap(std::ptr::from_ref(call).cast_mut(), Ordering::Relaxed);
    BUSY.generation.fetch_add(1, Ordering::Relaxed);
    #[cfg(target_os = "macos")]
    BUSY.thread.store(mac::this_thread(), Ordering::Relaxed);
    let since = BUSY.since_ms.swap(now_ms() + 1, Ordering::Release);
    Call {
        since,
        site,
        restart,
    }
}

/// The running call's mark, which [`enter`] gives: dropping it says the call returned.
pub struct Call {
    /// The marks of the call this one interrupted, restored when it drops.
    since: u64,
    site: *mut Location<'static>,
    restart: u64,
}

impl Drop for Call {
    fn drop(&mut self) {
        BUSY.since_ms.store(self.since, Ordering::Release);
        BUSY.call.store(self.site, Ordering::Relaxed);
        BUSY.restart_ms.store(self.restart, Ordering::Relaxed);
        BUSY.generation.fetch_add(1, Ordering::Relaxed);
    }
}

/// The watchdog thread. Dropping it stops the thread and waits for it, so that a library swap
/// that unloads the client leaves no thread running its code.
pub struct HangWatch {
    stop: Arc<(Mutex<bool>, Condvar)>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for HangWatch {
    fn drop(&mut self) {
        let (stopped, wake) = &*self.stop;
        *lock(stopped) = true;
        wake.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Reporter {
    /// Starts a report-only watchdog with a custom threshold.
    #[must_use]
    pub fn watch_hangs(&self, after: Duration) -> Option<HangWatch> {
        HangWatch::spawn(Some(self), after, None)
    }
}

type Recover = Box<dyn Fn(&str) -> bool + Send>;

impl HangWatch {
    /// Watches live host calls even without a Sentry destination. When a call runs past its
    /// restart limit, gives `recover` the call's file and line to save for the next launch, and
    /// exits if it returns true. A call that `recover` spares is not given to it again.
    #[must_use]
    pub fn start(
        reporter: Option<&Reporter>,
        recover: impl Fn(&str) -> bool + Send + 'static,
    ) -> Option<Self> {
        Self::spawn(reporter, HANG_AFTER, Some(Box::new(recover)))
    }

    fn spawn(
        reporter: Option<&Reporter>,
        after: Duration,
        recover: Option<Recover>,
    ) -> Option<Self> {
        let stop = Arc::new((Mutex::new(false), Condvar::new()));
        let reports = reporter.map(|reporter| Reports {
            transport: Arc::clone(&reporter.transport),
            attachments: Arc::clone(&reporter.attachments),
            release: reporter.client.options().release.clone(),
            environment: reporter.client.options().environment.clone(),
        });
        let stopping = Arc::clone(&stop);
        let thread = std::thread::Builder::new()
            .name("hang-watch".to_owned())
            .spawn(move || watch(&stopping, after, reports.as_ref(), recover.as_deref()))
            .ok()?;
        Some(Self {
            stop,
            thread: Some(thread),
        })
    }
}

/// The frozen thread's stack and the binaries that symbolicate it, where this platform can read
/// another thread's stack.
#[cfg(target_os = "macos")]
fn frozen_stack() -> Option<(Thread, DebugMeta)> {
    mac::stack(BUSY.thread.load(Ordering::Relaxed)).map(mac::Stack::into_sentry)
}

#[cfg(not(target_os = "macos"))]
fn frozen_stack() -> Option<(Thread, DebugMeta)> {
    None
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Wait,
    Report(Duration),
    Restart,
}

struct Timer {
    last_wake: Duration,
    resumed: Duration,
    reported: Option<(u64, Duration)>,
}

impl Timer {
    fn new(now: Duration) -> Self {
        Self {
            last_wake: now,
            resumed: Duration::ZERO,
            reported: None,
        }
    }

    /// A late wake restarts both thresholds, but never sends a second report for the same call.
    fn check(
        &mut self,
        now: Duration,
        poll: Duration,
        after: Duration,
        restart_after: Duration,
        generation: u64,
        started: Option<Duration>,
    ) -> (Option<Duration>, Action) {
        if now.saturating_sub(self.last_wake) > poll + PAUSED_SLACK {
            self.resumed = now;
        }
        self.last_wake = now;
        let returned = self
            .reported
            .take_if(|(call, _)| started.is_none() || *call != generation)
            .map(|(_, start)| now.saturating_sub(start));
        let Some(start) = started else {
            return (returned, Action::Wait);
        };
        let running = now.saturating_sub(start.max(self.resumed));
        let action = if running >= after && self.reported.is_none() {
            self.reported = Some((generation, start));
            Action::Report(running)
        } else if running >= restart_after {
            Action::Restart
        } else {
            Action::Wait
        };
        (returned, action)
    }
}

fn watch(
    stop: &(Mutex<bool>, Condvar),
    after: Duration,
    reports: Option<&Reports>,
    recover: Option<&(dyn Fn(&str) -> bool + Send)>,
) {
    let (stopped, wake) = stop;
    let poll = POLL.min(after / 4);
    let mut timer = Timer::new(Duration::from_millis(now_ms()));
    // The generation of the last call `recover` let run on.
    let mut spared = None;
    loop {
        let held = lock(stopped);
        if *held {
            return;
        }
        let (held, _) = wake
            .wait_timeout(held, poll)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *held {
            return;
        }
        drop(held);
        let generation = BUSY.generation.load(Ordering::Acquire);
        let since = BUSY.since_ms.load(Ordering::Acquire);
        let restart_after = Duration::from_millis(BUSY.restart_ms.load(Ordering::Relaxed));
        let started = since.checked_sub(1).map(Duration::from_millis);
        let (returned, action) = timer.check(
            Duration::from_millis(now_ms()),
            poll,
            after,
            restart_after,
            generation,
            started,
        );
        if let (Some(elapsed), Some(reports)) = (returned, reports) {
            (reports.attachments.inner.journal)(
                Level::Info,
                "the frozen call returned",
                json!({ "seconds": elapsed.as_secs() }),
            );
        }
        if action == Action::Wait {
            continue;
        }
        let call = BUSY.call.load(Ordering::Relaxed);
        // SAFETY: `enter` stores only `&'static Location`s, or null.
        #[expect(unsafe_code, reason = "reads back a pointer made from a &'static")]
        let Some(location) = (unsafe { call.as_ref() }) else {
            continue;
        };
        // Never restart on a sample that straddled two calls or a return.
        if BUSY.since_ms.load(Ordering::Acquire) != since
            || BUSY.generation.load(Ordering::Acquire) != generation
        {
            continue;
        }
        let call = format!("{}:{}", location.file(), location.line());
        match action {
            Action::Report(running) => {
                if let Some(reports) = reports {
                    reports.report(&call, running);
                }
            }
            Action::Restart => {
                if let Some(recover) = recover
                    && spared != Some(generation)
                {
                    if recover(&call) {
                        std::process::exit(1);
                    }
                    spared = Some(generation);
                }
            }
            Action::Wait => {}
        }
    }
}

/// The parts of the Sentry reporter the watchdog needs to write a freeze report.
struct Reports {
    transport: Arc<SpoolTransport>,
    attachments: Arc<AttachmentContext>,
    release: Option<Cow<'static, str>>,
    environment: Option<Cow<'static, str>>,
}

impl Reports {
    fn report(&self, call: &str, running: Duration) {
        // With a stack, Sentry groups freezes by where the thread was stuck. Without one, the
        // call that froze is the best grouping there is.
        let (thread, debug_meta, fingerprint) = match frozen_stack() {
            Some((thread, debug_meta)) => (thread, debug_meta, Vec::new()),
            None => (
                Thread {
                    crashed: true,
                    ..Thread::default()
                },
                DebugMeta::default(),
                vec!["vellum-freeze".into(), call.to_owned().into()],
            ),
        };
        let event = Event {
            message: Some("Vellum froze".to_owned()),
            level: sentry::Level::Error,
            platform: "native".into(),
            release: self.release.clone(),
            environment: self.environment.clone(),
            timestamp: SystemTime::now(),
            tags: [
                ("hang".to_owned(), "true".to_owned()),
                ("hang_call".to_owned(), call.to_owned()),
            ]
            .into(),
            threads: vec![thread].into(),
            debug_meta: Cow::Owned(debug_meta),
            fingerprint: if fingerprint.is_empty() {
                Event::default().fingerprint
            } else {
                fingerprint.into()
            },
            ..Event::default()
        };
        let Ok(Value::Object(mut event)) = serde_json::to_value(event) else {
            return;
        };
        if let Value::Object(extra) = event
            .entry("extra")
            .or_insert_with(|| Value::Object(serde_json::Map::new()))
        {
            extra.insert("hang_seconds".to_owned(), json!(running.as_secs()));
        }
        let gathered = gather_from(&self.attachments);
        let attachments: Vec<_> = gathered.attachments.iter().collect();
        let written = self.transport.write_event(event, &attachments);
        (self.attachments.inner.journal)(
            Level::Warn,
            "a call into the library has not returned, so it was reported as a freeze",
            json!({ "call": call, "seconds": running.as_secs(), "written": written }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Clock, FakeClock};

    fn tick(timer: &mut Timer, clock: &FakeClock, generation: u64, started: Duration) -> Action {
        clock.advance(POLL);
        timer
            .check(
                clock.now(),
                POLL,
                HANG_AFTER,
                RESTART_AFTER,
                generation,
                Some(started),
            )
            .1
    }

    #[test]
    fn one_report_at_ten_seconds_and_restart_at_twenty() {
        let clock = FakeClock::default();
        let mut timer = Timer::new(clock.now());
        for i in 1..=40 {
            let expected = match i {
                20 => Action::Report(Duration::from_secs(10)),
                40 => Action::Restart,
                _ => Action::Wait,
            };
            assert_eq!(tick(&mut timer, &clock, 1, Duration::ZERO), expected);
        }
    }

    #[test]
    fn a_setup_call_is_reported_at_ten_seconds_and_restarts_only_at_two_minutes() {
        let clock = FakeClock::default();
        let mut timer = Timer::new(clock.now());
        for i in 1..=240 {
            clock.advance(POLL);
            let (_, action) = timer.check(
                clock.now(),
                POLL,
                HANG_AFTER,
                SETUP_RESTART_AFTER,
                1,
                Some(Duration::ZERO),
            );
            let expected = match i {
                20 => Action::Report(HANG_AFTER),
                240 => Action::Restart,
                _ => Action::Wait,
            };
            assert_eq!(action, expected, "tick {i}");
        }
    }

    #[test]
    fn a_pause_resets_both_thresholds_without_repeating_the_report() {
        let clock = FakeClock::default();
        let mut timer = Timer::new(clock.now());
        for i in 1..=80 {
            if i == 11 || i == 40 {
                clock.advance(Duration::from_secs(60));
            }
            let expected = match i {
                31 => Action::Report(HANG_AFTER),
                80 => Action::Restart,
                _ => Action::Wait,
            };
            assert_eq!(tick(&mut timer, &clock, 1, Duration::ZERO), expected);
        }
    }

    #[test]
    fn a_new_call_does_not_inherit_a_freezes_deadline() {
        let clock = FakeClock::default();
        let mut timer = Timer::new(clock.now());
        for _ in 0..39 {
            tick(&mut timer, &clock, 1, Duration::ZERO);
        }
        let start = clock.now();
        for _ in 0..19 {
            assert_eq!(tick(&mut timer, &clock, 2, start), Action::Wait);
        }
        assert_eq!(
            tick(&mut timer, &clock, 2, start),
            Action::Report(HANG_AFTER)
        );
        assert_eq!(
            timer.check(clock.now(), POLL, HANG_AFTER, RESTART_AFTER, 3, None),
            (Some(HANG_AFTER), Action::Wait)
        );
    }
}
