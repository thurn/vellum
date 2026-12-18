//! The lease a verifier holds on one train generation while it verifies, attributes a failure
//! or undoes a landing, and how it notices that it no longer holds it.
//!
//! At 9:51 PM Pacific on 2026-12-15 a repair moved train 1 to a new head. The verifier that was
//! attributing the old head's failure had a renewal rejected, logged it, and stopped renewing,
//! but its search went on probing historical commits for the obsolete head for more than an hour.
//! A confirmed loss is now recorded on the claim, and every later probe and write checks it.

use std::sync::{Arc, Mutex, OnceLock, PoisonError, mpsc};

use ignite_core::ids::{Commit, Handle};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Action, Lease, Pin};
use ignite_core::traits::{Error, Result};
use ignite_store::local::{handles, pool};
use rusqlite::Connection;

use super::send;
use crate::server::Context;

// The round runs in a separate process. Its lease may outlive the round, and
// a renewal can come from a worker thread without the round's activity.
const VERIFY_LEASE: &str = "train_verify_lease";

pub(super) struct VerifyNotice {
    pub(super) db: Arc<Mutex<Connection>>,
    pub(super) handle: Handle,
}

impl VerifyNotice {
    pub(super) fn publish(&self, expires: Timestamp) {
        let db = self.db.lock().unwrap_or_else(PoisonError::into_inner);
        let value = serde_json::to_string(&(&self.handle, expires)).expect("round and expiry");
        if let Err(error) = pool::set_setting(&db, VERIFY_LEASE, Some(&value)) {
            eprintln!("ignite: cannot record the train verification lease: {error}");
        }
    }
}

/// A subsequent round at the same head must claim its own lease.
pub(crate) fn verifying(db: &Connection, now: Timestamp) -> Option<Handle> {
    let value = pool::setting(db, VERIFY_LEASE).ok()??;
    let (handle, expires): (Handle, Timestamp) = serde_json::from_str(&value).ok()?;
    if now >= expires {
        return None;
    }
    let row = handles::get(db, handle.as_str()).ok()??;
    (row.verb == crate::tip::ROUND_VERB && row.state == "running").then_some(handle)
}

/// How often a train lease's timer asks the hub whether the lease is still current. Upkeep
/// recut release train 4 on December 16 moments after a round claimed the old generation, and
/// that round ran batches for the retired generation for 19 minutes, until its renewal at half a
/// lease ([`ignite_store::hub::tips::CLAIM_SECONDS`]) failed. No round could verify the new
/// generation meanwhile.
pub(in crate::tip) const CHECK_EVERY: std::time::Duration = std::time::Duration::from_secs(60);

/// A lease is renewed once less than half of a claim is left on it.
fn renewal_due(lease: &Lease, ctx: &Context) -> bool {
    lease.expires_at.seconds_since(ctx.clock.now()) < ignite_store::hub::tips::CLAIM_SECONDS / 2.0
}

pub(in crate::tip) struct Claim {
    lease: Mutex<Lease>,
    notice: Option<VerifyNotice>,
    /// Why the hub no longer honors the lease, once that is certain. Nothing clears it: a lost
    /// lease is never renewed, and the work that held it must claim again.
    lost: OnceLock<String>,
}

impl Claim {
    pub(super) fn new(lease: Lease, notice: Option<VerifyNotice>) -> Self {
        Self {
            lease: Mutex::new(lease),
            notice,
            lost: OnceLock::new(),
        }
    }

    pub(super) fn is_lost(&self) -> bool {
        self.lost.get().is_some()
    }

    /// Renews the lease on a timer while `run` works, and on every tick in between asks the hub
    /// whether the lease is still current ([`Claim::check_current`]). The timer ticks every
    /// `every` or [`CHECK_EVERY`], whichever is sooner. A lease the hub no longer honors ends the
    /// timer, and the work stops at its next request under the lease or check of
    /// [`Claim::require_held`]. An unreachable hub is retried at the next tick until the lease
    /// expires.
    pub(super) fn renewing<T>(
        &self,
        ctx: &Context,
        every: std::time::Duration,
        run: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        std::thread::scope(|threads| {
            let (done, wait) = mpsc::channel::<()>();
            let renewer = self;
            threads.spawn(move || {
                let every = every.min(CHECK_EVERY);
                while let Err(mpsc::RecvTimeoutError::Timeout) = wait.recv_timeout(every) {
                    if let Err(error) = renewer.check_current(ctx) {
                        eprintln!("ignite: train verification lease renewal failed: {error}");
                        if renewer.is_lost() {
                            break;
                        }
                    }
                }
            });
            let result = run();
            drop(done);
            result
        })
    }

    /// Fails only when the hub has refused the lease or it has expired. A hub that cannot be
    /// reached proves nothing, so the work goes on while the lease is still valid.
    pub(in crate::tip) fn require_held(&self, ctx: &Context) -> Result<()> {
        match self.with_lease(ctx, |_| Ok(())) {
            Err(error) if self.is_lost() => Err(error),
            Err(error) => {
                eprintln!("ignite: cannot renew the train lease yet: {error}");
                Ok(())
            }
            Ok(()) => Ok(()),
        }
    }

    /// Renews the lease when renewal is due, as [`Claim::with_lease`] does. Otherwise asks the
    /// hub, without extending the lease, whether it still honors it, and records the loss when
    /// the train has moved to another generation or head, closed, or revoked the lease. The
    /// lease stays locked for the question, so a batch request made meanwhile waits for the
    /// answer and is refused once the lease is lost. A hub that cannot answer, or an older hub
    /// that does not know the question, proves nothing.
    fn check_current(&self, ctx: &Context) -> Result<()> {
        let lease = self.lease.lock().unwrap_or_else(PoisonError::into_inner);
        if self.lost.get().is_none() && !renewal_due(&lease, ctx) {
            let (_, response) = send(ctx, Action::Held(lease.clone()))?;
            let current = response
                .status
                .active
                .is_some_and(|record| record.pin == lease.pin);
            if !current {
                return Err(self.lose("the train is closed or its head or generation changed"));
            }
            if response.lease.as_ref() != Some(&*lease) {
                return Err(self.lose("the hub revoked the lease or gave it to another writer"));
            }
            return Ok(());
        }
        drop(lease);
        self.with_lease(ctx, |_| Ok(()))
    }

    /// A renewal revokes the previous serial. Keep a batch request and
    /// concurrent renewals in order, including those from the claim timer.
    pub(in crate::tip) fn with_lease<T>(
        &self,
        ctx: &Context,
        f: impl FnOnce(Lease) -> Result<T>,
    ) -> Result<T> {
        let mut lease = self.lease.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(reason) = self.lost.get() {
            return Err(Error::Conflict(reason.clone()));
        }
        let now = ctx.clock.now();
        if renewal_due(&lease, ctx) {
            let renewed = match send(ctx, Action::Renew(lease.clone())) {
                Ok((_, reply)) => reply
                    .lease
                    .filter(|new| new.pin == lease.pin && new.writer == ctx.machine)
                    .ok_or_else(|| Error::Conflict("the train lease was not renewed".into())),
                Err(error) => Err(error),
            };
            match renewed {
                Ok(new) => *lease = new,
                // The hub answered and refused: the pin changed or another writer owns it.
                Err(Error::Conflict(reason)) => return Err(self.lose(&reason)),
                Err(error) if lease.expires_at <= now => {
                    return Err(self.lose(&format!("the train lease expired. {error}")));
                }
                Err(error) => return Err(error),
            }
            if let Some(notice) = &self.notice {
                notice.publish(lease.expires_at);
            }
        }
        f(lease.clone())
    }

    fn lose(&self, reason: &str) -> Error {
        let reason = format!("the train lease was lost: {reason}");
        let _ = self.lost.set(reason.clone());
        Error::Conflict(reason)
    }
}

/// Whether the hub has moved the train off `pin`, asked by the tip loop about the round it
/// waits for. Returns the head of the train now active, or `pin`'s head when the train closed
/// or only its generation changed. `None` while `pin` is still active, or when the hub cannot
/// answer, which proves nothing.
///
/// On December 17 and 18 the hub began a new generation while jarvis's round was rerunning
/// `client-platform-test` for the old one. The round's lease timer found the loss within a
/// minute, but the rerun went on to its end, and the new generation's round started 2 to 5
/// minutes after the hub had begun it. The loop runs in the daemon, which owns the round's
/// commands, so it can stop them as soon as it sees the train move.
pub(in crate::tip) fn train_moved(ctx: &Context, pin: &Pin) -> Option<Commit> {
    let (_, response) = send(ctx, Action::Show)
        .inspect_err(|error| eprintln!("ignite: cannot ask the hub about the train: {error}"))
        .ok()?;
    match response.status.active {
        Some(record) if record.pin == *pin => None,
        Some(record) => Some(record.pin.head),
        None => Some(pin.head.clone()),
    }
}

impl crate::tip::TipVerifier {
    /// Whether the hub no longer honors the lease of the train attempt this round verifies.
    pub(in crate::tip) fn train_lease_lost(&self) -> bool {
        self.train.as_ref().is_some_and(|a| a.claim.is_lost())
    }
}
