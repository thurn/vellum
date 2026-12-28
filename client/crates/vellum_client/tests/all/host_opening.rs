//! Opening a room never waits on the network. The host's endpoint waits for a relay before it
//! has an invite, and closing the previous room's endpoint takes most of a second, so both
//! happen off the session thread: `OpenRoom` answers and shows the room at once, with an empty
//! invite, and the room is shown again with its invite once the endpoint has opened. An endpoint
//! that fails to open raises a notice, and the room keeps trying.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use app_client::command::{OpenRoom, Reply, SessionCommand};
use app_client::{Failure, Input};
use vellum_client::multiplayer::Endpoint;
use vellum_client::multiplayer::host::Timing;
use vellum_client::session::{Live, Session};
use vellum_host::Inbox;
use vellum_link::{Invite, LinkError};
use vellum_protocol::multiplayer::{RoomView, SeatPlayer};
use vellum_shell::{Dirs, Profile};

/// How long a test waits for something that should happen at once. Long enough that it never
/// runs out on a busy machine, and a wrong answer fails rather than hangs.
const WAIT: Duration = Duration::from_secs(30);
const INVITE: Invite = Invite {
    relay: 0,
    key: [7; 32],
};

/// An endpoint that opens only when the test says so, and whose close waits for the test too,
/// as iroh's waits for a relay and for its connections to drain.
struct Gates {
    open: Mutex<Receiver<Result<(), LinkError>>>,
    close: Arc<Mutex<Receiver<()>>>,
    opened: AtomicUsize,
    closed: Arc<AtomicBool>,
}

/// The host's session, the inputs its client is sent, and the gates of its endpoint.
struct Host {
    live: Live,
    inputs: Receiver<Input>,
    /// Lets the endpoint being opened open, or fail with the error sent.
    open_now: Sender<Result<(), LinkError>>,
    /// Lets the endpoint being closed close.
    close_now: Sender<()>,
    gates: Arc<Gates>,
}

fn host(data: &Path) -> Host {
    let (sender, inputs) = channel();
    let (open_now, open_gate) = channel();
    let (close_now, close_gate) = channel();
    let gates = Arc::new(Gates {
        open: Mutex::new(open_gate),
        close: Arc::new(Mutex::new(close_gate)),
        opened: AtomicUsize::new(0),
        closed: Arc::new(AtomicBool::new(false)),
    });
    let opening = Arc::clone(&gates);
    let open = move |_: &Path| -> Result<Endpoint, LinkError> {
        let gate = opening.open.lock().unwrap().recv_timeout(WAIT);
        gate.unwrap_or(Err(LinkError::Closed))?;
        opening.opened.fetch_add(1, Ordering::SeqCst);
        let (close, closed) = (Arc::clone(&opening.close), Arc::clone(&opening.closed));
        let shut = Arc::new(AtomicBool::new(false));
        let waiting = Arc::clone(&shut);
        Ok(Endpoint {
            invite: INVITE,
            accept: Box::new(move || {
                while !waiting.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(LinkError::Closed)
            }),
            close: Box::new(move || {
                let _ = close.lock().unwrap().recv_timeout(WAIT);
                closed.store(true, Ordering::SeqCst);
                shut.store(true, Ordering::SeqCst);
            }),
            online: Box::new(|| true),
        })
    };
    let dirs = Dirs::new(data, data.join("logs"), &Profile::default());
    let timing = Timing {
        retry: Duration::from_millis(10),
        ..Timing::default()
    };
    let live = Live::new(Some(dirs), Inbox::new(sender, || true))
        .hosting_with(open)
        .hosting_timing(timing, None);
    Host {
        live,
        inputs,
        open_now,
        close_now,
        gates,
    }
}

fn open_room(live: &mut Live) -> Reply {
    live.run(SessionCommand::OpenRoom(OpenRoom {
        options: vellum_protocol::MatchOptions::default(),
        format: None,
        seats: 2,
        deck: "dimir-hogaak".into(),
        name: "Ada".into(),
    }))
}

/// The next input `wanted` picks out, skipping the others.
fn next<T>(inputs: &Receiver<Input>, wanted: impl Fn(Input) -> Option<T>) -> T {
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let input = inputs.recv_timeout(left).expect("the input arrives");
        if let Some(found) = wanted(input) {
            return found;
        }
    }
}

fn room(input: Input) -> Option<RoomView> {
    match input {
        Input::Room(room) => Some(room),
        _ => None,
    }
}

#[test]
fn a_room_is_shown_before_its_endpoint_opens() {
    let data = tempfile::tempdir().unwrap();
    let Host {
        mut live,
        inputs,
        open_now,
        close_now,
        gates,
    } = host(data.path());

    assert_eq!(open_room(&mut live), Reply::Done(Ok(())));
    assert_eq!(
        gates.opened.load(Ordering::SeqCst),
        0,
        "the reply waited for the endpoint"
    );
    let shown = next(&inputs, room);
    assert_eq!(
        shown.seats[0].player,
        SeatPlayer::Host { name: "Ada".into() }
    );
    assert_eq!(
        shown.invite, "",
        "the room has an invite before its endpoint opened"
    );

    open_now.send(Ok(())).unwrap();
    let invited = next(&inputs, room);
    assert_eq!(invited.invite, INVITE.link());

    // The next room does not wait for the first one's endpoint to close either.
    assert_eq!(open_room(&mut live), Reply::Done(Ok(())));
    assert!(
        !gates.closed.load(Ordering::SeqCst),
        "the reply waited for the old endpoint to close"
    );
    let second = next(&inputs, room);
    assert_eq!(second.invite, "");
    close_now.send(()).unwrap();
    open_now.send(Ok(())).unwrap();
    assert_eq!(next(&inputs, room).invite, INVITE.link());
    close_now.send(()).unwrap();
}

#[test]
fn an_endpoint_that_fails_to_open_says_so_and_tries_again() {
    let data = tempfile::tempdir().unwrap();
    let Host {
        mut live,
        inputs,
        open_now,
        close_now,
        ..
    } = host(data.path());

    open_now
        .send(Err(LinkError::Io("no relay".into())))
        .unwrap();
    assert_eq!(open_room(&mut live), Reply::Done(Ok(())));
    next(&inputs, |input| {
        matches!(input, Input::Failure(Failure::HostUnreachable)).then_some(())
    });
    open_now.send(Ok(())).unwrap();
    let invited = next(&inputs, |input| {
        room(input).filter(|room| !room.invite.is_empty())
    });
    assert_eq!(invited.invite, INVITE.link());
    close_now.send(()).unwrap();
}
