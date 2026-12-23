//! The room's endpoint: what opens it, and the two things the host does about its relay. Opening
//! waits for a relay and is tried again while it fails. An open endpoint that then stays without
//! its relay for [`Timing::lost`] is reported to the host until the relay is back, because no
//! guest can use the invite meanwhile.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use app_client::{Failure, Input};
use vellum_host::spawn_named;
use vellum_link::{HANDSHAKE_TIMEOUT, Invite, Link, LinkError, PING_INTERVAL};

use super::{Shared, lock, warn};

/// Waits for the next guest's link. It fails with `LinkError::Closed` once the endpoint has
/// closed, which ends the accepting thread.
pub type Accept = Box<dyn FnMut() -> Result<Box<dyn Link>, LinkError> + Send>;

/// Whether guests can reach an endpoint now: it is connected to a relay, or needs none.
pub type Online = Box<dyn Fn() -> bool + Send>;

/// An open endpoint that guests reach with its invite.
pub struct Endpoint {
    pub invite: Invite,
    pub accept: Accept,
    /// Closes the endpoint, so that a waiting `accept` fails with `LinkError::Closed`.
    pub close: Box<dyn FnOnce() + Send>,
    pub online: Online,
}

/// Opens the host's endpoint with the key kept in the file at this path, making the key
/// first if the file does not exist. The room's own thread calls it, so it may wait on the
/// network, and calls it again after [`Timing::retry`] while it fails.
pub type Open = Arc<dyn Fn(&Path) -> Result<Endpoint, LinkError> + Send + Sync>;

/// How long a room whose endpoint failed to open waits before it tries again.
pub const RETRY: Duration = Duration::from_secs(5);

/// How long an open endpoint is without its relay before the host is told. A shorter loss, such
/// as a change of network, mends itself.
pub const LOST: Duration = Duration::from_secs(5);

/// How often the room looks at its endpoint, and at whether it has ended.
const POLL: Duration = Duration::from_millis(50);

/// How a host waits on its guests and its relay. Tests shorten these.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// How often each side pings the other ([`PING_INTERVAL`]).
    pub ping: Duration,
    /// How long a new link may take to say `Hello`.
    pub hello: Duration,
    /// How long a room whose endpoint failed to open waits before it tries again ([`RETRY`]).
    pub retry: Duration,
    /// How long an open endpoint is without its relay before the host is told ([`LOST`]).
    pub lost: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            ping: PING_INTERVAL,
            hello: HANDSHAKE_TIMEOUT,
            retry: RETRY,
            lost: LOST,
        }
    }
}

/// Opens the room's endpoint on its accepting thread, trying again every `Timing::retry` while it
/// fails, shows the room with its invite, and starts watching its relay. The first failure raises
/// a notice. `None` once the room has ended, in which case an endpoint opened late is closed here.
pub(super) fn open(
    shared: &Arc<Shared>,
    open: &dyn Fn() -> Result<Endpoint, LinkError>,
) -> Option<Accept> {
    let mut told = false;
    loop {
        if shared.closing.load(Ordering::Acquire) {
            return None;
        }
        let error = match open() {
            Ok(endpoint) => {
                let mut close = lock(&shared.close);
                if shared.closing.load(Ordering::Acquire) {
                    drop(close);
                    (endpoint.close)();
                    return None;
                }
                *close = Some(endpoint.close);
                drop(close);
                let _ = shared.invite.set(endpoint.invite.link());
                shared.lock().broadcast(shared, None);
                watch(shared, endpoint.online);
                return Some(endpoint.accept);
            }
            Err(error) => error,
        };
        warn("the host's endpoint did not open", &error);
        if !told {
            told = true;
            shared.inbox.send(Input::Failure(Failure::HostUnreachable));
        }
        let until = Instant::now() + shared.timing.retry;
        while Instant::now() < until {
            if shared.closing.load(Ordering::Acquire) {
                return None;
            }
            std::thread::sleep(POLL);
        }
    }
}

/// Watches the open endpoint on a thread of its own until the room ends. Each time it has been
/// offline for `Timing::lost`, the host sees the notice once and its room loses the invite, which
/// the room gets back when the endpoint is online again.
fn watch(shared: &Arc<Shared>, online: Online) {
    let watched = Arc::clone(shared);
    let thread = spawn_named("multiplayer-host-relay", move || {
        let mut since = None;
        while !watched.closing.load(Ordering::Acquire) {
            let lost = if online() {
                since = None;
                false
            } else {
                since.get_or_insert_with(Instant::now).elapsed() >= watched.timing.lost
            };
            if lost != watched.unreachable.load(Ordering::Acquire) {
                let state = watched.lock();
                watched.unreachable.store(lost, Ordering::Release);
                if lost {
                    watched.inbox.send(Input::Failure(Failure::HostUnreachable));
                }
                state.broadcast(&watched, None);
            }
            std::thread::sleep(POLL);
        }
    });
    lock(&shared.threads).push(thread);
}
