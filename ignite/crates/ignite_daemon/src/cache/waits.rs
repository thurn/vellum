//! The wait and disk records attached to a finished command.

use super::{Record, ResultCache};

impl ResultCache {
    pub(crate) fn record_waits_and_disk(
        &self,
        waited: &crate::steps::waited::FinishedVerb,
        ignite: &str,
    ) {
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
            let disk = (*cause == "disk-space" && !waited.disk_admissions.is_empty()).then(|| {
                DiskObservation::Wait {
                    admissions: waited.disk_admissions.clone(),
                }
            });
            self.record(&Record {
                family: Some(format!("{}:{cause}", waited.verb)),
                wall_s: *seconds,
                disk,
                waiting_for: (*cause == crate::steps::waited::OTHER)
                    .then(|| waited.unrecognized.clone())
                    .flatten(),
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
        if let Some(min_free_bytes) = waited.disk_minimum {
            let container = &waited.container;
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
}
