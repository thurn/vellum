//! The wait and disk records attached to a finished command.

use super::{Record, ResultCache};
use crate::steps::uncovered::{EXPRESS_COMMAND, SHORTEST_S, STEP, express_category};
use crate::steps::waited::{FinishedVerb, between_passes};

impl ResultCache {
    /// Records elapsed time for ticket verbs, including interrupted gates, and preserves the
    /// existing wait records. The full spans overlap builds and checks, so keep them outside
    /// command-cost records.
    pub fn verb_records(self, ignite: String) -> Box<dyn Fn(FinishedVerb) + Send + Sync> {
        Box::new(move |waited| {
            if !waited.goes_on {
                self.record_verb(&waited, &ignite);
            }
            self.record_waits_and_disk(&waited, &ignite);
            if waited.goes_on {
                self.send_before_landing();
            }
        })
    }

    /// Keeps the full span and the command's durable ending. A daemon restart can end an
    /// activity without ending its command, so the ending is optional.
    pub(super) fn record_verb(&self, waited: &FinishedVerb, ignite: &str) {
        if let (Some(ticket), Some(handle)) = (&waited.work.ticket, &waited.handle)
            && matches!(
                waited.verb.as_str(),
                "land" | "check" | "test" | "run" | "sync"
            )
        {
            let ending = ignite_store::local::handles::ending(&self.conn(), handle.as_str())
                .ok()
                .flatten()
                .map(
                    |(state, exit, at)| serde_json::json!({"state": state, "exit": exit, "at": at}),
                );
            self.queue_metrics(
                "verb-timing",
                vec![serde_json::json!({
                    "ticket": ticket,
                    "operation_id": self.operation_id(Some(ticket), waited.work.session.as_ref()),
                    "handle": handle,
                    "session": waited.work.session,
                    "tree": waited.work.tree,
                    "verb": waited.verb,
                    "started": waited.started,
                    "at": waited.at,
                    "wall_s": waited.at.seconds_since(waited.started).max(0.0),
                    "stop_requested": waited.stop_requested,
                    "ending": ending,
                    "ignite": ignite,
                })],
            );
        }
    }

    /// A wait's family names the verb that waited, and its class says whose time that was:
    /// `test:build-slot` in the landing class is a run that verifies a staging failure, which a
    /// landing waits for.
    pub(crate) fn record_waits_and_disk(&self, waited: &FinishedVerb, ignite: &str) {
        use ignite_core::protocol::hub::DiskObservation;

        let record = Record {
            ticket: waited.work.ticket.clone(),
            session: waited.work.session.clone(),
            tree: waited.work.tree.clone(),
            operation_id: self
                .operation_id(waited.work.ticket.as_ref(), waited.work.session.as_ref()),
            ..Record::timing(
                self.machine.clone(),
                waited
                    .work
                    .class
                    .unwrap_or(ignite_core::protocol::Class::Agent),
                waited.at,
                ignite.to_owned(),
            )
        };
        for (cause, seconds) in &waited.by {
            if let Some(intervals) = waited.intervals.get(cause.as_ref()) {
                self.record_intervals(&record, &waited.verb, cause, intervals, *seconds);
                continue;
            }
            let disk = (*cause == "disk-space" && !waited.disk_admissions.is_empty()).then(|| {
                DiskObservation::Wait {
                    admissions: waited.disk_admissions.clone(),
                }
            });
            self.record(&Record {
                family: Some(format!("{}:{cause}", waited.verb)),
                wall_s: *seconds,
                disk,
                waiting_for: waited.details.get(cause.as_ref()).cloned(),
                ..record.clone()
            });
        }
        for refusal in &waited.disk_refusals {
            self.record(&Record {
                verb: "disk-refusal".to_owned(),
                family: Some(waited.verb.clone()),
                disk: Some(refusal.clone()),
                ..record.clone()
            });
        }
        // The verb's wall time and, in a cloud session, its container's peak memory, so the
        // hub can tell which commands of the session's records belong to the verb.
        let container = &waited.container;
        let startup = (waited.verb == "start" && container.measured).then_some(None);
        if let Some(min_free_bytes) = waited.disk_minimum.or(startup) {
            self.record(&record.disk_sample(
                &waited.verb,
                waited.started,
                container.peak_memory_bytes,
                DiskObservation::Progress {
                    min_free_bytes,
                    total_bytes: container.disk_total_bytes,
                    packs: container.measured.then(|| container.packs.clone()),
                },
            ));
        }
    }

    /// Stamp each interval at its own end. The threshold applies to the verb's total,
    /// but sending that total as well would count every request twice.
    fn record_intervals(
        &self,
        record: &Record,
        verb: &str,
        cause: &str,
        intervals: &[crate::steps::waited::WaitInterval],
        total: f64,
    ) {
        let brief = matches!(cause, STEP | "listing") || between_passes(cause);
        let mut remaining = total;
        let mut records = Vec::new();
        for wait in intervals {
            let wall_s = wait.at.seconds_since(wait.started);
            // A landing passes through many steps, listings and locks of a few milliseconds.
            if brief && wall_s < SHORTEST_S {
                remaining -= wall_s;
                continue;
            }
            remaining -= wall_s;
            let mut row = Record {
                family: Some(format!("{verb}:{cause}")),
                at: wait.at,
                wall_s,
                waiting_for: Some(if cause == "hub" {
                    wait.what.clone()
                } else {
                    format!("{wall_s:.0} s: {}", wait.what)
                }),
                ..record.clone()
            };
            if cause == EXPRESS_COMMAND {
                EXPRESS_COMMAND.clone_into(&mut row.verb);
                if let Some(category) = express_category(&wait.what) {
                    row.family = Some(format!("{verb}:{cause}:{category}"));
                }
            }
            records.push(row);
        }
        // An older daemon saved only the total before restarting. Keep that cost
        // separate and identify it as undated.
        if remaining >= 0.0005 {
            records.push(Record {
                family: Some(format!("{verb}:{cause}")),
                wall_s: remaining,
                waiting_for: Some("before daemon restart (interval unknown)".to_owned()),
                ..record.clone()
            });
        }
        if self.queue_records(&records) {
            return;
        }
        // As in the outbox, respect the cloud listener's 200-record limit.
        for batch in records.chunks(200) {
            if self.hub.records(batch).is_err() {
                let conn = self.conn();
                for row in batch {
                    let _ = crate::outbox::push_record(&conn, row, self.clock.now());
                }
            }
        }
    }
}
