//! A verifier can restart on the same commit. A prior attempt's late
//! result must not finish the new round or supply an uncached pass to it.

use super::{
    Command, Commit, Connection, Os, Result, State, StoreError, Timestamp, incidents, meta,
};

const SERIAL: &str = "candidate_attempt_serial";

pub(super) fn latest_record(conn: &Connection) -> Result<i64> {
    Ok(
        conn.query_row("SELECT coalesce(max(id),0) FROM records", [], |row| {
            row.get(0)
        })?,
    )
}

impl State {
    pub(super) fn begin(
        &mut self,
        conn: &Connection,
        commit: &Commit,
        platform: Os,
    ) -> Result<u64> {
        self.require_active(commit, platform)?;
        let serial = meta::get::<u64>(conn, SERIAL)?.unwrap_or_default() + 1;
        meta::put(conn, SERIAL, &serial)?;
        self.attempts.insert(platform, serial);
        self.waiting_on_peers.remove(&platform);
        self.uncached_passes.remove(&platform);
        // A new attempt pays again for any checks still missing. Cached hits
        // cost nothing and duplicate requests within one attempt remain idempotent.
        self.reserved.remove(&platform);
        Ok(serial)
    }

    pub(super) fn checked<'a>(&self, command: &'a Command) -> Result<&'a Command> {
        let (serial, request) = match command {
            Command::Attempt { serial, request } => (Some(*serial), request.as_ref()),
            _ => (None, command),
        };
        if serial.is_none()
            && matches!(request, Command::Confirm { waived, nightly, advisories, .. } if !waived.is_empty() || !nightly.is_empty() || !advisories.is_empty())
        {
            return Err(StoreError::Rejected(
                "candidate exceptions require a current verifier attempt".to_owned(),
            ));
        }
        let platform = match request {
            Command::BuildPassed { platform, .. }
            | Command::Probe { platform, .. }
            | Command::Confirm { platform, .. }
            | Command::Restored { platform, .. }
            | Command::Blocked { platform, .. }
            | Command::Defer { platform, .. }
            | Command::Evidence { platform, .. }
            | Command::Waiting { platform, .. }
            | Command::Finished { platform, .. }
            | Command::Harness { platform, .. }
            | Command::Nightly { platform, .. }
            | Command::Reserve { platform, .. } => platform,
            _ if serial.is_none() => return Ok(request),
            _ => {
                return Err(StoreError::Rejected(
                    "this request cannot be part of an attempt".into(),
                ));
            }
        };
        if serial != self.attempts.get(platform).copied()
            || serial.is_none()
                && matches!(request, Command::Nightly { .. } | Command::Harness { .. })
        {
            return Err(StoreError::Rejected(
                "another verifier superseded this attempt".into(),
            ));
        }
        Ok(request)
    }

    /// If a previous watermark is absent from the supplied range, only
    /// Git can distinguish a stale snapshot from a master that passed it.
    pub(super) fn watermark(&self, master: &Commit, history: &[Commit]) -> Option<Commit> {
        [self.status.latest_pending.as_ref(), self.through.as_ref()]
            .into_iter()
            .flatten()
            .find(|sha| {
                *sha != master
                    && !history.contains(sha)
                    && self.last_master.as_ref() != Some(master)
            })
            .cloned()
    }

    pub(super) fn advanced(
        &mut self,
        conn: &Connection,
        watermark: &Commit,
        master: &Commit,
        now: Timestamp,
    ) -> Result<()> {
        if self.through.as_ref() != Some(watermark)
            && self.status.latest_pending.as_ref() != Some(watermark)
        {
            return Err(StoreError::Rejected("the staging watermark changed".into()));
        }
        if self.status.latest_pending.as_ref() == Some(watermark) {
            self.status.latest_pending = None;
            self.status.oldest_pending = None;
            self.status.waiting = 0;
        }
        if incidents::enabled(&self.status.policy) {
            for mut issue in incidents::outstanding(conn)? {
                issue.resolve(conn, now, "Master advanced past the candidate.")?;
            }
        }
        self.through = Some(master.clone());
        self.status.pinned = None;
        self.status.completed.clear();
        self.status.blocked = None;
        self.retry_blocked = false;
        self.retry_platform = None;
        self.attempts.clear();
        self.broken = None;
        self.budget_retry = None;
        self.last_master = Some(master.clone());
        Ok(())
    }
}

impl State {
    /// Reservations predict the cost of work still in flight. A cold build can
    /// exceed that estimate. Before admitting more work, use actual CPU already
    /// consumed as a lower bound, including probes of other commits in the round.
    pub(super) fn observe_costs(&mut self, conn: &Connection) -> Result<()> {
        let Some(last) = self.last_record else {
            return Ok(());
        };
        let (end, seconds): (i64, f64) = conn.query_row(
            "SELECT coalesce(max(id),?1),coalesce(sum(cpu_s) FILTER(
                WHERE class='tip' AND verb IN ('tip','build') AND machine NOT LIKE 'cloud-%'
            ),0.0) FROM records WHERE id>?1",
            [last],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        self.last_record = Some(end);
        self.measured_cpu_s += seconds;
        self.status.reserved_cpu_s = self.status.reserved_cpu_s.max(self.measured_cpu_s);
        Ok(())
    }

    pub(super) fn reserve_probe(
        &mut self,
        conn: &Connection,
        platform: Os,
        checks: &[super::CheckName],
    ) -> Result<super::Reply> {
        let pin = self
            .status
            .pinned
            .as_ref()
            .ok_or_else(|| StoreError::Rejected("there is no active candidate".into()))?;
        self.require_active(pin, platform)?;
        let mut lookup=conn.prepare_cached("SELECT coalesce((SELECT CASE WHEN unit='cpu_s' THEN median ELSE median/?2 END FROM check_costs WHERE check_name=?1),1.0)")?;
        let mut seconds = 0.0;
        for check in checks {
            seconds += lookup
                .query_row(
                    rusqlite::params![check.as_str(), ignite_core::score::BILLIONS_PER_CPU_SECOND],
                    |r| r.get::<_, f64>(0),
                )?
                .max(0.001);
        }
        #[allow(clippy::cast_precision_loss)]
        let limit = self.status.policy.candidate.budget_cpu_minutes as f64 * 60.0;
        if self.status.reserved_cpu_s + seconds > limit {
            let reason = format!(
                "the next probe needs {seconds:.1} CPU seconds beyond the remaining allowance"
            );
            self.status.blocked = Some(reason.clone());
            Ok(super::Reply {
                shortfall: Some(reason),
                ..super::Reply::default()
            })
        } else {
            self.status.reserved_cpu_s += seconds;
            Ok(super::Reply {
                admitted: checks.len(),
                ..super::Reply::default()
            })
        }
    }
}

pub(super) fn validate_writer(
    conn: &Connection,
    machine: &super::MachineId,
    command: &Command,
    policy: &super::Policy,
) -> Result<()> {
    let platform = match command {
        Command::Attempt { .. } => unreachable!("attempts are checked before authorization"),
        Command::BuildPassed { platform, .. }
        | Command::Probe { platform, .. }
        | Command::Confirm { platform, .. }
        | Command::Begin { platform, .. }
        | Command::Advanced { platform, .. }
        | Command::Restored { platform, .. }
        | Command::Blocked { platform, .. }
        | Command::Defer { platform, .. }
        | Command::Evidence { platform, .. }
        | Command::Poll { platform, .. }
        | Command::Waiting { platform, .. }
        | Command::Finished { platform, .. }
        | Command::Harness { platform, .. }
        | Command::Nightly { platform, .. }
        | Command::Reserve { platform, .. } => Some(*platform),
        Command::Urgent { .. } | Command::Recovery | Command::OffBuilds { .. } => None,
    };
    if let Some(os) = platform {
        let registered = crate::hub::fleet::machines(conn)?
            .into_iter()
            .find(|row| row.id == machine.as_str());
        if !registered.is_some_and(|row| {
            row.os == os.as_str()
                && policy
                    .candidate
                    .canonical_hosts
                    .get(&os)
                    .is_some_and(|name| name.eq_ignore_ascii_case(&row.name))
        }) {
            return Err(StoreError::Rejected(format!(
                "{machine} is not the canonical verifier for {os}"
            )));
        }
    }
    Ok(())
}
