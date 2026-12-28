//! What two apps record of a join over a relay on loopback: a join that succeeds, one whose
//! host does not answer and one from an app that reaches no relay. Every packet of a link
//! crosses the relay, as between players whose networks block a direct path. Also the
//! `join_finished` analytics event of the guest's app.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use app_client::command::{OpenRoom, Reply, SessionCommand};
use app_client::settings::Settings;
use app_client::{Input, JoinFailure, JoinState};
use serde_json::Value;
use vellum_client::app::telemetry::Hooks;
use vellum_client::multiplayer::connect::{guest_within, open_endpoint};
use vellum_client::multiplayer::{connect, identity_key_path};
use vellum_client::session::{Session, Setup};
use vellum_host::Inbox;
use vellum_link::{Invite, LinkError};
use vellum_link_iroh::{Endpoints, Identity, Network};
use vellum_net::Limits;
use vellum_session::journal;
use vellum_shell::{Dirs, Profile};
use vellum_test_relay::TestRelay;

use super::telemetry::{data_dir, events_named, logs_on, unreachable};
use crate::close::isolated;

/// Only a hang reaches this.
const WAIT: Duration = Duration::from_secs(60);
/// A dial that ends well within the join's time, so that its error is the join's.
const DIAL: Limits = Limits::new(3, 3, 4);
/// How long a join that is to fail has.
const JOIN: Duration = Duration::from_secs(8);
/// A network whose relay is not there: nothing listens on port 1.
fn no_relay() -> Network {
    Network::RelayOnly(vec!["http://127.0.0.1:1".to_owned()])
}

const HOST_NAME: &str = "Hortensia-the-host";
const GUEST_NAME: &str = "Gulliver-the-guest";

struct App {
    session: Box<dyn Session>,
    inputs: Receiver<Input>,
    data: tempfile::TempDir,
}

impl App {
    fn new(network: Network, limits: Limits, first: Duration) -> Self {
        let data = tempfile::tempdir().expect("a data folder");
        let (sender, inputs) = channel();
        let setup = Setup {
            data: Some(Dirs::new(
                data.path(),
                data.path().join("logs"),
                &Profile::default(),
            )),
            ..Setup::default()
        };
        let endpoints = Arc::new(Endpoints::new(network));
        let session = setup.build_connected(Inbox::new(sender, || true), |live, folder| {
            let hosting = Arc::clone(&endpoints);
            connect(
                live,
                folder,
                move |key| open_endpoint(&hosting, key),
                move |folder| {
                    let mut guest = guest_within(Arc::clone(&endpoints), folder, limits);
                    guest.timing.first = first;
                    guest.timing.retry = Duration::from_millis(100);
                    guest
                },
                |_, _| Err(LinkError::Closed),
            )
        });
        Self {
            session: Box::new(session),
            inputs,
            data,
        }
    }

    fn public_key(&self) -> [u8; 32] {
        let path = identity_key_path(self.data.path());
        Identity::open(&path).expect("the key").public_key()
    }

    fn join(&mut self, invite: &str) {
        let reply = self.session.run(SessionCommand::Join {
            invite: invite.to_owned(),
            name: GUEST_NAME.to_owned(),
        });
        assert!(matches!(reply, Reply::Done(Ok(()))), "{reply:?}");
    }

    fn wait<T>(&self, mut found: impl FnMut(Input) -> Option<T>) -> T {
        let deadline = Instant::now() + WAIT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let input = self.inputs.recv_timeout(left).expect("an input");
            if let Some(found) = found(input) {
                return found;
            }
        }
    }

    fn invite(&self) -> String {
        self.wait(|input| match input {
            Input::Room(room) if !room.invite.is_empty() => Some(room.invite),
            _ => None,
        })
    }

    fn failure(&self) -> JoinFailure {
        self.wait(|input| match input {
            Input::Joining(JoinState::Failed(failure)) => Some(failure),
            _ => None,
        })
    }
}

/// The multiplayer records so far, as (message, data).
fn records() -> Vec<(String, Value)> {
    journal::recent(journal::CAPACITY)
        .into_iter()
        .filter(|record| record.source == "multiplayer")
        .map(|record| (record.message, record.data))
        .collect()
}

/// The records of the only attempt that started after the first `before` records.
fn attempt_since(before: usize) -> (String, Vec<(String, Value)>) {
    let new = records().split_off(before);
    let id = new
        .iter()
        .find(|(message, _)| message == "join started")
        .and_then(|(_, data)| data["attempt"].as_str())
        .expect("a join started")
        .to_owned();
    let mine = new.into_iter().filter(|(_, data)| data["attempt"] == *id);
    let mine = mine.collect();
    (id, mine)
}

fn one<'a>(records: &'a [(String, Value)], message: &str) -> &'a Value {
    let mut found = records.iter().filter(|(m, _)| m == message);
    let data = &found
        .next()
        .unwrap_or_else(|| panic!("no {message}: {records:#?}"))
        .1;
    assert!(found.next().is_none(), "two {message}: {records:#?}");
    data
}

fn stages<'a>(records: &'a [(String, Value)], message: &str) -> Vec<&'a str> {
    let mut stages: Vec<&str> = records
        .iter()
        .filter(|(m, _)| m == message)
        .filter_map(|(_, data)| data["stage"].as_str())
        .collect();
    stages.dedup();
    stages
}

/// No record holds a key, the invite, a name or the address of the relay.
fn assert_private(secrets: &[String]) {
    let journal: Vec<String> = journal::recent(journal::CAPACITY)
        .into_iter()
        .filter(|record| record.source == "multiplayer")
        .map(|record| serde_json::to_string(&record).expect("a record"))
        .collect();
    let journal = journal.join("\n");
    for secret in secrets {
        assert!(!journal.contains(secret.as_str()), "{secret} in {journal}");
    }
}

fn hex(key: [u8; 32]) -> String {
    format!(
        "{:032x}",
        u128::from_be_bytes(key[..16].try_into().expect("16 bytes"))
    )
}

fn secrets(invite: &str, keys: &[[u8; 32]]) -> Vec<String> {
    let code = Invite::parse(invite).expect("an invite").code();
    let mut secrets = vec![
        invite.to_owned(),
        code,
        HOST_NAME.to_owned(),
        GUEST_NAME.to_owned(),
        "127.0.0.1".to_owned(),
    ];
    for key in keys {
        // A key's `Display` may be cut short, so its first bytes must not be there either.
        secrets.push(hex(*key)[..10].to_owned());
    }
    secrets
}

#[test]
fn both_apps_record_a_join_and_one_that_nothing_answers() {
    // The journal is one per process and keeps only its latest records. Other tests would add
    // records to it and push out this test's, so the records could not be found by position.
    if !isolated("multiplayer_log::both_apps_record_a_join_and_one_that_nothing_answers") {
        return;
    }
    let relay = TestRelay::start();
    let mut host = App::new(relay.network(), DIAL, JOIN);
    let open = OpenRoom {
        options: vellum_protocol::MatchOptions::default(),
        format: None,
        seats: 2,
        deck: "dimir-hogaak".into(),
        name: HOST_NAME.into(),
    };
    let reply = host.session.run(SessionCommand::OpenRoom(open));
    assert!(matches!(reply, Reply::Done(Ok(()))), "{reply:?}");
    let invite = host.invite();

    let before = records().len();
    let mut guest = App::new(relay.network(), Limits::MULTIPLAYER, WAIT);
    guest.join(&invite);
    guest.invite();
    // The host records the welcome just after it sends it.
    let deadline = Instant::now() + WAIT;
    let (id, mine) = loop {
        let (id, mine) = attempt_since(before);
        if mine.iter().any(|(message, _)| message == "guest finished") {
            break (id, mine);
        }
        assert!(Instant::now() < deadline, "{mine:#?}");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(one(&mine, "join started")["kind"], "join");
    assert_eq!(
        stages(&mine, "join stage"),
        ["endpoint", "relay", "dial", "stream", "hello", "welcome"]
    );
    let finished = one(&mine, "join finished");
    assert_eq!(finished["outcome"], "welcomed", "{finished}");
    assert_eq!(finished["stage"], "welcome");
    assert_eq!(finished["tries"], 1);
    assert_eq!(finished["relay"], 0);
    assert_eq!(finished["route"], "relayed");
    assert_eq!(finished["error"], Value::Null);
    assert_eq!(one(&mine, "guest accepted")["attempt"], *id);
    assert_eq!(stages(&mine, "guest stage"), ["hello", "welcome"]);
    let finished = one(&mine, "guest finished");
    assert_eq!(finished["outcome"], "welcomed", "{finished}");
    assert_eq!(finished["relay"], 0);
    let mut all = secrets(&invite, &[host.public_key(), guest.public_key()]);
    assert_private(&all);

    // A host that does not answer: nobody holds this key.
    let absent = Invite {
        relay: 0,
        key: host.public_key(),
    };
    drop(host);
    let absent_link = absent.link();
    let before = records().len();
    let mut alone = App::new(relay.network(), DIAL, JOIN);
    alone.join(&absent_link);
    assert_eq!(alone.failure(), JoinFailure::NoAnswer);
    let (_, mine) = attempt_since(before);
    let finished = one(&mine, "join finished");
    assert_eq!(finished["outcome"], "no answer", "{finished}");
    assert_eq!(finished["stage"], "relay");
    assert_eq!(finished["relay"], 0);
    assert!(finished["tries"].as_u64() >= Some(1));
    assert!(finished["error"].is_string(), "{finished}");
    assert!(stages(&mine, "guest accepted").is_empty());

    let before = records().len();
    let mut offline = App::new(no_relay(), DIAL, JOIN);
    offline.join(&absent_link);
    assert_eq!(offline.failure(), JoinFailure::Offline);
    let (_, mine) = attempt_since(before);
    let finished = one(&mine, "join finished");
    assert_eq!(finished["outcome"], "offline", "{finished}");
    assert_eq!(finished["stage"], "endpoint");
    assert_eq!(finished["relay"], Value::Null);
    assert!(finished["error"].is_string(), "{finished}");
    all.extend(secrets(
        &absent_link,
        &[alone.public_key(), offline.public_key()],
    ));
    assert_private(&all);
}

#[test]
fn each_join_sends_one_analytics_event_only_while_analytics_are_on() {
    // Joins report to the run that started last in the process.
    if !super::close::isolated(
        "multiplayer_log::each_join_sends_one_analytics_event_only_while_analytics_are_on",
    ) {
        return;
    }
    let data = data_dir("join-finished");
    let hooks = Hooks::start(data.0.clone(), Some(&logs_on()), unreachable());
    // Past the first hour of matches, the event is still sent.
    hooks.telemetry().unwrap().set_match_tenths(600);

    let relay = TestRelay::start();
    let mut host = App::new(relay.network(), DIAL, JOIN);
    let reply = host.session.run(SessionCommand::OpenRoom(OpenRoom {
        options: vellum_protocol::MatchOptions::default(),
        format: None,
        seats: 2,
        deck: "dimir-hogaak".into(),
        name: HOST_NAME.into(),
    }));
    assert!(matches!(reply, Reply::Done(Ok(()))), "{reply:?}");
    let invite = host.invite();
    let mut guest = App::new(relay.network(), Limits::MULTIPLAYER, WAIT);
    guest.join(&invite);
    guest.invite();

    let mut mistaken = App::new(relay.network(), DIAL, JOIN);
    mistaken.join("not an invite");
    assert_eq!(mistaken.failure(), JoinFailure::BadInvite);

    let key = host.public_key();
    drop(host);
    let absent = Invite { relay: 0, key }.link();
    let mut impatient = App::new(relay.network(), Limits::MULTIPLAYER, WAIT);
    impatient.join(&absent);
    let reply = impatient.session.run(SessionCommand::CancelJoin);
    assert!(matches!(reply, Reply::Done(Ok(()))), "{reply:?}");

    let events = events_named(&hooks, "join_finished");
    let mut outcomes: Vec<&str> = events
        .iter()
        .filter_map(|e| e["outcome"].as_str())
        .collect();
    outcomes.sort_unstable();
    assert_eq!(outcomes, ["bad invite", "cancelled", "welcomed"]);
    let welcomed = events.iter().find(|e| e["outcome"] == "welcomed").unwrap();
    assert_eq!(welcomed["kind"], "join");
    assert_eq!(welcomed["stage"], "welcome");
    assert_eq!(welcomed["tries"], 1);
    assert_eq!(welcomed["relay"], 0);
    assert_eq!(welcomed["route"], "relayed");
    assert_eq!(welcomed["throttled"], false);
    assert!(welcomed["ms"].is_u64(), "{welcomed:?}");
    // No error text, and nothing that names a player, a key or a machine.
    let sent = serde_json::to_string(&events).unwrap();
    assert!(events.iter().all(|e| !e.contains_key("error")), "{sent}");
    let mut private = secrets(&invite, &[key, guest.public_key()]);
    private.push("not an invite".to_owned());
    for secret in private {
        assert!(!sent.contains(&secret), "{secret} in {sent}");
    }

    let off = data_dir("join-finished-off");
    let hooks = Hooks::start(off.0.clone(), Some(&Settings::default()), unreachable());
    let mut silent = App::new(relay.network(), DIAL, JOIN);
    silent.join("not an invite");
    assert_eq!(silent.failure(), JoinFailure::BadInvite);
    hooks.flush();
    assert!(!off.0.join("telemetry").exists());
}
