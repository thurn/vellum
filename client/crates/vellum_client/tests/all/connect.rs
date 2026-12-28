//! An app built as every app builds its session (`session::Setup`, which connects its `Live`
//! through `multiplayer::connect`) opens a room on `SessionCommand::OpenRoom`, and a second app
//! built the same way joins it on `SessionCommand::Join`, over `MemoryLink` in place of iroh. Before the two apps shared that
//! function, the installed app's `Live` was never given hosting or joining, so both commands
//! failed with `SessionError::Disconnected`.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use app_client::Input;
use app_client::command::{OpenRoom, Reply, SessionCommand};
use vellum_client::multiplayer::{Attempt, Endpoint, Guest, connect};
use vellum_client::session::{Session, Setup};
use vellum_host::Inbox;
use vellum_link::{Invite, Link, LinkError, memory};
use vellum_shell::{Dirs, Profile};

const WAIT: Duration = Duration::from_secs(30);

/// The setup of an installed app whose data folder is `data`.
fn app(data: &Path) -> Setup {
    Setup {
        data: Some(Dirs::new(data, data.join("logs"), &Profile::default())),
        ..Setup::default()
    }
}

#[test]
fn an_app_connected_the_way_the_installed_app_is_hosts_and_joins() {
    let data = tempfile::tempdir().unwrap();
    let (links, accepted) = channel::<Box<dyn Link>>();
    let accepted = Arc::new(Mutex::new(accepted));
    let open = move |_: &Path| -> Result<Endpoint, LinkError> {
        let closed = Arc::new(AtomicBool::new(false));
        let (waiting, shut) = (Arc::clone(&accepted), Arc::clone(&closed));
        let accept = move || -> Result<Box<dyn Link>, LinkError> {
            loop {
                if shut.load(Ordering::SeqCst) {
                    return Err(LinkError::Closed);
                }
                match waiting
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_millis(10))
                {
                    Ok(link) => return Ok(link),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return Err(LinkError::Closed),
                }
            }
        };
        Ok(Endpoint {
            invite: Invite {
                relay: 0,
                key: [9; 32],
            },
            accept: Box::new(accept),
            close: Box::new(move || closed.store(true, Ordering::SeqCst)),
            online: Box::new(|| true),
        })
    };
    let (host_sender, host_inputs) = channel();
    let (guest_sender, guest_inputs) = channel();
    let host_data = data.path().join("host");
    let guest_data = data.path().join("guest");
    let mut host =
        app(&host_data).build_connected(Inbox::new(host_sender, || true), |live, data| {
            connect(
                live,
                data,
                open,
                |_| unreachable!("the host does not join"),
                |_, _| Err(LinkError::Closed),
            )
        });
    let mut guest =
        app(&guest_data).build_connected(Inbox::new(guest_sender, || true), |live, data| {
            let join = move |data: Option<PathBuf>| {
                let links = links.clone();
                let dial = move |_: &Invite, _: &Attempt| -> Result<Box<dyn Link>, LinkError> {
                    let (guest, host) = memory::pair();
                    links
                        .send(Box::new(host.with_peer_key([1; 32])))
                        .map_err(|_| LinkError::Closed)?;
                    Ok(Box::new(guest))
                };
                Guest::new(String::new(), data, Box::new(dial))
            };
            connect(
                live,
                data,
                |_| unreachable!("the guest does not host"),
                join,
                |_, _| Err(LinkError::Closed),
            )
        });

    let open = OpenRoom {
        options: vellum_protocol::MatchOptions::default(),
        format: None,
        seats: 2,
        deck: "dimir-hogaak".into(),
        name: "Ada".into(),
    };
    assert!(matches!(
        host.run(SessionCommand::OpenRoom(open)),
        Reply::Done(Ok(()))
    ));
    let invite = wait_invite(&host_inputs);
    let joined = guest.run(SessionCommand::Join {
        invite,
        name: "Bo".into(),
    });
    assert!(matches!(joined, Reply::Done(Ok(()))), "{joined:?}");
    // The guest's client is shown the room once the host has welcomed it.
    wait_invite(&guest_inputs);
}

/// The invite of the first room the app's client is shown.
fn wait_invite(inputs: &Receiver<Input>) -> String {
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match inputs.recv_timeout(left) {
            Ok(Input::Room(room)) if !room.invite.is_empty() => return room.invite,
            Ok(_) => {}
            Err(error) => panic!("the app was never shown the room: {error}"),
        }
    }
}
