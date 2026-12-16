//! Repair evidence from accepted native sweep reports.

use crate::{Result, StoreError};
use ignite_core::config::Os;
use ignite_core::ids::{Commit, TicketId};
use ignite_core::tipround::native::{Coverage, Failure};
use rusqlite::Connection;

/// Unresolved verdicts outlive the lease, its latest status and schedule
/// changes. Upkeep can finish filing even if the hub stops after acceptance.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Repair {
    pub platform: Os,
    pub target: Commit,
    pub failure: Failure,
    pub owner: Option<TicketId>,
    pub fix: Option<Commit>,
    pub passed: Option<Commit>,
    /// The failing master the dedicated repair ticket was last open for. A worker who
    /// closes that ticket without landing has judged this failure (for instance, already
    /// fixed on `staging` but not yet promoted), so upkeep reopens it only for a failure
    /// at another master. Rows saved before this field existed read as `None`.
    #[serde(default)]
    pub open_for: Option<Commit>,
}

const REPAIRS: &str = "native_repairs";

pub fn repairs(conn: &Connection) -> Result<Vec<Repair>> {
    Ok(crate::hub::meta::get(conn, REPAIRS)?.unwrap_or_default())
}

pub fn save_repairs(conn: &Connection, rows: &[Repair]) -> Result<()> {
    crate::hub::meta::put(conn, REPAIRS, &rows)
}

pub(super) fn record(
    conn: &Connection,
    row: &mut Coverage,
    target: &Commit,
    failures: &[Failure],
    complete: bool,
) -> Result<()> {
    let mut pending = repairs(conn)?;
    let platform = row.schedule.platform;
    let selected = if row.rotation {
        crate::hub::tip_coverage::rotation::assign(conn, row)?;
        std::mem::take(&mut row.selected)
    } else {
        Vec::new()
    };
    if complete {
        let mut changed = false;
        for repair in &mut pending {
            let check = &repair.failure.key.check;
            if repair.platform == platform
                && check.family() == row.schedule.family
                && (!row.rotation || selected.contains(check))
            {
                repair.passed = Some(target.clone());
                changed = true;
            }
        }
        if !changed {
            return Ok(());
        }
    }
    for failure in failures {
        if row.rotation && !selected.contains(&failure.key.check) {
            return Err(StoreError::Rejected(
                "failure outside native selection".into(),
            ));
        }
        let mut failure = failure.clone();
        failure.output =
            ignite_core::protocol::hub::output_tail(&failure.output).unwrap_or_default();
        let mut next = Repair {
            platform,
            target: target.clone(),
            failure,
            owner: None,
            fix: None,
            passed: None,
            open_for: None,
        };
        if let Some(prior) = pending
            .iter_mut()
            .find(|r| r.platform == platform && r.failure.key.check == next.failure.key.check)
        {
            if prior.target == next.target && prior.failure.key == next.failure.key {
                // A cached retry may have lost the original command's output.
                prior.passed = None;
            } else {
                next.owner.clone_from(&prior.owner);
                *prior = next;
            }
        } else {
            pending.push(next);
        }
    }
    save_repairs(conn, &pending)
}
