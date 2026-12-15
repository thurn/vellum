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
        now: Timestamp,
    ) -> Result<u64> {
        self.require_active(commit, platform)?;
        let idle = self.attempts.contains_key(&platform)
            && self
                .reserved
                .get(&platform)
                .is_none_or(std::collections::BTreeSet::is_empty);
        let serial = meta::get::<u64>(conn, SERIAL)?.unwrap_or_default() + 1;
        meta::put(conn, SERIAL, &serial)?;
        self.attempts.insert(platform, serial);
        self.waiting_on_peers.remove(&platform);
        self.uncached_passes.remove(&platform);
        // A new attempt pays again for any checks still missing. Cached hits
        // cost nothing and duplicate requests within one attempt remain idempotent.
        self.reserved.remove(&platform);
        let spent = self.reserved_by.get(&platform).copied().unwrap_or_default();
        self.attempt_base.insert(platform, spent);
        let unavailable = super::retry::unavailable_platforms(conn, now)?;
        if self.status.policy.train.is_none() {
            self.note_attempt(platform, idle, &unavailable);
        }
        Ok(serial)
    }

    pub(super) fn checked<'a>(&self, command: &'a Command) -> Result<&'a Command> {
        let (serial, request) = match command {
            Command::Attempt { serial, request } => (Some(*serial), request.as_ref()),
            _ => (None, command),
        };
        if matches!(request, Command::Train(_)) {
            return Err(StoreError::Rejected("train commands are disabled".into()));
        }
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
    pub(super) fn reserve_probe(
        &mut self,
        conn: &Connection,
        platform: Os,
        checks: &[super::CheckName],
        now: Timestamp,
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
        let spent = self.reserved_by.get(&platform).copied().unwrap_or_default();
        let unavailable = super::retry::unavailable_platforms(conn, now)?;
        // Verification builds can exhaust the allowance before the first
        // recovery probe. Revert-first bounds the search and preflight
        // attempts separately, but still records their CPU reservations.
        if (self.status.policy.train.is_some() || !self.status.policy.candidate.revert_first)
            && (self.status.reserved_cpu_s + seconds > limit
                || spent + seconds > self.share(platform, &unavailable))
        {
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
            *self.reserved_by.entry(platform).or_default() += seconds;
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
        Command::Attempt { .. } | Command::Train(_) => unreachable!("checked before authorization"),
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
    if let Some(os) = platform
        && canonical(conn, machine, policy)? != os
    {
        return Err(StoreError::Rejected(format!(
            "{machine} is not the canonical verifier for {os}"
        )));
    }
    Ok(())
}

pub(in crate::hub) fn canonical(
    conn: &Connection,
    machine: &super::MachineId,
    policy: &super::Policy,
) -> Result<Os> {
    if let Some((name, os)) = crate::hub::fleet::name_and_os_of(conn, machine.as_str())?
        && conn.query_row(
            "SELECT replaced_by IS NULL AND (?2 IS NULL OR train_version IS ?2) FROM machines WHERE id=?1",
            rusqlite::params![machine.as_str(), policy.train.as_ref().map(|_| ignite_core::tipround::shared::train::VERSION)],
            |row| row.get::<_, bool>(0),
        )?
        && let Some((&platform, _)) = policy
            .candidate
            .canonical_hosts
            .iter()
            .find(|(platform, host)| platform.as_str() == os && host.eq_ignore_ascii_case(&name))
    {
        return Ok(platform);
    }
    Err(StoreError::Rejected(format!(
        "{machine} is not a canonical verifier"
    )))
}
