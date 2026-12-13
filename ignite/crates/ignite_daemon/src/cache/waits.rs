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
            machine: self.machine.clone(),
            ticket: waited.work.ticket.clone(),
            session: waited.work.session.clone(),
            tree: waited.work.tree.clone(),
            verb: "wait".to_owned(),
            class: waited
                .work
                .class
                .unwrap_or(ignite_core::protocol::Class::Agent),
            family: None,
            queued_s: 0.0,
            wall_s: 0.0,
            cpu_s: 0.0,
            instructions: None,
            peak_mb: 0,
            outcome: None,
            commit: None,
            ignite: ignite.to_owned(),
            at: waited.at,
            bytes_freed: None,
            operation_id: self
                .operation_id(waited.work.ticket.as_ref(), waited.work.session.as_ref()),
            build_reason: None,
            build_for: None,
            disk: None,
            compile_units: Vec::new(),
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
            self.record(&Record {
                verb: "disk-sample".to_owned(),
                family: Some(waited.verb.clone()),
                wall_s: waited.at.seconds_since(waited.started).max(0.0),
                peak_mb: container
                    .peak_memory_bytes
                    .map_or(0, |bytes| bytes.div_ceil(1024 * 1024)),
                disk: Some(DiskObservation::Progress {
                    min_free_bytes,
                    total_bytes: container.disk_total_bytes,
                    packs: container.measured.then(|| container.packs.clone()),
                }),
                ..record
            });
        }
    }
}
