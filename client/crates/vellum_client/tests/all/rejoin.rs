//! A guest's app (`Live` joining as a `Guest`) rejoins the room it last joined through
//! `SessionCommand::Rejoin`, over a `MemoryLink` to a fake host.

use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use app_client::Input;
use app_client::command::{Reply, SessionCommand, SessionError};
use vellum_client::multiplayer::guest::PINGS;
use vellum_client::multiplayer::{Guest, Last};
use vellum_client::session::{Live, Session};
use vellum_host::Inbox;
use vellum_link::{Connection, Invite, Link, LinkError, memory};
use vellum_protocol::multiplayer::Message;
use vellum_shell::{Dirs, Profile};

const WAIT: Duration = Duration::from_secs(10);
const INVITE: Invite = Invite {
    relay: 0,
    key: [5; 32],
};

/// A guest app whose dials reach `links`' host ends, with the invites it dialed.
struct App {
    live: Live,
    links: Receiver<Connection<Message>>,
    dialed: Arc<Mutex<Vec<Invite>>>,
    /// Keeps the inbox's receiver open.
    _inputs: Receiver<Input>,
}

fn app(data: &std::path::Path) -> App {
    let (sender, inputs) = channel();
    let (hosts, links) = channel();
    let hosts = Arc::new(Mutex::new(hosts));
    let dialed = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&dialed);
    let folder = data.to_owned();
    let dirs = Dirs::new(data, data.join("logs"), &Profile::default());
    let live = Live::new(Some(dirs), Inbox::new(sender, || true)).joining_as(move || {
        let (hosts, seen) = (Arc::clone(&hosts), Arc::clone(&seen));
        let dial = move |invite: &Invite| -> Result<Box<dyn Link>, LinkError> {
            seen.lock().unwrap().push(*invite);
            let (guest_end, host_end) = memory::pair();
            let host = Connection::new(host_end, PINGS, WAIT * 6).expect("the host's end runs");
            hosts
                .lock()
                .unwrap()
                .send(host)
                .map_err(|_| LinkError::Closed)?;
            Ok(Box::new(guest_end))
        };
        Guest::new(String::new(), Some(folder.clone()), Box::new(dial))
    });
    App {
        live,
        links,
        dialed,
        _inputs: inputs,
    }
}

#[test]
fn rejoin_dials_the_invite_in_last_json_under_the_players_name() {
    let data = tempfile::tempdir().unwrap();
    let last = Last {
        invite: INVITE.code(),
        host: "Ada".into(),
    };
    std::fs::create_dir_all(data.path().join("multiplayer")).unwrap();
    std::fs::write(Last::path(data.path()), serde_json::to_vec(&last).unwrap()).unwrap();
    let App {
        mut live,
        links,
        dialed,
        ..
    } = app(data.path());

    let reply = live.run(SessionCommand::Rejoin { name: "Bo".into() });
    assert_eq!(reply, Reply::Done(Ok(())));
    let mut host = links.recv_timeout(WAIT).expect("the guest dials");
    match host.receive().expect("the guest says hello") {
        Message::Hello { name, .. } => assert_eq!(name, "Bo"),
        other => panic!("the guest's first message is {other:?}"),
    }
    assert_eq!(*dialed.lock().unwrap(), vec![INVITE]);
}

#[test]
fn rejoin_without_a_last_game_is_a_bad_invite() {
    let data = tempfile::tempdir().unwrap();
    let App {
        mut live, dialed, ..
    } = app(data.path());
    let reply = live.run(SessionCommand::Rejoin {
        name: String::new(),
    });
    assert_eq!(reply, Reply::Done(Err(SessionError::BadInvite)));
    assert!(dialed.lock().unwrap().is_empty());
}

#[test]
fn an_empty_name_joins_as_player() {
    let data = tempfile::tempdir().unwrap();
    let App {
        mut live, links, ..
    } = app(data.path());
    let reply = live.run(SessionCommand::Join {
        invite: INVITE.link(),
        name: "  ".into(),
    });
    assert_eq!(reply, Reply::Done(Ok(())));
    let mut host = links.recv_timeout(WAIT).expect("the guest dials");
    match host.receive().expect("the guest says hello") {
        Message::Hello { name, .. } => assert_eq!(name, "Player"),
        other => panic!("the guest's first message is {other:?}"),
    }
}
