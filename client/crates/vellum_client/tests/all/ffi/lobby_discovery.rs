//! End-to-end multiplayer lobby discovery test through `vellum_client_new`.
//!
//! Uses `connect_this_thread_with` with an in-memory mesh so two installed app instances run
//! through `vellum_client_new` -> `surface_live_feed` -> `session::Setup::build_connected`
//! without reaching the network.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::*;
use vellum_client::ffi::{
    VELLUM_BUTTON_PRIMARY, VELLUM_PHASE_DOWN, VELLUM_PHASE_UP, VELLUM_REQUEST_COPY, last_frame,
    vellum_client_pointer,
};
use vellum_client::multiplayer::connect::{Connector, connect_this_thread_with};
use vellum_client::multiplayer::{Endpoint, Guest, Peers, connect, host};
use vellum_client::session::Live;
use vellum_link::{Invite, Link, LinkError, memory};

const WAIT: Duration = Duration::from_secs(30);
const KEY_A: [u8; 32] = [1; 32];
const KEY_B: [u8; 32] = [2; 32];
const RELAY_A: u8 = 0;
const RELAY_B: u8 = 1;

struct HostSlot {
    relay: u8,
    links: Sender<Box<dyn Link>>,
}

/// In-memory switch routing guest dials and lobby probes by peer public key.
#[derive(Default)]
struct Mesh {
    hosts: Mutex<HashMap<[u8; 32], HostSlot>>,
}

impl Mesh {
    fn is_hosting(&self, key: [u8; 32]) -> bool {
        self.hosts.lock().unwrap().contains_key(&key)
    }

    fn open(
        self: &Arc<Self>,
        key: [u8; 32],
        relay: u8,
    ) -> impl Fn(&Path) -> Result<Endpoint, LinkError> + Send + Sync + 'static {
        let mesh = Arc::clone(self);
        move |_: &Path| {
            let (tx, rx) = channel::<Box<dyn Link>>();
            mesh.hosts
                .lock()
                .unwrap()
                .insert(key, HostSlot { relay, links: tx });
            let closed = Arc::new(AtomicBool::new(false));
            let shut = Arc::clone(&closed);
            let rx = Mutex::new(rx);
            let accept = move || -> Result<Box<dyn Link>, LinkError> {
                loop {
                    if shut.load(Ordering::SeqCst) {
                        return Err(LinkError::Closed);
                    }
                    match rx.lock().unwrap().recv_timeout(Duration::from_millis(10)) {
                        Ok(link) => return Ok(link),
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => return Err(LinkError::Closed),
                    }
                }
            };
            let close_mesh = Arc::clone(&mesh);
            Ok(Endpoint {
                invite: Invite { relay, key },
                accept: Box::new(accept),
                close: Box::new(move || {
                    closed.store(true, Ordering::SeqCst);
                    close_mesh.hosts.lock().unwrap().remove(&key);
                }),
            })
        }
    }

    fn dial_peer(
        &self,
        caller_key: [u8; 32],
        target_key: [u8; 32],
    ) -> Result<(Box<dyn Link>, u8), LinkError> {
        let hosts = self.hosts.lock().unwrap();
        let Some(slot) = hosts.get(&target_key) else {
            return Err(LinkError::Closed);
        };
        let (client, server) = memory::pair();
        slot.links
            .send(Box::new(server.with_peer_key(caller_key)))
            .map_err(|_| LinkError::Closed)?;
        Ok((Box::new(client.with_peer_key(target_key)), slot.relay))
    }

    fn connector(self: &Arc<Self>, key: [u8; 32], relay: u8) -> Connector {
        let mesh = Arc::clone(self);
        Arc::new(move |live: Live, data: Option<PathBuf>| {
            let open = mesh.open(key, relay);
            let mesh_for_guest = Arc::clone(&mesh);
            let mesh_for_probe = Arc::clone(&mesh);
            let make = move |data: Option<PathBuf>| {
                let mesh = Arc::clone(&mesh_for_guest);
                Guest::new(
                    String::new(),
                    data,
                    Box::new(move |invite| mesh.dial_peer(key, invite.key).map(|(link, _)| link)),
                )
            };
            let probe = move |peer_key: [u8; 32], _preferred: Option<u8>| {
                mesh_for_probe.dial_peer(key, peer_key)
            };
            connect(live, data, open, make, probe).hosting_timing(
                host::Timing {
                    ping: Duration::from_secs(60),
                    hello: WAIT,
                    retry: Duration::from_millis(20),
                },
                None,
            )
        })
    }
}

struct TestApp {
    app: *mut VellumClient,
    now: u64,
    woke: Receiver<u64>,
    // Kept boxed at a stable address for the wake callback until `vellum_client_close` runs.
    _sender: Box<Sender<u64>>,
}

#[allow(unsafe_code)]
impl TestApp {
    fn start(mesh: &Arc<Mesh>, key: [u8; 32], relay: u8, dir: &Path) -> Self {
        connect_this_thread_with(mesh.connector(key, relay));
        let path = CString::new(dir.to_string_lossy().as_bytes()).expect("no NUL in data path");
        let (sender, woke) = channel::<u64>();
        let sender = Box::new(sender);
        let context = std::ptr::from_ref(&*sender).cast_mut().cast();
        let config = VellumConfig {
            fixture: std::ptr::null(),
            mode: VELLUM_MODE_COMPUTER,
            native_text_entry: 1,
            wake: Some(woken),
            context,
            ..replay_config(&path)
        };
        // SAFETY: `config` and its strings live for the call, and `sender` stays boxed on the
        // heap until after `vellum_client_close` in `Drop`.
        let app = unsafe { vellum_client_new(&raw const config) };
        assert!(!app.is_null(), "vellum_client_new failed to start");
        let mut this = Self {
            app,
            now: 1_000_000_000,
            woke,
            _sender: sender,
        };
        this.woke
            .recv_timeout(WAIT)
            .expect("the start screen's first view wakes the host");
        // SAFETY: `app` is live on this thread.
        unsafe {
            assert_eq!(
                vellum_client_offscreen(this.app, 1280, 720),
                VELLUM_STATUS_OK
            );
        }
        this.frame();
        this
    }

    fn frame(&mut self) {
        self.now += 100_000_000;
        // SAFETY: `app` is live on this thread.
        unsafe { vellum_client_frame(self.app, self.now) };
    }

    fn shows(&self, name: &str) -> bool {
        // SAFETY: `app` is live on this thread.
        unsafe { shows(self.app, name) }
    }

    fn wait_for(&mut self, description: &str, mut predicate: impl FnMut(&Self) -> bool) {
        let deadline = Instant::now() + WAIT;
        loop {
            self.frame();
            if predicate(self) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {description}"
            );
            let _ = self.woke.recv_timeout(Duration::from_millis(20));
        }
    }

    fn click_point(&mut self, x: f32, y: f32) {
        for phase in [VELLUM_PHASE_DOWN, VELLUM_PHASE_UP] {
            // SAFETY: `app` is live on this thread.
            unsafe {
                vellum_client_pointer(
                    self.app,
                    VellumPointer {
                        kind: VELLUM_POINTER_MOUSE,
                        button: VELLUM_BUTTON_PRIMARY,
                        phase,
                        x,
                        y,
                        ..VellumPointer::default()
                    },
                );
            }
        }
        self.frame();
    }

    fn click(&mut self, name: &str) {
        // SAFETY: `app` is live on this thread.
        let visible = unsafe { last_frame(self.app) }.expect("frame rendered");
        let element = visible
            .resolved
            .iter()
            .find(|each| visible.name(each.name) == name)
            .unwrap_or_else(|| panic!("no visible element named {name:?}"));
        let at = (element.corners[0] + element.corners[2]) * 0.5;
        self.click_point(at.x, at.y);
    }

    fn click_in(&mut self, parent_name: &str, child_name: &str) {
        // SAFETY: `app` is live on this thread.
        let visible = unsafe { last_frame(self.app) }.expect("frame rendered");
        let parent = visible
            .resolved
            .iter()
            .find(|each| visible.name(each.name) == parent_name)
            .unwrap_or_else(|| panic!("no visible container named {parent_name:?}"));
        let min_x = parent.corners[0].x.min(parent.corners[2].x);
        let max_x = parent.corners[0].x.max(parent.corners[2].x);
        let min_y = parent.corners[0].y.min(parent.corners[2].y);
        let max_y = parent.corners[0].y.max(parent.corners[2].y);
        let child = visible
            .resolved
            .iter()
            .find(|each| {
                if visible.name(each.name) != child_name {
                    return false;
                }
                let center = (each.corners[0] + each.corners[2]) * 0.5;
                center.x >= min_x && center.x <= max_x && center.y >= min_y && center.y <= max_y
            })
            .unwrap_or_else(|| {
                panic!("no visible element named {child_name:?} inside {parent_name:?}")
            });
        let at = (child.corners[0] + child.corners[2]) * 0.5;
        self.click_point(at.x, at.y);
    }

    fn copy_invite(&mut self) -> String {
        self.click("Copy invite link");
        // SAFETY: `app` is live on this thread.
        let copied = unsafe {
            requests(self.app, |req| {
                (req.kind == VELLUM_REQUEST_COPY && !req.text.is_null())
                    .then(|| CStr::from_ptr(req.text).to_str().unwrap().to_owned())
            })
        };
        copied
            .into_iter()
            .flatten()
            .next()
            .expect("Copy invite link emits VELLUM_REQUEST_COPY")
    }

    fn open_invite(&mut self, invite: &str) {
        let code = CString::new(invite).expect("no NUL in invite");
        // SAFETY: `app` is live on this thread and `code` lives for the call.
        let status = unsafe { vellum_client_invite(self.app, code.as_ptr()) };
        assert_eq!(status, VELLUM_STATUS_OK);
        self.frame();
    }
}

#[allow(unsafe_code)]
impl Drop for TestApp {
    fn drop(&mut self) {
        // SAFETY: `app` came from `vellum_client_new` and is closed once here before `_sender`
        // drops.
        unsafe { vellum_client_close(self.app) };
    }
}

#[test]
fn past_opponents_discover_and_join_open_lobbies_through_vellum_client_new() {
    let _hook = crate::write_failures::hook_lock();
    let mesh = Arc::new(Mesh::default());
    let dir_a = tempfile::tempdir().expect("temp dir for client A");
    let dir_b = tempfile::tempdir().expect("temp dir for client B");

    let mut client_a = TestApp::start(&mesh, KEY_A, RELAY_A, dir_a.path());
    let mut client_b = TestApp::start(&mesh, KEY_B, RELAY_B, dir_b.path());

    // 1. Client A hosts a room and Client B joins via invite link.
    client_a.wait_for("Client A Multiplayer button", |app| {
        app.shows("Multiplayer")
    });
    client_a.click("Multiplayer");
    client_a.wait_for("Client A Host game button", |app| app.shows("Host game"));
    client_a.click("Host game");
    client_a.wait_for("Client A Dandân format button", |app| app.shows("Dandân"));
    client_a.click("Dandân");
    client_a.wait_for("Client A room invite button", |app| {
        mesh.is_hosting(KEY_A) && app.shows("Copy invite link")
    });
    let invite = client_a.copy_invite();

    client_b.wait_for("Client B Multiplayer button", |app| {
        app.shows("Multiplayer")
    });
    client_b.open_invite(&invite);
    client_b.wait_for("Client B Join button", |app| app.shows("Join"));
    client_b.click("Join");

    let deadline = Instant::now() + WAIT;
    loop {
        client_a.frame();
        client_b.frame();
        let a_has_b = Peers::load(dir_a.path()).contains(&KEY_B);
        let b_has_a = Peers::load(dir_b.path()).contains(&KEY_A);
        let b_in_room = client_b.shows("Ready") && !client_b.shows("Host game");
        if a_has_b && b_has_a && b_in_room {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for initial invite join and peers.json (a_has_b={a_has_b}, b_has_a={b_has_a}, b_in_room={b_in_room})"
        );
        std::thread::sleep(Duration::from_millis(20));
    }

    // Client B leaves the room and both apps close so the hosted room shuts down cleanly.
    client_b.click("close");
    client_b.wait_for("Client B back on Multiplayer after leaving", |app| {
        app.shows("Host game")
    });
    drop(client_b);
    drop(client_a);

    let deadline = Instant::now() + WAIT;
    while mesh.is_hosting(KEY_A) {
        assert!(
            Instant::now() < deadline,
            "timed out waiting for Client A's first hosted room to close"
        );
        std::thread::sleep(Duration::from_millis(20));
    }

    // 2. Restart both clients with the same data dirs; Client B hosts a brand-new room (roles swapped).
    let mut client_b = TestApp::start(&mesh, KEY_B, RELAY_B, dir_b.path());
    let mut client_a = TestApp::start(&mesh, KEY_A, RELAY_A, dir_a.path());

    client_b.wait_for("Client B Multiplayer button", |app| {
        app.shows("Multiplayer")
    });
    client_b.click("Multiplayer");
    client_b.wait_for("Client B Host game button", |app| app.shows("Host game"));
    client_b.click("Host game");
    client_b.wait_for("Client B Dandân format button", |app| app.shows("Dandân"));
    client_b.click("Dandân");
    client_b.wait_for("Client B room invite button", |app| {
        mesh.is_hosting(KEY_B) && app.shows("Copy invite link")
    });

    // 3. Client A opens Multiplayer, discovers Client B's lobby automatically, and clicks Join.
    client_a.wait_for("Client A Multiplayer button", |app| {
        app.shows("Multiplayer")
    });
    client_a.click("Multiplayer");
    let deadline = Instant::now() + WAIT;
    loop {
        client_a.frame();
        client_b.frame();
        if client_a.shows("Open game 1") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for Client A to discover Client B's open lobby"
        );
        std::thread::sleep(Duration::from_millis(20));
    }

    client_a.click_in("Open game 1", "Join");
    let deadline = Instant::now() + WAIT;
    loop {
        client_a.frame();
        client_b.frame();
        let a_in_room = client_a.shows("Ready") && !client_a.shows("Host game");
        if a_in_room {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for Client A to join Client B's room from Open games"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}
