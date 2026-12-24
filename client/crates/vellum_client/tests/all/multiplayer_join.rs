//! A join runs in the background: `Live` answers `SessionCommand::Join` at once and tells the
//! client how the join ends. The test answers each dial itself, so a dial lasts exactly as long
//! as the test needs, and no test waits for a fixed time.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use app_client::command::{Reply, SessionCommand, SessionError};
use app_client::{Failure, Input, JoinFailure, JoinState};
use vellum_client::multiplayer::guest::PINGS;
use vellum_client::multiplayer::{Attempt, Guest, Timing};
use vellum_client::session::{Live, Session};
use vellum_host::Inbox;
use vellum_link::{Connection, Invite, Link, LinkError, memory};
use vellum_protocol::multiplayer::{Message, Refusal};
use vellum_protocol::protocol::SessionId;
use vellum_shell::{Dirs, Profile};

use super::multiplayer_guest::room;

/// Only a hang reaches this.
const WAIT: Duration = Duration::from_secs(60);
/// A join's time to be welcomed in the tests that let it run out.
const SHORT: Duration = Duration::from_millis(500);
/// The same, for a test in which a dial must fail within it: a loaded machine takes a while to
/// start the threads.
const ANSWERED: Duration = Duration::from_secs(3);

const INVITE: Invite = Invite {
    relay: 0,
    key: [9; 32],
};
const OTHER: Invite = Invite {
    relay: 0,
    key: [8; 32],
};

/// A dial in progress, which ends when the test answers it.
struct Dialing {
    invite: Invite,
    answer: Sender<Result<Box<dyn Link>, LinkError>>,
}

impl Dialing {
    fn fail(self, error: LinkError) {
        let _ = self.answer.send(Err(error));
    }

    /// Completes the dial, and gives the host's end of the link.
    fn connect(self) -> Connection<Message> {
        let (guest, host) = memory::pair();
        let host = Connection::new(host, PINGS, WAIT).expect("the host's end runs");
        let _ = self.answer.send(Ok(Box::new(guest)));
        host
    }
}

struct App {
    live: Live,
    inputs: Receiver<Input>,
    dials: Receiver<Dialing>,
    _data: tempfile::TempDir,
}

/// An app that gives up a join after `first`.
fn app(first: Duration) -> App {
    let data = tempfile::tempdir().expect("a data folder");
    let (sender, inputs) = channel();
    let (dialing, dials) = channel();
    let dirs = Dirs::new(data.path(), data.path().join("logs"), &Profile::default());
    let folder = data.path().to_owned();
    let live = Live::new(Some(dirs), Inbox::new(sender, || true)).joining_as(move || {
        let dialing: Sender<Dialing> = dialing.clone();
        let dial = move |invite: &Invite, _: &Attempt| -> Result<Box<dyn Link>, LinkError> {
            let (answer, answered) = channel();
            let invite = *invite;
            let _ = dialing.send(Dialing { invite, answer });
            answered.recv().unwrap_or(Err(LinkError::Closed))
        };
        let mut guest = Guest::new(String::new(), Some(folder.clone()), Box::new(dial));
        guest.timing = Timing {
            first,
            retry: Duration::from_millis(1),
            window: WAIT,
            slow: WAIT,
            ping: WAIT,
            reply: WAIT,
        };
        guest
    });
    App {
        live,
        inputs,
        dials,
        _data: data,
    }
}

impl App {
    /// Presses Join, which is answered before any dial has been.
    fn join(&mut self, invite: Invite) {
        let join = SessionCommand::Join {
            invite: invite.link(),
            name: "Bo".into(),
        };
        assert_eq!(self.live.run(join), Reply::Done(Ok(())));
        assert_eq!(self.next(), Input::Joining(JoinState::Connecting));
    }

    fn next(&self) -> Input {
        loop {
            let input = self.inputs.recv_timeout(WAIT).expect("an input");
            // Sent beside the room, and tested in `host_relay.rs`.
            if !matches!(input, Input::Links(_)) {
                return input;
            }
        }
    }

    fn dial(&self) -> Dialing {
        self.dials.recv_timeout(WAIT).expect("the guest dials")
    }

    fn cancel(&mut self) {
        let reply = self.live.run(SessionCommand::CancelJoin);
        assert_eq!(reply, Reply::Done(Ok(())));
    }

    /// Waits for the join to end with `ending`, and checks that nothing follows it.
    fn ends_once(mut self, ending: &Input) {
        assert_eq!(self.next(), *ending);
        self.live.end();
        self.nothing_follows();
    }

    fn nothing_follows(&self) {
        let left = (self.inputs.try_iter()).filter(|input| !matches!(input, Input::Links(_)));
        assert_eq!(left.collect::<Vec<_>>(), []);
    }
}

/// Reads the guest's `Hello` and gives its `attempt`.
fn hello(host: &mut Connection<Message>) -> String {
    match host.receive().expect("the guest says hello") {
        Message::Hello { attempt, .. } => attempt,
        other => panic!("the guest's first message is {other:?}"),
    }
}

fn welcome(host: &Connection<Message>) {
    let welcome = Message::Welcome {
        seat: 1,
        room: room(true),
    };
    host.outbox().send(&welcome).unwrap();
}

fn failed(failure: JoinFailure) -> Input {
    Input::Joining(JoinState::Failed(failure))
}

#[test]
fn the_session_answers_other_commands_while_a_dial_runs() {
    let mut app = app(WAIT);
    app.join(INVITE);
    let dial = app.dial();
    // The local session answers, because no host has welcomed this app yet.
    let concede = SessionCommand::Concede(SessionId(9));
    let reply = app.live.run(concede);
    assert!(
        matches!(&reply, Reply::Done(Err(error)) if *error != SessionError::Disconnected),
        "{reply:?}"
    );
    assert!(!app.live.joined().unwrap().is_joined());
    let mut host = dial.connect();
    hello(&mut host);
    welcome(&host);
    assert_eq!(app.next(), Input::Room(room(true)));
    assert!(app.live.joined().unwrap().is_joined());
    app.live.end();
}

#[test]
fn a_host_that_appears_after_failed_tries_is_joined() {
    let mut app = app(WAIT);
    app.join(INVITE);
    app.dial().fail(LinkError::NoRelay);
    app.dial().fail(LinkError::Io("no answer".into()));
    // A host whose link drops before its `Welcome` is tried again too.
    let mut dropped = app.dial().connect();
    let attempt = hello(&mut dropped);
    drop(dropped);
    let mut host = app.dial().connect();
    assert_eq!(
        hello(&mut host),
        attempt,
        "one press of Join is one attempt"
    );
    welcome(&host);
    app.ends_once(&Input::Room(room(true)));
}

#[test]
fn an_unreadable_invite_and_a_rejoin_with_nothing_saved_are_bad_invites() {
    for command in [
        SessionCommand::Join {
            invite: "not an invite".into(),
            name: String::new(),
        },
        SessionCommand::Rejoin {
            name: String::new(),
        },
    ] {
        let mut app = app(WAIT);
        assert_eq!(app.live.run(command), Reply::Done(Ok(())));
        assert!(app.dials.try_recv().is_err());
        app.ends_once(&failed(JoinFailure::BadInvite));
    }
}

#[test]
fn a_join_that_reaches_no_relay_is_offline() {
    let mut app = app(ANSWERED);
    app.join(INVITE);
    let dials = std::mem::replace(&mut app.dials, channel().1);
    let answering = std::thread::spawn(move || {
        for dial in dials {
            dial.fail(LinkError::NoRelay);
        }
    });
    app.ends_once(&failed(JoinFailure::Offline));
    answering.join().unwrap();
}

#[test]
fn a_host_that_never_welcomes_the_guest_gives_no_answer() {
    // The dial never ends.
    let mut unanswered = app(SHORT);
    unanswered.join(INVITE);
    let dial = unanswered.dial();
    unanswered.ends_once(&failed(JoinFailure::NoAnswer));
    drop(dial);

    // The host's app takes the link and says nothing.
    let mut silent = app(SHORT);
    silent.join(INVITE);
    let host = silent.dial().connect();
    silent.ends_once(&failed(JoinFailure::NoAnswer));
    drop(host);
}

#[test]
fn a_refusal_is_the_only_notice_of_its_join() {
    let mut app = app(WAIT);
    app.join(INVITE);
    let mut host = app.dial().connect();
    hello(&mut host);
    let refused = Message::Refused(Refusal::Full);
    host.outbox().finish(&refused).unwrap();
    app.ends_once(&Input::Failure(Failure::RoomFull));
}

#[test]
fn a_connection_that_completes_after_the_cancel_is_dropped() {
    let mut app = app(WAIT);
    app.join(INVITE);
    let dial = app.dial();
    app.cancel();
    assert_eq!(app.next(), Input::Joining(JoinState::Cancelled));
    let mut host = dial.connect();
    assert_eq!(
        host.receive(),
        Err(LinkError::Closed),
        "the host never hears of the cancelled guest"
    );
    // There is no join left to cancel.
    app.cancel();
    app.live.end();
    app.nothing_follows();
}

#[test]
fn a_host_that_heard_hello_is_told_that_the_guest_cancelled() {
    let mut app = app(WAIT);
    app.join(INVITE);
    let mut host = app.dial().connect();
    hello(&mut host);
    app.cancel();
    // The host keeps the seat of a guest whose link only drops.
    assert_eq!(host.receive(), Ok(Message::Leave));
    app.ends_once(&Input::Joining(JoinState::Cancelled));
}

#[test]
fn a_cancel_after_the_welcome_leaves_the_guest_in_the_room() {
    let mut app = app(WAIT);
    app.join(INVITE);
    let mut host = app.dial().connect();
    hello(&mut host);
    welcome(&host);
    assert_eq!(app.next(), Input::Room(room(true)));
    app.cancel();
    assert!(app.live.joined().unwrap().is_joined());
    app.live.end();
    app.nothing_follows();
}

#[test]
fn a_second_join_replaces_the_one_in_progress() {
    let mut app = app(WAIT);
    app.join(INVITE);
    let first = app.dial();
    app.join(OTHER);
    let second = app.dial();
    assert_eq!((first.invite, second.invite), (INVITE, OTHER));
    let mut late = first.connect();
    assert_eq!(late.receive(), Err(LinkError::Closed));
    let mut host = second.connect();
    hello(&mut host);
    welcome(&host);
    app.ends_once(&Input::Room(room(true)));
}

/// The dial is answered only after `end` returns, so an `end` that waited for it would hang.
#[test]
fn closing_the_app_does_not_wait_for_a_dial() {
    let mut app = app(WAIT);
    app.join(INVITE);
    let dial = app.dial();
    app.live.end();
    app.nothing_follows();
    dial.fail(LinkError::Closed);
}

/// A `Welcome` that arrives as the join is replaced shows nothing, and that host is told too.
#[test]
fn a_replaced_host_is_told_and_its_room_is_not_shown() {
    let mut app = app(WAIT);
    app.join(INVITE);
    let mut replaced = app.dial().connect();
    hello(&mut replaced);
    let bad = SessionCommand::Join {
        invite: "not an invite".into(),
        name: String::new(),
    };
    assert_eq!(app.live.run(bad), Reply::Done(Ok(())));
    // The guest may have closed the link already.
    let welcome = Message::Welcome {
        seat: 1,
        room: room(true),
    };
    let _ = replaced.outbox().send(&welcome);
    assert_eq!(replaced.receive(), Ok(Message::Leave));
    app.ends_once(&failed(JoinFailure::BadInvite));
}
