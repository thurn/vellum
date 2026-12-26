//! `ignite tell` and check-history reads through [`CloudHub`].

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use ignite_core::ids::CheckName;
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::protocol::hub::{CheckFix, CheckState, CheckStatsReply};
use ignite_core::protocol::tell::{CloudTell, CloudTold};
use ignite_core::traits::{Error, Result};

use super::CloudHub;
use crate::server::{Context, Verb};

/// `ignite tell` in a cloud session: the hub makes the tell, as a fleet machine's daemon makes
/// it (see `ignite_core::protocol::tell`), with the session as the sender.
pub struct CloudTellVerb(pub std::sync::Arc<CloudHub>);

impl Verb for CloudTellVerb {
    fn name(&self) -> &'static str {
        "tell"
    }

    fn run(&self, _ctx: &Context, req: &Request) -> Reply {
        let tell = CloudTell {
            args: req.args.clone(),
        };
        match self.0.tell(&tell) {
            Ok(CloudTold {
                refused: true,
                text,
            }) => Reply::text(Exit::Usage, text),
            Ok(CloudTold { text, .. }) => Reply::text(Exit::Success, text),
            Err(error) => Reply::text(crate::dispatchd::hub_exit(&error), error.to_string()),
        }
    }
}

/// The check history of a cloud session: the fleet's, read through the cloud listener as a
/// fleet machine reads it on the private API (see `crate::checks::sources::HubHistory`).
pub struct CloudHistory(pub std::sync::Arc<CloudHub>);

impl crate::checks::sources::CheckHistory for CloudHistory {
    fn stage_history(&self, family: &str) -> Option<ignite_core::score::shares::StageHistory> {
        self.0
            .get_history(&format!(
                "/checks/stats?family={}&stage_history=1",
                crate::checks::sources::encoded(family)
            ))
            .ok()
    }
    fn states(&self, checks: &BTreeSet<CheckName>) -> Result<BTreeMap<CheckName, CheckState>> {
        crate::checks::sources::read_states(checks, |path| self.0.get_history(path))
    }
    fn retired(&self, family: &str) -> Result<ignite_core::protocol::hub::retired::Page> {
        crate::checks::sources::read_retired(family, |path| self.0.get_history(path))
    }
    fn build_report(&self, _family: &str) -> Result<ignite_core::protocol::builds::BuildReport> {
        Err(Error::Io(
            "Build reports require the private hub listener".to_owned(),
        ))
    }

    fn stats(&self, family: &str) -> Result<CheckStatsReply> {
        self.stats_in(family, &[])
    }

    fn stats_in(&self, family: &str, areas: &[String]) -> Result<CheckStatsReply> {
        let started = Instant::now();
        let budget = self.0.history_budget;
        crate::checks::sources::read_stats(family, areas, None, |path| {
            let left = budget.saturating_sub(started.elapsed());
            if left.is_zero() {
                return Err(Error::Unreachable(format!(
                    "check history for {family} exceeded {} s",
                    budget.as_secs()
                )));
            }
            self.0.get_history_within(path, left)
        })
    }

    fn scoring_timeout(&self) -> std::time::Duration {
        super::HISTORY_TIMEOUT.min(self.0.history_budget)
    }

    fn stats_by(
        &self,
        family: &str,
        areas: &[String],
        deadline: crate::checks::Deadline<'_>,
    ) -> Result<CheckStatsReply> {
        let started = Instant::now();
        let budget = self.0.history_budget;
        crate::checks::sources::read_by(family, areas, deadline, |path, timeout| {
            let left = budget.saturating_sub(started.elapsed());
            if left.is_zero() {
                return Err(Error::Unreachable(format!(
                    "check history for {family} exceeded {} s",
                    budget.as_secs()
                )));
            }
            self.0.get_history_within(path, timeout.min(left))
        })
    }

    fn stats_in_day(
        &self,
        family: &str,
        areas: &[String],
        day: i64,
        platform: Option<ignite_core::config::Os>,
    ) -> Result<CheckStatsReply> {
        let tip = Some((day, platform));
        crate::checks::sources::read_stats(family, areas, tip, |path| self.0.get_history(path))
    }

    fn fix_outcomes(&self, check: &str) -> Result<Vec<CheckFix>> {
        let check = crate::checks::sources::encoded(check);
        self.0.get_history(&format!(
            "/checks/fix-outcomes?include_gate=1&check={check}"
        ))
    }

    fn product_fixes(&self) -> Result<Vec<CheckFix>> {
        self.0.get_history("/checks/fix-outcomes?outcome=product")
    }
}
