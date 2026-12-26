//! The reservations whose launch is not finished, and how a restart of the daemon treats them.
//!
//! The launcher offers the hub room for one launch at a time, and the hub counts every live
//! reservation of the cloud against it, so a reservation that nobody launches blocks every other
//! launch until it lapses. Each one is therefore kept in `cloud-launches.json` from the moment
//! the hub gives it until its session is registered or the hub takes it back, and a daemon
//! settles what it finds there before it asks for work ([`CloudLauncher::settle_reservations`]).
//! A restart for a new release also waits for the launch in progress ([`LaunchDrain`]).

use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use ignite_core::ids::{CloudSessionId, TicketId};
use ignite_core::protocol::cloud::{
    CloudLaunchRequest, CloudProvider, CloudRoutine, CloudSessionRelease, OpenCloudSession,
};
use ignite_core::protocol::hub::Reservation;
use ignite_core::traits::Error;

use super::{CloudLauncher, LaunchTimes, lock};
use crate::server::Drain;

/// A reservation whose launch is not finished, as `cloud-launches.json` keeps it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Held {
    pub(super) reservation: Reservation,
    /// When the hub gave it, and the stages its launch reached.
    pub(super) times: LaunchTimes,
    /// The session the launch turn named and the routine it fired, once it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) launched: Option<(CloudSessionId, CloudRoutine)>,
}

/// Counts the launches in progress, and stops new ones while the daemon restarts.
#[derive(Default)]
pub(super) struct Gate {
    /// Whether a restart has begun, and the launches in progress.
    state: Mutex<(bool, u32)>,
    ended: Condvar,
}

/// One launch in progress, from before the hub is asked until the launch ends.
pub(super) struct Pass<'a>(&'a Gate);

impl Gate {
    /// `None` while the daemon restarts.
    pub(super) fn enter(&self) -> Option<Pass<'_>> {
        let mut state = lock(&self.state);
        if state.0 {
            return None;
        }
        state.1 += 1;
        Some(Pass(self))
    }
}

impl Drop for Pass<'_> {
    fn drop(&mut self) {
        lock(&self.0.state).1 -= 1;
        self.0.ended.notify_all();
    }
}

impl CloudLauncher {
    /// Gives `ticket` back at the hub, with the session started for it, if any. The release
    /// names the ticket's saved-work ref, which the hub records and puts in the note when the
    /// session sent its committed work there before it went silent.
    pub(super) fn give_back(
        &self,
        ticket: &TicketId,
        session: Option<&CloudSessionId>,
        reason: &str,
    ) {
        self.release_cloud_hold(ticket, session, reason, false, None);
    }

    /// Returns the hub's decision, or no decision if it could not confirm the release.
    pub(super) fn release_cloud_hold(
        &self,
        ticket: &TicketId,
        session: Option<&CloudSessionId>,
        reason: &str,
        reservation_only: bool,
        observed: Option<&OpenCloudSession>,
    ) -> Option<bool> {
        let release = CloudSessionRelease {
            ticket: ticket.clone(),
            session: session.cloned(),
            reason: reason.to_owned(),
            reservation_only,
            observed: observed.cloned(),
            saved: (session.is_some() && !reservation_only)
                .then(|| format!("{}{ticket}", self.config.repository.saved_prefix())),
        };
        match self.hub.release(&release) {
            Ok(result) => {
                self.drop_reservation(ticket);
                if result.released {
                    eprintln!("ignite: {ticket} given back from the cloud: {reason}");
                }
                Some(result.released)
            }
            Err(error) => {
                eprintln!("ignite: the cloud's hold on {ticket} was not given back: {error}");
                None
            }
        }
    }

    /// Lets no further launch start.
    pub fn stop_launching(&self) {
        lock(&self.gate.state).0 = true;
    }

    /// Waits up to `within` for the launches in progress. Returns whether all of them ended.
    pub fn wait_for_launches(&self, within: Duration) -> bool {
        let state = lock(&self.gate.state);
        let (state, _) = self
            .gate
            .ended
            .wait_timeout_while(state, within, |(_, launching)| *launching > 0)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.1 == 0
    }

    /// Launches again, after a restart that failed.
    pub fn resume_launching(&self) {
        lock(&self.gate.state).0 = false;
    }

    /// Keeps `reservation` from before anything is done with it.
    pub(super) fn hold_reservation(&self, reservation: &Reservation, times: &LaunchTimes) {
        let held = Held {
            reservation: reservation.clone(),
            times: times.clone(),
            launched: None,
        };
        self.update(|state| {
            state
                .reservations
                .retain(|h| h.reservation.ticket != held.reservation.ticket);
            state.reservations.push(held);
        });
    }

    /// Records the session the launch turn of `ticket`'s reservation named.
    pub(super) fn name_session(
        &self,
        ticket: &TicketId,
        session: &CloudSessionId,
        routine: &CloudRoutine,
        times: &LaunchTimes,
    ) {
        self.update(|state| {
            if let Some(held) = state
                .reservations
                .iter_mut()
                .find(|h| h.reservation.ticket == *ticket)
            {
                held.launched = Some((session.clone(), routine.clone()));
                held.times = times.clone();
            }
        });
    }

    /// Forgets `ticket`'s reservation: its session is registered, or the hub took it back.
    pub(super) fn drop_reservation(&self, ticket: &TicketId) {
        let held = |h: &Held| h.reservation.ticket == *ticket;
        let present = lock(&self.state).reservations.iter().any(held);
        if present {
            self.update(|state| state.reservations.retain(|h| !held(h)));
        }
    }

    /// Settles the reservations an earlier daemon, or a failed give-back, left behind. No launch
    /// is in progress when this runs, since launches run one at a time on the same thread. A
    /// launch whose turn named a session is registered and prompted; any other is given back.
    /// One the hub cannot be reached about stays for the next round.
    pub(super) fn settle_reservations(&self) {
        let Some(_pass) = self.gate.enter() else {
            return;
        };
        let left = lock(&self.state).reservations.clone();
        for held in left {
            let ticket = &held.reservation.ticket;
            let Some((session, routine)) = &held.launched else {
                let reason = "the launcher's daemon restarted before a session was started";
                self.give_back(ticket, None, &held.times.note(reason, self.now()));
                continue;
            };
            // A new code: the one minted before the restart was never written down.
            let request = CloudLaunchRequest {
                ticket: ticket.clone(),
                reservation: held.reservation.code.clone(),
                provider: CloudProvider::Claude,
                session: None,
            };
            let launch = self.hub.launch(&request);
            if matches!(launch, Err(Error::Unreachable(_))) {
                continue;
            }
            // The stopped daemon may have followed the session just before registering it.
            self.update(|state| state.sessions.retain(|s| s.ticket != *ticket));
            match launch {
                Ok(launch) => self.prompt(&launch, session, routine, held.times.clone()),
                Err(error) => {
                    let reason = format!("the session {session} could not be resumed: {error}");
                    let reason = held.times.note(&reason, self.now());
                    self.give_back(ticket, Some(session), &reason);
                }
            }
        }
    }
}

/// What a restart of a daemon that launches cloud sessions waits for: the server's verbs, and
/// the launch in progress, within the same time.
pub struct LaunchDrain {
    pub launcher: Arc<CloudLauncher>,
    pub server: Arc<dyn Drain>,
}

impl Drain for LaunchDrain {
    fn drain(&self, within: Duration) {
        let since = Instant::now();
        self.launcher.stop_launching();
        self.server.drain(within);
        let left = within.saturating_sub(since.elapsed());
        if !self.launcher.wait_for_launches(left) {
            eprintln!("ignite: restarting with a cloud launch still in progress");
        }
    }

    fn undrain(&self) {
        self.launcher.resume_launching();
        self.server.undrain();
    }
}
