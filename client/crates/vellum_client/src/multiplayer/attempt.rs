//! The journal records of each attempt to join a game, on both machines, and of each search
//! for open games. Every record has source `multiplayer`, and the two apps' records of one
//! press of Join carry the same `attempt`, so that two players' bug reports can be read side
//! by side.
//!
//! A record never holds a key, an invite, a player's name or an IP address: a relay is named
//! by its index in `vellum_link_iroh::RELAYS`, and an error's text is masked.

use std::hash::{BuildHasher, RandomState};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use serde_json::{Value, json};
use vellum_link::{LinkError, Route};
use vellum_telemetry::Event;

use crate::app::telemetry::join_finished;
use crate::ffi::library_log::{mask::mask, rate_limits};

/// What the player pressed to join.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Kind {
    /// Join, with an invite.
    #[default]
    Join,
    /// Rejoin or Continue, with the saved invite.
    Rejoin,
    /// A game in the list of open lobbies.
    OpenGame,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Join => "join",
            Kind::Rejoin => "rejoin",
            Kind::OpenGame => "open game",
        }
    }
}

/// How far an attempt has got, in the order the stages are reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Stage {
    Endpoint,
    Relay,
    Dial,
    Stream,
    Hello,
    Welcome,
}

impl Stage {
    fn name(self) -> &'static str {
        match self {
            Stage::Endpoint => "endpoint",
            Stage::Relay => "relay",
            Stage::Dial => "dial",
            Stage::Stream => "stream",
            Stage::Hello => "hello",
            Stage::Welcome => "welcome",
        }
    }
}

/// An error's text as a record holds it.
pub(super) fn text(error: &dyn std::fmt::Display) -> String {
    mask(&error.to_string())
}

fn route_name(route: Route) -> &'static str {
    match route {
        Route::Memory => "memory",
        Route::Local => "local",
        Route::Direct => "direct",
        Route::Relayed => "relayed",
    }
}

fn info(message: &str, data: Value) {
    vellum_session::journal::info("multiplayer", message, data);
}

fn millis(since: Instant) -> u64 {
    u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// The record of a route that changed between direct and relayed.
pub(super) fn route_changed(attempt: Option<&str>, route: Route) {
    info(
        "route changed",
        json!({ "attempt": attempt, "route": route_name(route) }),
    );
}

/// The record of a link that dropped, with why.
pub(super) fn link_dropped(attempt: Option<&str>, error: &LinkError) {
    vellum_session::journal::warn(
        "multiplayer",
        "link dropped",
        json!({ "attempt": attempt, "error": text(error) }),
    );
}

/// The guest's side of one press of Join.
pub struct Attempt {
    id: String,
    kind: Kind,
    /// [`rate_limits`] at the start.
    rate_limits: u64,
    started: Instant,
    progress: Mutex<Progress>,
}

#[derive(Default)]
struct Progress {
    /// The furthest stage any try reached.
    stage: Option<Stage>,
    /// The guest's home relay.
    relay: Option<u8>,
    tries: u32,
    finished: bool,
}

impl Attempt {
    /// A new attempt, which it records as started.
    pub(super) fn start(kind: Kind) -> Self {
        let id = format!("{:08x}", RandomState::new().hash_one(()) as u32);
        info(
            "join started",
            json!({ "attempt": id, "kind": kind.name() }),
        );
        Self {
            id,
            kind,
            rate_limits: rate_limits(),
            started: Instant::now(),
            progress: Mutex::default(),
        }
    }

    fn progress(&self) -> std::sync::MutexGuard<'_, Progress> {
        self.progress.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The eight hex digits that `Hello` carries to the host.
    pub(super) fn id(&self) -> &str {
        &self.id
    }

    /// Counts one more dial of the host.
    pub(super) fn dialing(&self) {
        self.progress().tries += 1;
    }

    /// Records that a try reached `stage`, with the guest's home relay if it has one. Once the
    /// attempt has finished, the redials of a dropped link record nothing.
    pub(super) fn reached(&self, stage: Stage, relay: Option<u8>) {
        let mut progress = self.progress();
        progress.relay = relay.or(progress.relay);
        if progress.finished {
            return;
        }
        progress.stage = progress.stage.max(Some(stage));
        info(
            "join stage",
            json!({
                "attempt": self.id,
                "stage": stage.name(),
                "ms": millis(self.started),
                "relay": progress.relay,
            }),
        );
    }

    /// Records how the attempt ended, in the journal and as `join_finished`. Only the first call records anything.
    pub(super) fn finish(&self, outcome: &str, route: Option<Route>, error: Option<&LinkError>) {
        let mut progress = self.progress();
        if std::mem::replace(&mut progress.finished, true) {
            return;
        }
        let stage = progress.stage.map(Stage::name);
        let ms = millis(self.started);
        join_finished(&Event::JoinFinished {
            kind: self.kind.name().to_owned(),
            outcome: outcome.to_owned(),
            stage: stage.map(str::to_owned),
            ms,
            tries: progress.tries,
            relay: progress.relay,
            route: route.map(route_name).map(str::to_owned),
            throttled: rate_limits() > self.rate_limits,
        });
        let data = json!({
            "attempt": self.id,
            "outcome": outcome,
            "stage": stage,
            "ms": ms,
            "tries": progress.tries,
            "relay": progress.relay,
            "route": route.map(route_name),
            "error": error.map(|error| text(error)),
        });
        info("join finished", data);
    }
}

/// The host's side of one guest's link, from its `Hello` (or the failure to get one) on.
pub(super) struct GuestLink {
    attempt: Option<String>,
    started: Instant,
    relay: Option<u8>,
    stage: Option<Stage>,
}

impl GuestLink {
    /// Records a link accepted at `started`, whose `Hello` named `attempt` and the guest's home
    /// `relay`, or neither when no `Hello` came.
    pub(super) fn accepted(
        started: Instant,
        attempt: Option<String>,
        relay: Option<u8>,
        route: Route,
    ) -> Self {
        // A guest's text is not to be trusted: anything but hex digits is left out.
        let attempt =
            attempt.filter(|id| id.len() == 8 && id.bytes().all(|byte| byte.is_ascii_hexdigit()));
        info(
            "guest accepted",
            json!({
                "attempt": attempt,
                "ms": millis(started),
                "relay": relay,
                "route": route_name(route),
            }),
        );
        Self {
            attempt,
            started,
            relay,
            stage: None,
        }
    }

    pub(super) fn attempt(&self) -> Option<&str> {
        self.attempt.as_deref()
    }

    pub(super) fn reached(&mut self, stage: Stage) {
        self.stage = Some(stage);
        info(
            "guest stage",
            json!({
                "attempt": self.attempt,
                "stage": stage.name(),
                "ms": millis(self.started),
            }),
        );
    }

    pub(super) fn finish(&self, outcome: &str, route: Route, error: Option<&LinkError>) {
        info(
            "guest finished",
            json!({
                "attempt": self.attempt,
                "outcome": outcome,
                "stage": self.stage.map(Stage::name),
                "ms": millis(self.started),
                "relay": self.relay,
                "route": route_name(route),
                "error": error.map(|error| text(error)),
            }),
        );
    }
}

/// What one sweep of the past peers found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Sweep {
    pub peers: usize,
    /// How many of them a connection reached.
    pub reached: usize,
    /// How many of them have a room open with a free seat.
    pub open: usize,
    /// Why connections failed, each text once, in order.
    pub errors: Vec<String>,
}

impl Sweep {
    pub(super) fn record(&self) {
        info(
            "search finished",
            json!({
                "peers": self.peers,
                "reached": self.reached,
                "open": self.open,
                "errors": self.errors,
            }),
        );
    }
}
