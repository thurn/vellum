//! The record that a landing leaves at the hub when it ends without landing: why, and which
//! checks refused it (see [`LandRefusal`]).
//!
//! Until December 28, 2026 no record said so. The fleet's landings waited longest between a
//! refused attempt and the next one, and nobody could tell how much of that repaired the change,
//! waited for a failure already on the integration branch, or followed a landing that was cut off.
//!
//! A landing sends the record itself as it ends ([`Records::report_end`]). One whose process died
//! cannot, so the ticket's next landing on the machine sends it ([`Records::report_cut_off`]). A
//! landing that was cut off and never followed by another on that machine leaves no record.

use ignite_core::ids::{Handle, SessionId, TicketId, TreeId};
use ignite_core::protocol::Class;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::{LAND_REFUSAL, LandRefusal, Record};
use ignite_core::time::Timestamp;
use ignite_store::local::handles;

use super::Records;
use crate::land::replies::{REBASE_CONFLICT, REFUSED_FOR, TIP_MOVED, is_conflict};
use crate::land::unanswered::FAILED_AT;
use crate::server::Context;
use crate::steps;

/// Why a landing ended without landing: the family of its record. The hub and the efficiency
/// store keep these words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reason {
    /// The change's own checks or builds failed.
    FailedChecks,
    /// Every failed check fails at the base too.
    BrokenBase,
    Conflict,
    /// The tip moved until the landing gave up.
    MovedTip,
    /// Someone asked it to stop.
    Stopped,
    /// Its process ended before the landing did.
    CutOff,
    /// An emergency pauses landings.
    Emergency,
    /// The hub or the git remote could not be reached.
    Unreachable,
    Other,
}

impl Reason {
    fn as_str(self) -> &'static str {
        match self {
            Self::FailedChecks => "failed-checks",
            Self::BrokenBase => "broken-base",
            Self::Conflict => "conflict",
            Self::MovedTip => "moved-tip",
            Self::Stopped => "stopped",
            Self::CutOff => "cut-off",
            Self::Emergency => "emergency",
            Self::Unreachable => "unreachable",
            Self::Other => "other",
        }
    }

    /// Why the landing that ended with `reply` did not land. `None` when it landed, when there
    /// was nothing to land, and when it was called wrongly.
    fn of(reply: &Reply, refusal: &LandRefusal) -> Option<Self> {
        let flag = |key: &str| {
            let json = reply.json.as_ref();
            json.is_some_and(|json| json[key].as_bool() == Some(true))
        };
        Some(match reply.exit {
            Exit::Success | Exit::Usage | Exit::Running => return None,
            _ if steps::stop_requested() => Self::Stopped,
            Exit::CheckFailed => {
                let at_base = |check| refusal.fails_at_base.contains(check);
                if !refusal.checks.is_empty() && refusal.checks.iter().all(at_base) {
                    Self::BrokenBase
                } else {
                    Self::FailedChecks
                }
            }
            Exit::Conflict if is_conflict(reply) => Self::Conflict,
            Exit::Conflict if flag(TIP_MOVED) => Self::MovedTip,
            Exit::Conflict => Self::Other,
            Exit::Unreachable => Self::Unreachable,
            Exit::Paused => Self::Emergency,
        })
    }
}

/// What `reply` was refused for: the checks it lists for the record, or else the failures it
/// reports, the files its rebase conflicted in and the stage at which it got no answer.
fn checks_of(reply: &Reply) -> LandRefusal {
    let Some(json) = &reply.json else {
        return LandRefusal::default();
    };
    if let Ok(listed) = serde_json::from_value(json[REFUSED_FOR].clone()) {
        return listed;
    }
    let failures = json["failures"].as_array().into_iter().flatten();
    let named = failures.filter_map(|failure| failure["check"].as_str());
    let conflicted = json[REBASE_CONFLICT].as_array().into_iter().flatten();
    let files = conflicted.filter_map(|file| file.as_str());
    LandRefusal {
        checks: named.map(str::to_owned).collect(),
        conflicts: files.map(str::to_owned).collect(),
        stage: json[FAILED_AT].as_str().map(str::to_owned),
        ..LandRefusal::default()
    }
}

/// `refusal` with at most [`LandRefusal::MOST`] checks and conflicted files, and of the checks
/// that fail at the base only the ones it still names.
fn shortened(mut refusal: LandRefusal) -> LandRefusal {
    refusal.checks.truncate(LandRefusal::MOST);
    refusal.conflicts.truncate(LandRefusal::MOST);
    refusal.lints.truncate(LandRefusal::MOST);
    if let Some(stage) = &mut refusal.stage {
        *stage = stage.chars().take(LandRefusal::MOST_CHARS).collect();
    }
    let LandRefusal {
        checks,
        fails_at_base,
        ..
    } = &mut refusal;
    fails_at_base.retain(|check| checks.contains(check));
    refusal
}

/// The landing a record is about.
struct Ended<'a> {
    ticket: &'a TicketId,
    session: Option<SessionId>,
    tree: Option<TreeId>,
    at: Timestamp,
}

impl Records {
    /// Reports the landing running now, which ends with `reply`, if it did not land.
    pub(in crate::land) fn report_end(&self, ctx: &Context, reply: &Reply) {
        let Some(activity) = steps::current() else {
            return;
        };
        let work = activity.work();
        let Some(ticket) = work.ticket else { return };
        if let Some(handle) = activity.handle() {
            self.note_end(&ticket, &handle);
        }
        let mut refusal = checks_of(reply);
        let Some(reason) = Reason::of(reply, &refusal) else {
            return;
        };
        // On December 29, 2026 two landings ended `unreachable` 38 seconds apart, and only the
        // lengths of their waits showed which request had failed. A reply that names no stage
        // still leaves the landing's last step.
        if reason == Reason::Unreachable && refusal.stage.is_none() {
            refusal.stage = activity.view().step;
        }
        let ended = Ended {
            ticket: &ticket,
            session: work.session,
            tree: work.tree,
            at: ctx.clock.now(),
        };
        self.send_refusal(ended, reason, refusal);
    }

    /// Reports the landing `handle` of `ticket`, which never reached its end, now that the next
    /// one starts at `now`.
    pub(in crate::land) fn report_cut_off(
        &self,
        ticket: &TicketId,
        handle: &Handle,
        now: Timestamp,
    ) {
        let Some(hub) = &self.retry else { return };
        let row = handles::get(&hub.cache.conn(), handle.as_str());
        let row = row.ok().flatten();
        if row.as_ref().and_then(|row| row.exit) == Some(Exit::Success as i64) {
            return;
        }
        let stopped = row.as_ref().is_some_and(|row| row.state == "stopped");
        let finished = row.as_ref().and_then(|row| row.finished_at.as_deref());
        let ended = Ended {
            ticket,
            at: finished
                .and_then(|at| Timestamp::parse(at).ok())
                .unwrap_or(now),
            session: (row.as_ref()).and_then(|row| SessionId::new(row.session.clone()?).ok()),
            tree: row.and_then(|row| TreeId::new(row.tree?).ok()),
        };
        let reason = if stopped {
            Reason::Stopped
        } else {
            Reason::CutOff
        };
        self.send_refusal(ended, reason, LandRefusal::default());
    }

    /// Queues the record, so that a landing never waits for the hub to take it.
    fn send_refusal(&self, ended: Ended<'_>, reason: Reason, refusal: LandRefusal) {
        let Some(hub) = &self.retry else { return };
        let operation_id = (hub.cache).operation_id(Some(ended.ticket), ended.session.as_ref());
        let machine = hub.cache.machine().clone();
        let record = Record {
            ticket: Some(ended.ticket.clone()),
            session: ended.session,
            tree: ended.tree,
            verb: LAND_REFUSAL.to_owned(),
            family: Some(reason.as_str().to_owned()),
            operation_id,
            refusal: Some(shortened(refusal)),
            ..Record::timing(machine, Class::Land, ended.at, hub.ignite.clone())
        };
        if let Err(error) = crate::outbox::push_record(&hub.cache.conn(), &record, ended.at) {
            eprintln!(
                "ignite: why the landing of {} was refused was not recorded: {error}",
                ended.ticket
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refused(checks: &[&str], fails_at_base: &[&str]) -> Reply {
        let mut reply = Reply::text(Exit::CheckFailed, "refused");
        reply.json = Some(serde_json::json!({
            (REFUSED_FOR): { "checks": checks, "fails_at_base": fails_at_base },
        }));
        reply
    }

    #[test]
    fn only_failures_that_are_all_at_the_base_make_it_a_broken_base() {
        let reason = |reply: &Reply| Reason::of(reply, &checks_of(reply)).unwrap();
        let both = ["unit:a", "unit:b"];
        assert_eq!(reason(&refused(&both, &both)), Reason::BrokenBase);
        assert_eq!(reason(&refused(&both, &["unit:a"])), Reason::FailedChecks);
        assert_eq!(reason(&refused(&[], &[])), Reason::FailedChecks);
    }

    /// The reply of a recheck lists its failures and no more.
    #[test]
    fn a_reply_without_the_list_names_the_failures_it_reports() {
        let mut reply = Reply::text(Exit::CheckFailed, "refused");
        let failures = serde_json::json!([{ "check": "unit:a", "outcome": "fail" }]);
        reply.json = Some(serde_json::json!({ "failures": failures }));
        assert_eq!(checks_of(&reply).checks, ["unit:a"]);
    }

    #[test]
    fn a_record_without_conflicted_files_still_parses() {
        let older = r#"{"checks":["unit:a"],"fails_at_base":[]}"#;
        let parsed: LandRefusal = serde_json::from_str(older).unwrap();
        assert_eq!(parsed.checks, ["unit:a"]);
        assert!(parsed.conflicts.is_empty());
    }

    #[test]
    fn a_record_keeps_a_bounded_stage_of_a_lost_answer() {
        let error = ignite_core::traits::Error::Unreachable("x".repeat(400));
        let reply = crate::land::unanswered::read(&error, "reading the ticket");
        let refusal = checks_of(&reply);
        assert_eq!(
            Reason::of(&reply, &refusal).unwrap().as_str(),
            "unreachable"
        );
        let stage = shortened(refusal).stage.unwrap();
        assert!(stage.starts_with("reading the ticket: xxx"), "{stage}");
        assert_eq!(stage.len(), LandRefusal::MOST_CHARS);
        let older: LandRefusal = serde_json::from_str(r#"{"checks":[]}"#).unwrap();
        assert_eq!(older.stage, None);
    }

    #[test]
    fn a_record_names_ten_checks_at_most() {
        let checks: Vec<String> = (0..12).map(|n| format!("unit:{n}")).collect();
        let short = shortened(LandRefusal {
            fails_at_base: vec![checks[1].clone(), checks[11].clone()],
            checks,
            ..LandRefusal::default()
        });
        assert_eq!(short.checks.len(), 10);
        assert_eq!(short.fails_at_base, ["unit:1"]);
    }
}
