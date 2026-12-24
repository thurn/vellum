//! The one place that connects a `Live` session to multiplayer. Every app builds its `Live`
//! through `session::Setup`, which connects it here, so that none can host or join without the
//! others: a `Live` without
//! `hosting_with` refuses `OpenRoom`, and one without `joining_as` refuses `Join` and `Rejoin`,
//! each with `SessionError::Disconnected`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use vellum_link::{Link, LinkError};
use vellum_link_iroh::{Endpoints, Identity, Network, Reached, Search};
use vellum_net::Limits;

use super::attempt::Stage;
use super::discover::ProbeResult;
use super::{Dial, Endpoint, Guest};
use crate::session::Live;

/// `live`, able to host rooms on the endpoint `open` opens, to join games as the guest
/// `make` builds, and to probe past peers with `probe`. `data` is the data folder the guest
/// keeps its `multiplayer/` files in (none when the app has no data folder).
#[must_use]
pub fn connect(
    live: Live,
    data: Option<PathBuf>,
    open: impl Fn(&Path) -> Result<Endpoint, LinkError> + Send + Sync + 'static,
    mut make: impl FnMut(Option<PathBuf>) -> Guest + 'static,
    probe: impl Fn([u8; 32], &Search) -> ProbeResult + Send + Sync + 'static,
) -> Live {
    live.hosting_with(open)
        .joining_as(move || make(data.clone()))
        .probing_with(probe)
}

/// `live`, connected to multiplayer over iroh, the network an installed app uses. With
/// `always_relay` (`Settings::always_relay`) no game takes a direct path.
#[must_use]
pub fn connect_iroh(live: Live, data: Option<PathBuf>, always_relay: bool) -> Live {
    let network = if always_relay {
        Network::relays_only()
    } else {
        Network::Relays
    };
    connect_endpoints(live, data, Arc::new(Endpoints::new(network)))
}

/// `live`, connected to multiplayer over `endpoints`. Hosting, joining and searching for open
/// games share one endpoint, because a relay delivers a key's traffic only to the endpoint that
/// registered with it last.
#[must_use]
pub fn connect_endpoints(live: Live, data: Option<PathBuf>, endpoints: Arc<Endpoints>) -> Live {
    let hosting = Arc::clone(&endpoints);
    let probe = probe_iroh(Arc::clone(&endpoints), data.clone());
    connect(
        live,
        data,
        move |key| open_endpoint(&hosting, key),
        move |data| guest(Arc::clone(&endpoints), data),
        probe,
    )
}

/// What connects a `Live` to multiplayer in place of iroh, as a test sets it.
#[cfg(feature = "tools")]
pub type Connector = std::sync::Arc<dyn Fn(Live, Option<PathBuf>) -> Live + Send + Sync>;

#[cfg(feature = "tools")]
thread_local! {
    /// The connector that apps started on this thread use in place of iroh, if a test set one.
    static CONNECTOR: std::cell::RefCell<Option<Connector>> = const { std::cell::RefCell::new(None) };
}

/// Makes the apps that `app/feeds.rs` starts on this thread from now on connect through
/// `connector` instead of iroh, so that a test of the installed app's construction can host and
/// join over `MemoryLink` without a network. Only the calling thread is affected: other tests in
/// the same process keep iroh.
#[cfg(feature = "tools")]
pub fn connect_this_thread_with(connector: Connector) {
    CONNECTOR.with(|slot| *slot.borrow_mut() = Some(connector));
}

/// How the installed app (`app/feeds.rs`) connects a `Live`: as [`connect_iroh`] does, unless a
/// test on the thread that starts the app chose otherwise with `connect_this_thread_with`. Read
/// on the starting thread, since the session thread that builds the `Live` is a new one.
pub(crate) fn installed_connector(
    always_relay: bool,
) -> impl Fn(Live, Option<PathBuf>) -> Live + Send + 'static {
    #[cfg(feature = "tools")]
    let chosen = CONNECTOR.with(|slot| slot.borrow().clone());
    move |live, data| {
        #[cfg(feature = "tools")]
        if let Some(connector) = &chosen {
            return connector(live, data);
        }
        connect_iroh(live, data, always_relay)
    }
}

/// Opens a room on the one of `endpoints` whose key is kept in the file at `key`
/// (`Identity::open` makes the key if the file is new). Closing the room leaves that endpoint
/// open for joins and searches.
pub fn open_endpoint(endpoints: &Arc<Endpoints>, key: &Path) -> Result<Endpoint, LinkError> {
    let identity = Identity::open(key)?;
    let (host, invite) = endpoints.host(identity.clone(), Limits::MULTIPLAYER)?;
    let watched = Arc::clone(endpoints);
    let accepting = host.clone();
    Ok(Endpoint {
        invite,
        accept: Box::new(move || {
            accepting
                .accept()
                .map(|link| Box::new(link) as Box<dyn Link>)
        }),
        close: Box::new(move || {
            let _ = host.close();
        }),
        online: Box::new(move || !watched.uses_relays() || watched.is_online(&identity)),
    })
}

/// The file name of this install's unified multiplayer identity key under `<data>/multiplayer/`.
pub const IDENTITY_KEY_FILE: &str = "identity.key";

/// Returns `<data>/multiplayer/identity.key`, migrating an existing `<data>/multiplayer/guest.key`
/// into it when `identity.key` does not yet exist so existing installs keep their key.
#[must_use]
pub fn identity_key_path(data: &Path) -> PathBuf {
    let folder = data.join("multiplayer");
    let identity = folder.join(IDENTITY_KEY_FILE);
    if !identity.exists() {
        let legacy = folder.join("guest.key");
        if legacy.exists() {
            let _ = std::fs::create_dir_all(&folder);
            if std::fs::rename(&legacy, &identity).is_err() {
                let _ = std::fs::copy(&legacy, &identity);
            }
        }
    }
    identity
}

/// A guest that dials from `endpoints` with the install's unified identity key,
/// `<data>/multiplayer/identity.key` (migrating any legacy `guest.key`). Without a data folder
/// it has no key file and cannot dial. `Joining` sets its name from the command.
pub fn guest(endpoints: Arc<Endpoints>, data: Option<PathBuf>) -> Guest {
    guest_within(endpoints, data, Limits::MULTIPLAYER)
}

/// [`guest`], whose dials wait on the network as long as `limits` says.
#[must_use]
pub fn guest_within(endpoints: Arc<Endpoints>, data: Option<PathBuf>, limits: Limits) -> Guest {
    let data_for_dial = data.clone();
    let data_for_relay = data.clone();
    let relaying = Arc::clone(&endpoints);
    let home_relay = move || {
        let identity = Identity::open(identity_key_path(data_for_relay.as_ref()?)).ok()?;
        relaying.home_relay(&identity)
    };
    let dial: Dial = Box::new(move |invite, attempt| {
        let data = data_for_dial.as_ref().ok_or(LinkError::Closed)?;
        let key = identity_key_path(data);
        if let Some(folder) = key.parent() {
            std::fs::create_dir_all(folder).map_err(|e| LinkError::Io(e.to_string()))?;
        }
        let report = |reached, relay| {
            let stage = match reached {
                Reached::Endpoint => Stage::Endpoint,
                Reached::Relay => Stage::Relay,
                Reached::Dial => Stage::Dial,
                Reached::Stream => Stage::Stream,
            };
            attempt.reached(stage, relay);
        };
        let identity = Identity::open(&key)?;
        let link = endpoints.connect_reporting(identity, invite, limits, &report)?;
        Ok(Box::new(link) as Box<dyn Link>)
    });
    Guest::new(String::new(), data, dial).with_home_relay(home_relay)
}

/// A peer prober that dials from `endpoints` with `<data>/multiplayer/identity.key` and
/// [`Limits::PROBE`], on the relays that the [`Search`] names.
pub fn probe_iroh(
    endpoints: Arc<Endpoints>,
    data: Option<PathBuf>,
) -> impl Fn([u8; 32], &Search) -> ProbeResult + Send + Sync + 'static {
    move |peer_key, search| {
        let data = data.as_ref().ok_or(LinkError::Closed)?;
        let key = identity_key_path(data);
        if let Some(folder) = key.parent() {
            std::fs::create_dir_all(folder).map_err(|e| LinkError::Io(e.to_string()))?;
        }
        let (link, relay) =
            endpoints.probe(Identity::open(&key)?, peer_key, search, Limits::PROBE)?;
        Ok((Box::new(link) as Box<dyn Link>, relay))
    }
}
