//! How far each cloud launch got, and how long each stage took after the reservation.
//!
//! A launch passes these stages: the hub's reservation, the routine launch (the launch turn
//! named the new session, or Codex prewarmed its thread), the ticket prompt's delivery, for a
//! Codex thread the start of its turn (its status first read as running), and the first contact
//! from the worker (its claim of the ticket, a post or a progress report, by the hub's clock).
//! Each followed session keeps the seconds from the reservation to each stage it reached
//! in `cloud-launches.json`, so a restarted daemon still knows them.
//!
//! When the launcher gives back a ticket whose worker never made contact, the reason ends with
//! the last confirmed stage and the elapsed times, so a launch that stalled can be told from one
//! that was slow to set up. For a Codex thread the reason also says what its turn's status was
//! when the ticket was given back: still running (the worker is setting up, or never reached the
//! hub), no turn listed, or unreadable. A turn that completed or failed is given back at once and
//! says so itself. The first contact is written to the daemon's log with each stage's
//! time. Only stage names and durations are reported: never the prompt, the code or anything the
//! provider printed.

use serde::{Deserialize, Serialize};

use ignite_core::protocol::cloud::{CloudSessionStart, OpenCloudSession};
use ignite_core::time::Timestamp;

use super::{CloudLauncher, CodexTurn, Followed};

/// The seconds from a launch's reservation to each later stage it reached.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LaunchTimes {
    /// When the launcher began the launch, just after the hub gave it the reservation.
    pub reserved_at: Timestamp,
    /// Seconds to the routine launch: the launch turn named the session, or Codex prewarmed the
    /// thread.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routine_s: Option<f64>,
    /// Seconds to the ticket prompt's delivery.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_s: Option<f64>,
    /// Seconds to the start of the Codex thread's turn, when its status was read as running
    /// before first contact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_s: Option<f64>,
    /// The start the provider reported for the Codex thread's turn, once the hub has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_started_at: Option<Timestamp>,
    /// Seconds to the worker's first contact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_s: Option<f64>,
}

impl LaunchTimes {
    /// A launch whose reservation the launcher has at `now`.
    pub fn new(now: Timestamp) -> LaunchTimes {
        LaunchTimes {
            reserved_at: now,
            routine_s: None,
            prompt_s: None,
            turn_s: None,
            provider_started_at: None,
            contact_s: None,
        }
    }

    fn since(&self, at: Timestamp) -> f64 {
        at.seconds_since(self.reserved_at).max(0.0)
    }

    /// Records the routine launch at `at`.
    pub fn routine(&mut self, at: Timestamp) {
        self.routine_s = Some(self.since(at));
    }

    /// Records the ticket prompt's delivery at `at`.
    pub fn prompt(&mut self, at: Timestamp) {
        self.prompt_s = Some(self.since(at));
    }

    /// The last stage reached and the seconds to it.
    fn last(&self) -> (&'static str, f64) {
        [
            ("first worker contact", self.contact_s),
            ("Codex turn start", self.turn_s),
            ("prompt delivery", self.prompt_s),
            ("routine launch", self.routine_s),
        ]
        .into_iter()
        .find_map(|(stage, seconds)| Some((stage, seconds?)))
        .unwrap_or(("reservation", 0.0))
    }

    /// `reason`, followed by the last confirmed stage and how long after the reservation it was
    /// reached and the launch is given back at `now`.
    pub fn note(&self, reason: &str, now: Timestamp) -> String {
        let (stage, at) = self.last();
        let total = elapsed(self.since(now));
        if stage == "reservation" {
            return format!(
                "{reason} (last confirmed stage: reservation; given back {total} after it)"
            );
        }
        format!(
            "{reason} (last confirmed stage: {stage}, {} after the reservation; given back {total} \
             after it)",
            elapsed(at)
        )
    }

    /// Each stage reached, with its time, for the daemon's log.
    fn summary(&self) -> String {
        let stage =
            |name: &str, seconds: Option<f64>| seconds.map(|s| format!("{name} at {}", elapsed(s)));
        [
            stage("routine launch", self.routine_s),
            stage("prompt delivery", self.prompt_s),
            stage("Codex turn start", self.turn_s),
            stage("first worker contact", self.contact_s),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
    }
}

/// Whole seconds as minutes and seconds, such as `11m 40s`.
pub fn elapsed(seconds: f64) -> String {
    let whole = seconds.max(0.0).round() as u64;
    format!("{}m {}s", whole / 60, whole % 60)
}

impl CloudLauncher {
    /// Records the worker's first contact with the hub for `session`, once: the earliest of its
    /// trade of the code (or its claim), post and progress report that the hub reports in `open`.
    /// Returns the seconds to it when it records it.
    pub(super) fn note_contact(&self, session: &Followed, open: &OpenCloudSession) -> Option<f64> {
        let times = session.launch.as_ref().filter(|t| t.contact_s.is_none())?;
        let at = [Self::contact(open), open.last_post, open.last_progress]
            .into_iter()
            .flatten()
            .min()?;
        let mut times = times.clone();
        times.contact_s = Some(times.since(at));
        eprintln!(
            "ignite: {}'s cloud worker made contact {} after the reservation ({})",
            session.ticket,
            elapsed(times.since(at)),
            times.summary()
        );
        let contact_s = times.contact_s;
        self.change(session, |s| s.launch = Some(times));
        contact_s
    }

    /// Records, once, that the turn of `session`'s Codex thread is running: at the provider's
    /// start, or else at `now`. Returns the session with that stage.
    pub(super) fn note_turn(
        &self,
        session: &Followed,
        turn: Option<&CodexTurn>,
        now: Timestamp,
    ) -> Followed {
        let mut session = session.clone();
        if let Some(CodexTurn::Running { started_at }) = turn
            && let Some(times) = session.launch.as_mut().filter(|t| t.turn_s.is_none())
        {
            times.turn_s = Some(times.since(started_at.unwrap_or(now)));
            let launch = session.launch.clone();
            self.change(&session, |s| s.launch = launch);
        }
        session
    }

    /// Sends the hub, once, the start the provider reports for the running turn of `session`'s
    /// Codex thread, for the ticket's history. A turn with no reported start sends nothing.
    /// Returns the session with what was sent.
    pub(super) fn note_provider_start(
        &self,
        session: &Followed,
        turn: Option<&CodexTurn>,
    ) -> Followed {
        let mut session = session.clone();
        if let Some(CodexTurn::Running {
            started_at: Some(started_at),
        }) = turn
            && let Some(times) = session.launch.as_mut()
            && times.provider_started_at.is_none()
        {
            let start = CloudSessionStart {
                ticket: session.ticket.clone(),
                session: session.session.clone(),
                started_at: *started_at,
            };
            match self.hub.started(&start) {
                Ok(_) => {
                    times.provider_started_at = Some(*started_at);
                    let launch = session.launch.clone();
                    self.change(&session, |s| s.launch = launch);
                }
                // The next round sends it again.
                Err(error) => eprintln!(
                    "ignite: {}'s turn start was not reported: {error}",
                    session.ticket
                ),
            }
        }
        session
    }

    /// `reason` with the stages `session` reached, when the launcher recorded them, and for a
    /// Codex thread what `turn`, its status as read just now, says about the worker.
    pub(super) fn stage_note(
        &self,
        session: &Followed,
        turn: Option<&CodexTurn>,
        reason: String,
    ) -> String {
        let status = match turn {
            _ if !session.session.is_codex_thread() => None,
            None => Some("the thread's status could not be read"),
            Some(CodexTurn::Idle) => Some("Codex listed no turn for the delivered prompt"),
            Some(CodexTurn::Queued) => Some("Codex reported the turn still queued"),
            Some(CodexTurn::Running { .. }) => Some(
                "Codex reported the turn still running, so the worker was still setting up or \
                 never reached the hub",
            ),
            Some(CodexTurn::Completed { .. } | CodexTurn::Failed { .. }) => None,
        };
        let reason = match status {
            Some(status) => format!("{reason}; {status}"),
            None => reason,
        };
        match &session.launch {
            Some(times) => times.note(&reason, self.now()),
            None => reason,
        }
    }
}
