//! A host whose relay goes away sees the notice once and its room without an invite, and gets the
//! invite back with the relay, over iroh as the installed app connects it
//! (`multiplayer::connect_endpoints`).

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use app_client::command::{OpenRoom, Reply, SessionCommand};
use app_client::{Failure, Input};
use vellum_client::multiplayer::connect_endpoints;
use vellum_client::multiplayer::host::Timing;
use vellum_client::session::{Live, Session};
use vellum_host::Inbox;
use vellum_link_iroh::{Endpoints, Network};
use vellum_protocol::multiplayer::{RoomView, SeatPlayer};
use vellum_shell::{Dirs, Profile};
use vellum_test_relay::TestRelay;

/// Long enough for iroh to find the relay again on a busy machine, and a wrong answer fails
/// rather than hangs.
const WAIT: Duration = Duration::from_secs(60);

/// An app on `network` whose data folder is `data`, and the inputs its client is sent.
fn app(data: &Path, network: Network) -> (Live, Receiver<Input>) {
    let (sender, inputs) = channel();
    let dirs = Dirs::new(data, data.join("logs"), &Profile::default());
    let live = Live::new(Some(dirs), Inbox::new(sender, || true));
    let endpoints = Arc::new(Endpoints::new(network));
    let live = connect_endpoints(live, Some(data.to_owned()), endpoints);
    let timing = Timing {
        lost: Duration::from_millis(500),
        ..Timing::default()
    };
    (live.hosting_timing(timing, None), inputs)
}

/// The first room `wanted` accepts, and how many times the host was told it is unreachable
/// before it.
fn room(inputs: &Receiver<Input>, wanted: impl Fn(&RoomView) -> bool) -> (RoomView, usize) {
    let deadline = Instant::now() + WAIT;
    let mut notices = 0;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match inputs.recv_timeout(left).expect("the room is shown") {
            Input::Room(room) if wanted(&room) => return (room, notices),
            Input::Failure(Failure::HostUnreachable) => notices += 1,
            _ => {}
        }
    }
}

#[test]
fn a_host_that_loses_its_relay_is_told_until_it_is_back() {
    let data = tempfile::tempdir().unwrap();
    let relay = TestRelay::start();
    let (port, network) = (relay.port(), relay.network());
    let (mut host, host_inputs) = app(&data.path().join("host"), network.clone());
    let opened = host.run(SessionCommand::OpenRoom(OpenRoom {
        format: None,
        seats: 2,
        deck: "dimir-hogaak".into(),
        name: "Ada".into(),
    }));
    assert_eq!(opened, Reply::Done(Ok(())));
    let (invited, _) = room(&host_inputs, |room| !room.invite.is_empty());

    drop(relay);
    let (_, notices) = room(&host_inputs, |room| room.invite.is_empty());
    assert_eq!(notices, 1);

    let _relay = TestRelay::start_on(port);
    let (back, notices) = room(&host_inputs, |room| !room.invite.is_empty());
    assert_eq!(notices, 0, "the notice was raised again");
    assert_eq!(back.invite, invited.invite);

    let (mut guest, _guest_inputs) = app(&data.path().join("guest"), network);
    let joined = guest.run(SessionCommand::Join {
        invite: invited.invite,
        name: "Bo".into(),
    });
    assert_eq!(joined, Reply::Done(Ok(())));
    let (_, notices) = room(&host_inputs, |room| {
        matches!(room.seats[1].player, SeatPlayer::Guest { .. })
    });
    assert_eq!(notices, 0, "the notice was raised again");
}
