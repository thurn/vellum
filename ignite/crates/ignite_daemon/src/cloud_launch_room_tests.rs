//! Launches past the number of containers the account runs at once: while one waits, no further
//! ticket is taken; its ticket goes back before its code expires; and the launcher finds the
//! number again as it rises.

use ignite_core::ids::{CloudSessionId, TicketId};
use ignite_core::time::Timestamp;

use super::tests::{LAUNCH_OUTPUT, Rig, START, TICKET};
use super::*;

/// The ID of the `n`th session.
fn session(n: usize) -> String {
    format!("cse_01AbCdEfGhIjKlMnOpQrSt{n:02}")
}

/// Launches a session for each of `tickets` in one round, from session `first` on.
fn launch(rig: &Rig, first: usize, tickets: &[&str]) {
    rig.store_routine();
    for (i, ticket) in tickets.iter().enumerate() {
        rig.reserve_ticket(ticket);
        // Each launch is two runs of `claude`: the launch turn and the prompt.
        let output = LAUNCH_OUTPUT.replace("cse_013PYaBcF7nERGmV4xH7a2vX", &session(first + i));
        assert!(output.contains(&session(first + i)), "{output}");
        rig.script(
            rig.invocations() + 1 + 2 * u32::try_from(i).unwrap(),
            &output,
            0,
        );
    }
    rig.launcher.round().unwrap();
    for ticket in tickets {
        assert!(
            rig.launcher
                .followed()
                .iter()
                .any(|s| s.ticket.as_str() == *ticket),
            "{ticket} was not launched"
        );
    }
    let mut status = lock(&rig.hub.status);
    for ticket in tickets {
        status.sessions.push(OpenCloudSession {
            account: None,
            ticket: TicketId::new(*ticket).unwrap(),
            provider: CloudProvider::Claude,
            session: None,
            since: rig.launcher.now(),
            contacted_at: None,
            last_post: None,
            last_progress: None,
            progress_verb: None,
            executable_commit: None,
        });
    }
}

/// The hub hears from `ticket`'s session now: it has traded its code.
fn contact(rig: &Rig, ticket: &str) {
    let now = rig.launcher.now();
    for open in &mut lock(&rig.hub.status).sessions {
        if open.ticket.as_str() == ticket {
            open.contacted_at = Some(now);
        }
    }
}

/// Whether the launcher's next round asks for a ticket, and the note the round leaves.
fn asks(rig: &Rig) -> (bool, String) {
    let before = lock(&rig.hub.asks).len();
    let note = rig.launcher.round().unwrap().unwrap_or_default();
    (lock(&rig.hub.asks).len() > before, note)
}

/// A rig with `T.1` running and `T.2` and `T.3` waiting for containers, 8 minutes on.
fn two_waiting(name: &str) -> Rig {
    let rig = Rig::new(name);
    launch(&rig, 1, &[TICKET, "T.2", "T.3"]);
    rig.clock.advance(30.0);
    contact(&rig, TICKET);
    assert!(
        asks(&rig).0,
        "launches that are not overdue hold nothing back"
    );
    rig.clock.advance(450.0);
    rig.launcher.round().unwrap();
    rig
}

#[test]
fn cloud_launch_e2e_no_ticket_is_taken_while_launches_wait_for_a_container() {
    let rig = two_waiting("room-waiting");
    rig.reserve_ticket("T.4");
    let (asked, note) = asks(&rig);
    assert!(!asked, "{note}");
    assert!(note.contains("one of 2 waiting for a container"), "{note}");
    assert_eq!(rig.launcher.followed().len(), 3);

    // The tickets go back 5 minutes later, long before their codes expire, and the failures do
    // not count as a broken environment, since a session runs.
    rig.clock.advance(290.0);
    rig.launcher.round().unwrap();
    assert!(rig.released().is_empty());
    let rig = rig.restart();
    rig.clock.advance(10.0);
    let (asked, note) = asks(&rig);
    let released = rig.released();
    assert_eq!(released.len(), 2, "{released:?}");
    assert!(
        released
            .iter()
            .all(|r| r.reservation_only && r.session.is_some())
    );
    assert!(
        released[0].reason.contains("got no container"),
        "{released:?}"
    );
    assert!(!asked && note.contains("past 1 running sessions"), "{note}");
    assert!(!note.contains("pre-claim"), "{note}");
}

#[test]
fn cloud_launch_e2e_a_launch_past_the_known_number_is_tried_alone_and_raises_it() {
    let rig = two_waiting("room-probe");
    rig.clock.advance(300.0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.released().len(), 2);

    // 15 minutes after the launches were found waiting, one is tried, and no second with it.
    rig.clock.advance(600.0);
    launch(&rig, 4, &["T.4"]);
    assert!(!asks(&rig).0);
    // It starts in time, so the next is tried at once.
    rig.clock.advance(30.0);
    contact(&rig, "T.4");
    assert!(asks(&rig).0);
    launch(&rig, 5, &["T.5"]);
    // This one waits. It is known to be past the number, so it goes back early though alone.
    rig.clock.advance(480.0);
    assert!(!asks(&rig).0);
    rig.clock.advance(300.0);
    let (asked, note) = asks(&rig);
    assert_eq!(rig.released().len(), 3);
    assert!(!asked && note.contains("past 2 running sessions"), "{note}");

    // A session that ends leaves room below the number, which is filled without waiting.
    lock(&rig.hub.status)
        .sessions
        .retain(|open| open.ticket.as_str() != TICKET);
    assert!(asks(&rig).0);
}

/// The hub refuses to give back a ticket whose session made contact after the launcher read the
/// status, and the session is then followed as working.
#[test]
fn cloud_launch_e2e_a_session_that_starts_as_it_is_given_back_keeps_its_ticket() {
    let rig = two_waiting("room-race");
    *lock(&rig.hub.refuse_release) = true;
    rig.clock.advance(300.0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.launcher.followed().len(), 3);
    contact(&rig, "T.2");
    contact(&rig, "T.3");
    rig.launcher.round().unwrap();
    assert!(rig.launcher.followed().iter().all(|s| s.claimed));
}

/// The first contact is when the code was traded, not when the hub claimed the ticket for the
/// session at its launch.
#[test]
fn cloud_launch_e2e_the_first_contact_is_the_trade_of_the_code() {
    let rig = Rig::new("room-contact");
    launch(&rig, 1, &[TICKET]);
    rig.clock.advance(400.0);
    contact(&rig, TICKET);
    let launched = Timestamp::from_millis(START);
    lock(&rig.hub.status).sessions[0].session = Some(session(1));
    lock(&rig.hub.status).sessions[0].since = launched;
    rig.launcher.round().unwrap();
    let followed = rig.launcher.followed();
    assert_eq!(
        followed[0].session,
        CloudSessionId::new(session(1)).unwrap()
    );
    assert_eq!(followed[0].launch.as_ref().unwrap().contact_s, Some(400.0));
}
