//! How many Claude sessions the provider runs at once, learned from which launches start.
//!
//! The account runs only so many containers at a time, and no documentation or reply names the
//! number. A session launched past it exists and accepts its prompt, but runs nothing until
//! another container ends. On 2026-12-23 every launch ran its first command within 20 seconds
//! until 29 sessions were running, and the launches after that waited 6 to 28 minutes, or until
//! their codes expired, each holding a ticket and a place under the session cap.
//!
//! So the launcher watches for a launch that is overdue: one with no contact for longer than
//! launches have lately needed ([`State::overdue_after`]). Then:
//!
//! - It starts no Claude session while a launch is overdue.
//! - It remembers how many sessions were running as the number the account has room for
//!   ([`Full`]), and launches freely only below that. At that number it starts one session at a
//!   time to find out whether there is room for more: at once after one that started in time,
//!   which raises the number, and [`PROBE_S`] after one that did not.
//! - A launch that waits for a container ([`Followed::crowded`]) has its ticket given back
//!   [`GIVE_BACK_S`] after it became overdue, instead of when its code expires.
//!
//! When no session is running, an overdue launch says nothing about room: the environment may be
//! broken, which the pre-claim backoff (`cloud_launch_backoff.rs`) handles.

use serde::{Deserialize, Serialize};

use ignite_core::protocol::cloud::OpenCloudSession;
use ignite_core::time::Timestamp;

use super::stages::elapsed;
use super::{CloudLauncher, Followed, PROVIDER, State, lock};

/// The first contacts kept, and how many are needed before they say what is usual.
const CONTACTS_KEPT: usize = 20;
const CONTACTS_NEEDED: usize = 5;
/// Seconds without contact after which a launch is overdue: twice the median of the contacts
/// kept, within these bounds. A session whose snapshot is stale prepares its container for up to
/// seven minutes before its first command, so a shorter limit would mistake that for waiting.
const OVERDUE_MIN_S: f64 = 480.0;
const OVERDUE_MAX_S: f64 = 900.0;
/// Seconds after a launch became overdue at which its ticket is given back.
const GIVE_BACK_S: f64 = 300.0;
/// Seconds after a launch was found overdue before another is tried past the known number.
const PROBE_S: f64 = 900.0;

/// The number of running sessions at which a launch last had to wait for a container.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Full {
    running: usize,
    /// When one more session than that may be tried.
    probe_at: Timestamp,
}

impl State {
    fn claude(&self) -> impl Iterator<Item = &Followed> {
        self.sessions.iter().filter(|s| s.provider() == PROVIDER)
    }

    /// The Claude sessions that have made contact.
    fn running(&self) -> usize {
        self.claude().filter(|s| s.claimed).count()
    }

    fn starting(&self) -> usize {
        self.claude().filter(|s| !s.claimed).count()
    }

    fn overdue_after(&self) -> f64 {
        if self.contacts.len() < CONTACTS_NEEDED {
            return OVERDUE_MIN_S;
        }
        let mut sorted = self.contacts.clone();
        sorted.sort_by(f64::total_cmp);
        (2.0 * sorted[sorted.len() / 2]).clamp(OVERDUE_MIN_S, OVERDUE_MAX_S)
    }

    /// Whether the sessions launched so far already fill the known number.
    fn at_full(&self) -> bool {
        self.full
            .as_ref()
            .is_some_and(|full| self.running() + self.starting() >= full.running)
    }
}

/// Seconds since the launch of `session` was reserved.
fn age(session: &Followed, now: Timestamp) -> f64 {
    let launched = session
        .launch
        .as_ref()
        .map_or(session.prompted_at, |times| times.reserved_at);
    now.seconds_since(launched)
}

impl CloudLauncher {
    /// Why no Claude session is started now, or `None` when one may be.
    pub(super) fn no_room(&self, now: Timestamp) -> Option<String> {
        if let Some(refusal) = self.account_refusal() {
            return Some(refusal);
        }
        let state = lock(&self.state);
        let overdue = state.claude().filter(|s| !s.claimed && s.overdue);
        let (count, longest) = overdue.fold((0, 0.0_f64), |(count, longest), session| {
            (count + 1, longest.max(age(session, now)))
        });
        if count > 0 {
            return Some(format!(
                "claude starts no more sessions until one of {count} waiting for a container \
                 makes contact (longest wait {})",
                elapsed(longest)
            ));
        }
        let full = state.full.as_ref().filter(|_| state.at_full())?;
        if state.starting() > 0 {
            return Some(format!(
                "claude last had no container past {} running sessions, so one more is tried at \
                 a time",
                full.running
            ));
        }
        (now < full.probe_at).then(|| {
            format!(
                "claude had no container past {} running sessions; the next try is in {}",
                full.running,
                elapsed(full.probe_at.seconds_since(now))
            )
        })
    }

    /// Whether a session launched now goes past the known number of containers.
    pub(super) fn launches_at_full(&self) -> bool {
        lock(&self.state).at_full()
    }

    /// Notes that `session` made its first contact, `after` seconds from its reservation.
    pub(super) fn note_started(&self, session: &Followed, after: Option<f64>) {
        if session.provider() != PROVIDER {
            return;
        }
        let now = self.now();
        self.update(|state| {
            if let Some(after) = after {
                state.contacts.push(after);
                let extra = state.contacts.len().saturating_sub(CONTACTS_KEPT);
                state.contacts.drain(..extra);
            }
            let running = state.running();
            if let Some(full) = state.full.as_mut().filter(|full| running >= full.running) {
                full.running = running;
                // One that had to wait took a place that another session left.
                if !session.overdue {
                    full.probe_at = now;
                }
            }
        });
    }

    /// Marks the launches that have become overdue, and learns from them how many sessions the
    /// account has room for.
    pub(super) fn note_overdue(&self) {
        let now = self.now();
        let late = {
            let state = lock(&self.state);
            let limit = state.overdue_after();
            let late = |s: &&Followed| !s.claimed && age(s, now) >= limit;
            state
                .claude()
                .filter(late)
                .map(|s| (s.ticket.clone(), s.overdue))
                .collect::<Vec<_>>()
        };
        if late.iter().all(|(_, known)| *known) {
            return;
        }
        let crowded = late.len() > 1;
        let running = self.update(|state| {
            for session in &mut state.sessions {
                if late.iter().any(|(ticket, _)| *ticket == session.ticket) {
                    session.overdue = true;
                    session.crowded |= crowded;
                }
            }
            let running = state.running();
            if running > 0 {
                state.full = Some(Full {
                    running,
                    probe_at: now.plus_seconds(PROBE_S),
                });
            }
            running
        });
        eprintln!(
            "ignite: {} cloud launches wait for a container with {running} sessions running",
            late.len()
        );
    }

    /// Why the ticket of `session`, which has not made contact, is given back before its code
    /// expires, or `None` to go on waiting.
    pub(super) fn waited_too_long(&self, session: &Followed, now: Timestamp) -> Option<String> {
        let limit = lock(&self.state).overdue_after() + GIVE_BACK_S;
        (session.overdue && session.crowded && age(session, now) >= limit).then(|| {
            "the cloud session got no container, and other launches show that the account has no \
             room for more"
                .to_owned()
        })
    }

    /// Counts a session that ended before its first contact against its provider, unless Claude
    /// sessions are running: then the environment works, and the session only had no container.
    pub(super) fn note_never_started(&self, session: &Followed, reason: &str) {
        let provider = session.provider();
        if provider == PROVIDER && lock(&self.state).running() > 0 {
            return;
        }
        self.record_preclaim_failure(provider, reason);
    }

    /// When the hub first heard from `open`: when it traded its code, or, from a hub that does
    /// not report that, when it claimed its ticket.
    pub(super) fn contact(open: &OpenCloudSession) -> Option<Timestamp> {
        open.contacted_at
            .or_else(|| open.session.is_some().then_some(open.since))
    }
}
