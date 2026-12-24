//! The iroh link between two endpoints in this process with no direct path: every packet crosses
//! a relay on loopback. Also the endpoint that one app's hosting, joining and searching share.

use std::{
    net::{Ipv4Addr, TcpListener, UdpSocket},
    panic::{self, AssertUnwindSafe},
    sync::{
        Barrier,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

use vellum_link::{Invite, Link, LinkError, Route};
use vellum_link_iroh::{Cancel, Endpoints, Identity, IrohHost, IrohLink, Network, Search};
use vellum_net::Limits;
use vellum_test_relay::TestRelay;

/// Limits that only guard against a hang.
const PATIENT: Limits = Limits::new(30, 30, 60);

/// Join a guest to a host through `relay`, exchange `frames` frames of `size` bytes each way, and
/// check that both ends see the other's key over a relayed route.
fn join_and_exchange(relay: &TestRelay, frames: u8, size: usize) {
    let directory = tempfile::tempdir().unwrap();
    let host_key = Identity::open(directory.path().join("host.key")).unwrap();
    let guest_key = Identity::open(directory.path().join("guest.key")).unwrap();
    let host_public = host_key.public_key();
    let guest_public = guest_key.public_key();
    let (host, invite) = IrohHost::open_on(host_key, relay.network(), PATIENT).unwrap();
    let (mut guest, mut link) = thread::scope(|scope| {
        let accepting = scope.spawn(|| host.accept());
        let guest = IrohLink::connect_on(guest_key, &invite, relay.network(), PATIENT);
        if guest.is_err() {
            // Closing the endpoint ends the host's wait, so a failed dial fails the test.
            host.clone().close().unwrap();
        }
        let link = accepting.join().unwrap();
        (guest.unwrap(), link.unwrap())
    });

    for index in 0..frames {
        let frame = vec![index; size];
        guest.send(&frame).unwrap();
        assert_eq!(link.receive().unwrap(), frame);
        link.send(&frame).unwrap();
        assert_eq!(guest.receive().unwrap(), frame);
    }

    assert_eq!(link.peer().key, Some(guest_public));
    assert_eq!(guest.peer().key, Some(host_public));
    assert_eq!(link.peer().route, Route::Relayed);
    assert_eq!(guest.peer().route, Route::Relayed);
    host.close().unwrap();
}

#[test]
fn a_guest_joins_and_exchanges_frames_through_a_relay_alone() {
    join_and_exchange(&TestRelay::start(), 20, 1024);
}

/// Developer Settings' switch on one device is enough: the other device still has its direct
/// path, and the connection never takes it.
#[test]
fn one_relay_only_end_keeps_the_connection_on_the_relay() {
    let relay = TestRelay::start();
    let Network::RelayOnly(urls) = relay.network() else {
        panic!("the test relay's network has no direct path");
    };
    let (host, guest) = (
        App::on(relay.network()),
        App::on(Network::LoopbackRelays(urls)),
    );
    let (room, invite) = host.host();
    let mut link = guest.connect(&invite).expect("the host answers");
    let mut served = room.accept().expect("the host accepts");
    for _ in 0..20 {
        link.send(b"ping").unwrap();
        assert_eq!(served.receive().unwrap(), b"ping");
        served.send(b"pong").unwrap();
        assert_eq!(link.receive().unwrap(), b"pong");
    }
    assert_eq!(link.peer().route, Route::Relayed);
    assert_eq!(served.peer().route, Route::Relayed);
}

#[test]
fn a_guest_joins_and_exchanges_frames_through_a_throttled_relay() {
    const RATE: u32 = 64 * 1024;
    let started = Instant::now();
    join_and_exchange(&TestRelay::throttled(RATE), 4, 32 * 1024);
    // Each end sends 128 KiB, which the relay takes about two seconds to read. A lower bound
    // cannot fail on a slow machine, and shows that the limit applied.
    assert!(started.elapsed() > Duration::from_secs(1));
}

/// One player's app: its endpoints on the relay, and its key.
struct App {
    endpoints: Endpoints,
    identity: Identity,
    _directory: tempfile::TempDir,
}

impl App {
    fn on(network: Network) -> Self {
        let directory = tempfile::tempdir().unwrap();
        Self {
            endpoints: Endpoints::new(network),
            identity: Identity::open(directory.path().join("identity.key")).unwrap(),
            _directory: directory,
        }
    }

    fn host(&self) -> (IrohHost, Invite) {
        self.endpoints.host(self.identity.clone(), PATIENT).unwrap()
    }

    fn connect(&self, invite: &Invite) -> Result<IrohLink, LinkError> {
        self.endpoints
            .connect(self.identity.clone(), invite, PATIENT)
    }

    fn probe(&self, key: [u8; 32], limits: Limits) -> Result<(IrohLink, u8), LinkError> {
        self.endpoints
            .probe(self.identity.clone(), key, &every_relay(Some(0)), limits)
    }

    /// Join `host`'s room at `invite`, and check that a frame crosses each way.
    fn joins(&self, host: &IrohHost, invite: &Invite) {
        let mut guest = self.connect(invite).expect("the host answers the guest");
        let mut link = host.accept().expect("the host accepts the guest");
        assert_eq!(link.peer().key, Some(self.identity.public_key()));
        guest.send(b"hello").unwrap();
        assert_eq!(link.receive().unwrap(), b"hello");
        link.send(b"welcome").unwrap();
        assert_eq!(guest.receive().unwrap(), b"welcome");
    }
}

/// A search that tries `preferred_relay`, then every other relay.
fn every_relay(preferred_relay: Option<u8>) -> Search {
    Search {
        preferred_relay,
        other_relays: true,
        cancel: Cancel::default(),
    }
}

/// Run `action` while `app` searches for a player who is not there, over and over. Each search
/// ends after a second, and `action` starts once one has ended, so it runs both beside a search
/// and straight after one.
fn while_searching(app: &App, action: impl FnOnce()) {
    let absent = App::on(Network::Loopback(0)).identity.public_key();
    let done = AtomicBool::new(false);
    let (searched, first) = mpsc::channel();
    thread::scope(|scope| {
        scope.spawn(|| {
            // Moved in, so that a panic here ends the wait below.
            let searched = searched;
            while !done.load(Ordering::Acquire) {
                assert!(app.probe(absent, Limits::new(1, 1, 1)).is_err());
                let _ = searched.send(());
            }
        });
        first.recv().expect("the first search ends");
        // The search must also stop when `action` panics, or the scope would never end.
        let result = panic::catch_unwind(AssertUnwindSafe(action));
        done.store(true, Ordering::Release);
        if let Err(panic) = result {
            panic::resume_unwind(panic);
        }
    });
}

#[test]
fn a_guest_joins_while_the_hosts_app_searches_for_an_absent_player() {
    let relay = TestRelay::start();
    let (hosting, joining) = (App::on(relay.network()), App::on(relay.network()));
    let (host, invite) = hosting.host();
    while_searching(&hosting, || joining.joins(&host, &invite));
}

#[test]
fn a_guest_joins_while_its_own_app_searches_for_an_absent_player() {
    let relay = TestRelay::start();
    let (hosting, joining) = (App::on(relay.network()), App::on(relay.network()));
    let (host, invite) = hosting.host();
    while_searching(&joining, || joining.joins(&host, &invite));
}

#[test]
fn a_guest_joins_straight_after_its_own_search_found_the_host() {
    let relay = TestRelay::start();
    let (hosting, joining) = (App::on(relay.network()), App::on(relay.network()));
    let (host, invite) = hosting.host();
    let (mut search, index) = joining.probe(invite.key, PATIENT).unwrap();
    assert_eq!(index, 0);
    let mut answer = host.accept().unwrap();
    search.send(b"lobby?").unwrap();
    assert_eq!(answer.receive().unwrap(), b"lobby?");
    drop(search);
    joining.joins(&host, &invite);
}

#[test]
fn a_search_reports_the_relay_that_reached_the_peer() {
    let relay = TestRelay::start();
    // Nothing answers at the first relay.
    let closed = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let closed = format!("http://{}", closed.local_addr().unwrap());
    let Network::RelayOnly(mut urls) = relay.network() else {
        panic!("the test relay's network has no direct path");
    };
    urls.insert(0, closed);
    let network = Network::RelayOnly(urls);
    let (hosting, joining) = (App::on(network.clone()), App::on(network));
    let (host, invite) = hosting.host();
    assert_eq!(invite.relay, 1);
    assert_eq!(hosting.endpoints.home_relay(&hosting.identity), Some(1));
    // With no preferred relay the search dials through both at once, so the dead one costs it no
    // connect limit.
    let (_search, index) = joining
        .endpoints
        .probe(
            joining.identity.clone(),
            invite.key,
            &every_relay(None),
            PATIENT,
        )
        .unwrap();
    assert_eq!(index, 1);
    host.close().unwrap();
}

#[test]
fn a_room_opened_again_survives_the_late_close_of_the_old_one() {
    let relay = TestRelay::start();
    let (hosting, joining) = (App::on(relay.network()), App::on(relay.network()));
    let (old, first) = hosting.host();
    let mut guest = joining.connect(&first).unwrap();
    let _link = old.accept().unwrap();
    let (new, second) = hosting.host();
    assert_eq!(first, second);

    thread::scope(|scope| {
        let waiting = scope.spawn(|| old.accept().map(|_| ()));
        old.clone().close().unwrap();
        assert_eq!(waiting.join().unwrap(), Err(LinkError::Closed));
    });
    assert_eq!(guest.receive(), Err(LinkError::Closed));
    joining.joins(&new, &second);
}

#[test]
fn an_app_with_no_room_open_refuses_a_guest() {
    let relay = TestRelay::start();
    let (hosting, joining) = (App::on(relay.network()), App::on(relay.network()));
    let (host, invite) = hosting.host();
    host.close().unwrap();
    assert!(hosting.endpoints.is_online(&hosting.identity));
    // An unanswered dial fails with `Io` or `NoRelay` instead.
    let refused = joining.connect(&invite).map(|_| ());
    assert!(matches!(refused, Err(LinkError::Refused(_))), "{refused:?}");
    // The host's app opens a room again, and the guest's app, whose dial failed, joins it.
    let (host, invite) = hosting.host();
    joining.joins(&host, &invite);
}

#[test]
fn a_guest_that_reaches_no_relay_is_told_so() {
    let relay = TestRelay::start();
    let network = relay.network();
    let host = App::on(Network::Loopback(0)).identity.public_key();
    drop(relay);
    let joining = App::on(network);
    let invite = Invite {
        relay: 0,
        key: host,
    };
    let short = Limits::new(1, 1, 5);
    let offline = joining
        .endpoints
        .connect(joining.identity.clone(), &invite, short);
    assert_eq!(offline.map(|_| ()), Err(LinkError::NoRelay));
    assert_eq!(
        joining.probe(host, short).map(|_| ()),
        Err(LinkError::NoRelay)
    );
    let hosted = joining.endpoints.host(joining.identity.clone(), short);
    assert_eq!(hosted.map(|_| ()), Err(LinkError::NoRelay));
}

#[test]
fn two_simultaneous_first_uses_bind_one_endpoint() {
    // On loopback each endpoint has a port of its own, so one port means one endpoint.
    let app = App::on(Network::Loopback(0));
    let together = Barrier::new(2);
    let open = || {
        together.wait();
        app.host().0
    };
    let (first, second) = thread::scope(|scope| {
        let first = scope.spawn(open);
        let second = scope.spawn(open);
        (first.join().unwrap(), second.join().unwrap())
    });
    assert!(first.port().is_some());
    assert_eq!(first.port(), second.port());
}

#[test]
fn dropping_an_apps_endpoints_frees_its_socket_and_threads() {
    let app = App::on(Network::Loopback(0));
    let (host, _invite) = app.host();
    let port = host.port().unwrap();
    host.close().unwrap();
    // Closing the room leaves the endpoint bound for joins and searches.
    assert!(UdpSocket::bind((Ipv4Addr::LOCALHOST, port)).is_err());
    #[cfg(target_os = "linux")]
    assert!(iroh_threads() > 0);
    drop(app);
    UdpSocket::bind((Ipv4Addr::LOCALHOST, port)).expect("the endpoint's socket is closed");
    #[cfg(target_os = "linux")]
    assert_eq!(iroh_threads(), 0);
}

/// How many of this process's threads belong to the link's runtime. Each test runs in a process
/// of its own, so they are this test's.
#[cfg(target_os = "linux")]
fn iroh_threads() -> usize {
    std::fs::read_dir("/proc/self/task")
        .unwrap()
        .filter_map(|task| std::fs::read_to_string(task.unwrap().path().join("comm")).ok())
        .filter(|name| name.starts_with("vellum-iroh"))
        .count()
}
