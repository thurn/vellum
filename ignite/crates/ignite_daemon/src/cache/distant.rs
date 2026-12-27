//! Fewer requests to a hub that takes about a second to answer each one
//! ([`Hub::is_distant`]), as a cloud session's does.
//!
//! In the day to 6:30 PM Pacific on December 26, 2026, landings waited 10.3 hours for the hub, up
//! from 1.5 hours a day the week before. One cloud landing made 334 requests, some of them 25 in
//! one minute. A gate sent the record of each command, and of each family that the result cache
//! answered, in a request of its own and waited for it. Now the records go to the outbox, and
//! [`send_queued`] sends all that have gathered in one request while the gate goes on.
//!
//! The landing itself ends the session's right to send records, so the daemon sends the landing's
//! waits and whatever is still queued just before it ([`ResultCache::send_before_landing`]).
//! Until December 26, 2026 it sent them when the landing's command ended, the hub refused them,
//! and no cloud landing that succeeded left a record of what it had waited for.
//!
//! A gate also asks for the same results more than once: a family by itself when it decides
//! whether a listing needs a build, and then all families together. So a result that the hub did
//! not have is not asked for again within [`MISS_KEPT_S`]. If another machine stores it
//! meanwhile, the check runs here although it need not have.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use rusqlite::Connection;

use ignite_core::protocol::hub::{CachedResult, Record, ResultKey};
use ignite_core::time::Timestamp;
use ignite_core::traits::Hub;

use super::ResultCache;
use crate::outbox;

/// How long a result that the hub did not have is taken to be missing, in seconds.
const MISS_KEPT_S: f64 = 60.0;

/// How often a cloud session's daemon sends its outbox, and the pause after a failure.
const SEND_EVERY: Duration = Duration::from_secs(5);
const RETRY_AFTER: Duration = Duration::from_secs(30);

/// When the hub last said that it had no result for a key.
#[derive(Default)]
pub(super) struct Misses(Mutex<HashMap<ResultKey, Timestamp>>);

impl ResultCache {
    /// Takes the keys that the hub has just said it lacks out of `missing`, which holds places in
    /// `keys`. A local failure is always asked about, because the hub may hold a newer pass.
    pub(super) fn leave_recent_misses(
        &self,
        keys: &[ResultKey],
        found: &[Option<CachedResult>],
        missing: &mut Vec<usize>,
    ) {
        if !self.hub.is_distant() {
            return;
        }
        let now = self.clock.now();
        let mut misses = self.misses.0.lock().unwrap_or_else(PoisonError::into_inner);
        misses.retain(|_, at| now.seconds_since(*at) < MISS_KEPT_S);
        missing.retain(|&i| found[i].is_some() || !misses.contains_key(&keys[i]));
    }

    pub(super) fn note_misses(&self, asked: &[ResultKey], answers: &[Option<CachedResult>]) {
        if !self.hub.is_distant() {
            return;
        }
        let now = self.clock.now();
        let mut misses = self.misses.0.lock().unwrap_or_else(PoisonError::into_inner);
        for (key, answer) in asked.iter().zip(answers) {
            if answer.is_none() {
                misses.insert(key.clone(), now);
            }
        }
    }

    /// Queues `records` for a distant hub. False when the hub is near, or when they could not be
    /// queued, so that the caller sends them.
    pub(super) fn queue_records(&self, records: &[Record]) -> bool {
        if !self.hub.is_distant() {
            return false;
        }
        let queue = || -> ignite_core::traits::Result<()> {
            let io = |error: rusqlite::Error| ignite_core::traits::Error::Io(error.to_string());
            let mut conn = self.conn();
            let all = conn.transaction().map_err(io)?;
            for record in records {
                outbox::push_record(&all, record, self.clock.now())?;
            }
            all.commit().map_err(io)
        };
        queue()
            .inspect_err(|error| eprintln!("ignite: records were not queued: {error}"))
            .is_ok()
    }
}

/// Held while the outbox is sent, because two senders would send the same entries twice.
static SENDING: Mutex<()> = Mutex::new(());

impl ResultCache {
    /// Sends what is queued for a distant hub now.
    pub(super) fn send_before_landing(&self) {
        if !self.hub.is_distant() {
            return;
        }
        let _sending = SENDING.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(error) = outbox::flush(&self.conn(), self.hub.as_ref()) {
            eprintln!("ignite: records were not sent before the landing: {error}");
        }
    }
}

/// Sends the outbox behind `conn` to `hub` every [`SEND_EVERY`], and once more when the other end
/// of `stop` is dropped. The daemon of a cloud session runs this: it has no heartbeat, whose loop
/// sends a fleet machine's outbox. That daemon ends with the last command it serves, often within
/// seconds, so without the last send a record would wait for the session's next command.
///
/// The first send comes after a pause, because the daemon before this one may still be sending
/// its last records, and two senders would send the same entries twice.
pub(crate) fn send_queued(conn: &Connection, hub: &dyn Hub, stop: &Receiver<()>) {
    let mut pause = SEND_EVERY;
    let mut failing = false;
    loop {
        let last = stop.recv_timeout(pause) != Err(RecvTimeoutError::Timeout);
        let sent = {
            let _sending = SENDING.lock().unwrap_or_else(PoisonError::into_inner);
            outbox::flush(conn, hub)
        };
        if let (Err(error), false) = (&sent, failing) {
            eprintln!("ignite: queued records were not sent, and are tried again: {error}");
        }
        if last {
            return;
        }
        failing = sent.is_err();
        pause = if failing { RETRY_AFTER } else { SEND_EVERY };
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ignite_core::fakes::{FakeClock, FakeHub};
    use ignite_core::protocol::Class;

    use super::*;

    fn cache(hub: &Arc<FakeHub>, clock: &Arc<FakeClock>) -> ResultCache {
        ResultCache::new(
            ignite_store::local::open_in_memory().unwrap(),
            hub.clone(),
            "m-1".parse().unwrap(),
            clock.clone(),
        )
    }

    /// A gate of 30 families that the result cache answers records each of them. Every record was
    /// a request of about a second that the gate waited for.
    #[test]
    fn the_records_of_a_cloud_gate_wait_for_no_request_and_go_together() {
        let hub = Arc::new(FakeHub::default());
        hub.set_distant();
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let cache = cache(&hub, &clock);
        for family in 0..30 {
            let mut record = Record::timing(
                "m-1".parse().unwrap(),
                Class::Land,
                Timestamp::EPOCH,
                "version".to_owned(),
            );
            record.family = Some(format!("family-{family}"));
            assert_eq!(cache.record(&record), None);
        }
        assert!(hub.record_batches().is_empty());

        // A hub that is down for a moment loses none.
        hub.set_unreachable(true);
        outbox::flush(&cache.conn(), hub.as_ref()).unwrap_err();
        hub.set_unreachable(false);
        outbox::flush(&cache.conn(), hub.as_ref()).unwrap();

        assert_eq!(hub.record_batches(), [30]);
        assert!(cache.queued().is_empty());
    }

    #[test]
    fn a_result_the_distant_hub_lacks_is_asked_for_once_a_minute() {
        let key = |check: &str| ResultKey {
            check: check.parse().unwrap(),
            hash: "0".repeat(64).parse().unwrap(),
            platform: None,
        };
        let (a, b) = (key("f:a"), key("f:b"));
        for (distant, asked_again) in [(true, vec![b.clone()]), (false, vec![a.clone(), b.clone()])]
        {
            let hub = Arc::new(FakeHub::default());
            if distant {
                hub.set_distant();
            }
            let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
            let cache = cache(&hub, &clock);
            cache.lookup(std::slice::from_ref(&a));
            clock.advance(59.0);
            cache.lookup(&[a.clone(), b.clone()]);
            assert_eq!(hub.looked_up()[1..], asked_again);
            clock.advance(1.0);
            cache.lookup(std::slice::from_ref(&a));
            assert_eq!(hub.looked_up().last(), Some(&a));
            assert_eq!(hub.looked_up().len(), asked_again.len() + 2);
        }
    }
}
