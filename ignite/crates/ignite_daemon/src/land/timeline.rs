//! Where a landing's time went, for its reply: each pass that did not land and why it ended,
//! the runs that were cut off, and the last pass.
//!
//! A landing's reply once described only its last gate. On 2026-11-20 a landing of a one-card
//! comment change ran for 13.4 minutes and its reply said "took 28 s": the tip had moved during
//! earlier passes, and five restarts of the daemon into new releases had each cut the landing
//! off and run it again from its start under the same handle, and the reply named none of it.
//! The reply now says how long the landing took since its handle began, and where that time
//! went. Whether an earlier run was cut off is read from what that run saved (see
//! [`super::progress`]). It was once taken from the time between the handle's start and the
//! run's, so every landing reported the 1 to 5 seconds that its verb process took to start.
//!
//! A cloud session's landing comments on its ticket during long release queue waits and after
//! each pass that ends without landing. On 2026-12-18 a cloud landing gated 11 times in 6 hours
//! without landing, and its reply, the only place that said why, never came: the fleet saw only
//! passing records. The comments show why a landing is still running.

use std::sync::Arc;
use std::thread;

use ignite_core::ids::TicketId;
use ignite_core::protocol::client::Reply;
use ignite_core::protocol::tickets::{BatchRequest, Operation};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::TrainId;
use ignite_core::traits::Hub;
use serde_json::{Value, json};

use super::env::LandGate;
use super::progress::{Earlier, NO_VERDICT, Refusal, Resumed, SavedGate};
use super::records::{Records, RetryGap};
use super::{Rebased, line};
use crate::checks::CheckRun;
use crate::checks::verbs::render;
use crate::claim::off_checks::Held;
use crate::server::Context;
use crate::steps;
use crate::steps::uncovered::{STEP, longest_since};

/// The passes a landing has run in this run, and when the landing began.
pub(super) struct Timeline {
    /// When the landing's handle began.
    began: Timestamp,
    /// The seconds from the start of the landing's first run to the start of this one, when an
    /// earlier run under the same handle was cut off.
    cut_off_s: Option<f64>,
    /// The first gate's start, including gates of earlier attempts on this machine.
    first_gate: Option<Timestamp>,
    /// The previous command's final refusal and the start of this command.
    retry: Option<(Refusal, Timestamp)>,
    retry_gap: Option<RetryGap>,
    /// The last gate that an earlier run passed, until this run looks at it.
    saved: Option<SavedGate>,
    /// This run used that gate instead of running its own.
    resumed: bool,
    /// When the pass running now began, once one has.
    pass_began: Option<Timestamp>,
    /// Each pass that ended without landing: its seconds and why it ended.
    ended: Vec<(f64, String)>,
    /// The ticket that a cloud session's landing posts progress to.
    ticket: Option<TicketId>,
    /// How the landing judges the change, which each comment names: [`Mode::ExactTip`] or
    /// [`Mode::ByVerdict`].
    mode: Mode,
    /// What to add to how the landing judges its change when the pass running now is its turn,
    /// or would be if its checks fitted in one (see `super::turn`). Otherwise empty.
    turn: String,
    /// How many checks the pass running now took from an earlier pass or the cache, and how many
    /// it ran, once its gate and its run of the release family passed.
    checked: Option<(u32, u32)>,
    /// The seconds this run spent in the release queue (see `super::queue`).
    queued_s: f64,
    /// What to add to the comment on the pass running now when it waited in that queue first.
    queued: String,
    /// When the present turn in the release queue ends by its limit, until that is reported.
    queue_turn_ends: Option<Timestamp>,
    /// The passes during which a turn in the release queue ended at its limit.
    limited_passes: Vec<usize>,
}

struct Comment {
    hub: Arc<dyn Hub>,
    ticket: TicketId,
    text: String,
}

impl Comment {
    fn post(self) {
        let request = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Comment {
                id: self.ticket.to_string(),
                text: self.text,
            }],
        };
        if let Err(error) = self.hub.batch(&request) {
            eprintln!(
                "ignite: landing progress for {} was not posted: {error}",
                self.ticket
            );
        }
    }
}

/// How a landing judges its change, as its pass comments say. On 2026-12-22 the comments of
/// three card tickets' landings by verdict were read as gates on the exact tip: a pass of a
/// landing by verdict begins with its gate on the branch's own base and goes on to the replay
/// onto the tip, and a later pass rechecks only the replay, which the comments did not say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    /// Every pass gates the change rebased onto the tip (`Landing::land_at`).
    ExactTip,
    /// The change is judged once on its base, and each pass replays it onto the tip and
    /// rechecks only the replay (`Landing::land_by_verdict`).
    ByVerdict,
    TrainRepair(TrainId),
}

impl Mode {
    fn words(self) -> &'static str {
        match self {
            Mode::ExactTip => "gated on the exact tip",
            Mode::ByVerdict => "by verdict",
            Mode::TrainRepair(_) => "gated on the train head",
        }
    }
}

/// The longest steps of a landing, in seconds, that a reply names.
const SHOWN_STEPS: usize = 3;

/// The shortest step that a reply names.
const SHOWN_STEP_S: f64 = 5.0;

/// The longest steps since `from` that no check span or wait explains, such as `40 s taking a
/// landing tree`. Empty when none was long.
fn longest(from: Timestamp) -> String {
    let steps = longest_since(from).into_iter();
    let shown: Vec<_> = steps
        .filter(|(_, seconds)| *seconds >= SHOWN_STEP_S)
        .take(SHOWN_STEPS)
        .map(|(step, seconds)| format!("{seconds:.0} s {step}"))
        .collect();
    shown.join("; ")
}

impl Timeline {
    /// The timeline of a landing of `ticket` whose run begins now.
    pub(super) fn start(
        ctx: &Context,
        gate: &dyn LandGate,
        records: &Records,
        ticket: &TicketId,
        mode: Mode,
    ) -> Timeline {
        let now = ctx.clock.now();
        let handle = steps::current().and_then(|activity| activity.handle());
        let began = handle
            .as_ref()
            .and_then(|handle| gate.began(handle))
            .filter(|began| *began <= now)
            .unwrap_or(now);
        let train = match mode {
            Mode::TrainRepair(train) => Some(train),
            Mode::ExactTip | Mode::ByVerdict => None,
        };
        let (earlier, previous, first_gate) = handle
            .as_ref()
            .map_or_default(|handle| records.begin_run(ticket, handle, now, train));
        let first = earlier.as_ref().map_or(now, |run| run.began);
        let retry_gap = previous
            .as_ref()
            .zip(handle.as_ref())
            .and_then(|(prior, handle)| {
                records.retry_gap(&ctx.machine, ticket, &prior.handle, handle)
            });
        // Without a measured gap, nothing shows that an unfinished command ever ended.
        let previous = previous.filter(|p| retry_gap.is_some() || p.reason != NO_VERDICT);
        let retry = previous.map(|mut refusal| {
            let restarted = if let Some(gap) = &retry_gap {
                refusal.at = gap.from;
                gap.to
            } else {
                began.min(first).max(refusal.at)
            };
            (refusal, restarted)
        });
        let (cut_off_s, saved) = match earlier {
            Some(Earlier { began, gate }) => {
                // Polling the fleet can start another gate in the same verb process.
                let started = steps::current().map_or(now, |a| a.timing().0.min(now));
                let lost = started.seconds_since(began);
                ((lost > 0.0).then_some(lost), gate)
            }
            None => (None, None),
        };
        Timeline {
            began: began.min(first),
            cut_off_s,
            first_gate,
            retry,
            retry_gap,
            saved,
            resumed: false,
            pass_began: None,
            ended: Vec::new(),
            ticket: Some(ticket.clone()),
            mode,
            turn: String::new(),
            checked: None,
            queued_s: 0.0,
            queued: String::new(),
            queue_turn_ends: None,
            limited_passes: Vec::new(),
        }
    }

    /// When the landing began, in its first run if a later one goes on from it.
    pub(super) fn began(&self) -> Timestamp {
        self.began
    }

    pub(super) fn start_gate(&mut self, ctx: &Context, records: &Records) {
        if self.first_gate.is_none() {
            let now = ctx.clock.now();
            self.first_gate = Some(now);
            if let Some(ticket) = &self.ticket {
                records.note_first_gate(ticket, now);
            }
        }
    }

    /// The gate that an earlier run of this landing passed for exactly the commit `at`, with the
    /// held checks `off`, for this run to use instead of running it again. It is offered once:
    /// a later pass of this run has its own gates to go on from.
    pub(super) fn saved_gate(
        &mut self,
        ctx: &Context,
        at: &Rebased,
        off: &Held,
    ) -> Option<Resumed> {
        let resumed = self.saved.take()?.resume(ctx, at, off)?;
        self.resumed = true;
        steps::step("going on from the gate that an earlier run of this landing passed");
        Some(resumed)
    }

    /// A new pass begins. The one before it, if any, ended without landing because of `cause`.
    /// An empty `cause` while a pass runs continues that pass: a landing by verdict begins its
    /// pass at its gate, and the same pass goes on to the push.
    pub(super) fn next_pass(&mut self, ctx: &Context, cause: &str) {
        let now = ctx.clock.now();
        if let Some(began) = self.pass_began {
            if cause.is_empty() {
                return;
            }
            let seconds = now.seconds_since(began).max(0.0);
            self.ended.push((seconds, cause.to_owned()));
            if self.queue_turn_ends.is_some_and(|until| now >= until) {
                self.queue_turn_ends = None;
                self.limited_passes.push(self.ended.len());
            }
            self.post_pass(ctx, seconds, cause, &longest(began));
        }
        self.pass_began = Some(now);
        self.turn.clear();
        self.queued.clear();
        self.checked = None;
    }

    /// Reports the current wait without updating the completed queue time.
    pub(super) fn waiting_in_queue(&self, ctx: &Context, seconds: f64, step: &str) {
        let Some(comment) = self.comment(ctx, |handle| {
            format!("Landing{handle} has waited {seconds:.0} s in {step}.")
        }) else {
            return;
        };
        // A slow comment request could otherwise keep the landing from renewing its queue place.
        if let Err(error) = thread::Builder::new()
            .name("ignite-queue-progress".to_owned())
            .spawn(|| comment.post())
        {
            eprintln!("ignite: could not start the release queue progress report: {error}");
        }
    }

    /// The pass running now first waited `seconds` in the release queue, for the landings
    /// `waited_for`. The pass begins now, so that its time is that of its own work.
    pub(super) fn queued(&mut self, ctx: &Context, seconds: f64, waited_for: &[String]) {
        self.pass_began = Some(ctx.clock.now());
        self.queued_s += seconds;
        let of = if waited_for.is_empty() {
            String::new()
        } else {
            format!(" for the landing of {}", waited_for.join(", then of "))
        };
        self.queued = format!(", after {seconds:.0} s in the release queue{of}");
    }

    /// The landing has its turn in the release queue, which ends by its limit at `until`.
    pub(super) fn holds_queue_until(&mut self, until: Timestamp) {
        self.queue_turn_ends = Some(until);
    }

    /// The landing no longer has its turn. Before the limit, something else ended it.
    pub(super) fn leaves_queue(&mut self, now: Timestamp) {
        self.queue_turn_ends.take_if(|until| now < *until);
    }

    /// The pass running now passed its checks: `reused` with an earlier result, `ran` afresh.
    /// Its comment says so if it does not land, which shows what the moved tip made it repeat.
    /// An express run judges no checks.
    pub(super) fn checked(&mut self, run: &CheckRun) {
        let counts = (run.from_cache, run.ran);
        self.checked = (counts != (0, 0)).then_some(counts);
    }

    /// The pass running now is the landing's turn, which its comment says if it does not land.
    pub(super) fn takes_turn(&mut self) {
        ", in this landing's turn".clone_into(&mut self.turn);
    }

    /// The pass running now gave its turn back before its checks and goes on without one.
    pub(super) fn gives_turn_back(&mut self) {
        ", without its turn, given back for a protected landing".clone_into(&mut self.turn);
    }

    /// The pass running now would be the landing's turn, but a turn lasts `limit_s` at most, and
    /// the checks of one took `seconds` the last time. Without `seconds`, the landing's last turn
    /// was cut off at that limit and its checks have not been timed since.
    pub(super) fn forgoes_turn(&mut self, seconds: Option<f64>, limit_s: f64) {
        let last = match self.mode {
            Mode::ExactTip | Mode::TrainRepair(_) => "the last pass over the same families",
            Mode::ByVerdict => "the checks it still has to run last",
        };
        let why = seconds.map_or_else(
            || "its last one was cut off".to_owned(),
            |seconds| format!("{last} took {seconds:.0} s"),
        );
        self.turn =
            format!(", without a turn, because {why} and a turn lasts at most {limit_s:.0} s");
    }

    /// Prepares a progress comment for a cloud session. Fleet landings show in `ignite status`.
    fn comment(&self, ctx: &Context, describe: impl FnOnce(&str) -> String) -> Option<Comment> {
        let ticket = self
            .ticket
            .as_ref()
            .filter(|_| super::publish::is_cloud(ctx))?;
        let handle = steps::current()
            .and_then(|activity| activity.handle())
            .map_or_else(String::new, |handle| format!(" ({handle})"));
        Some(Comment {
            hub: ctx.hub.clone(),
            ticket: ticket.clone(),
            text: describe(&handle),
        })
    }

    /// Posts the pass that just ended as a comment on the ticket.
    fn post_pass(&self, ctx: &Context, seconds: f64, cause: &str, steps: &str) {
        let pass = self.ended.len();
        let limit = if self.limited_passes.last() == Some(&pass) {
            limit_ended()
        } else {
            String::new()
        };
        if let Some(comment) = self.comment(ctx, |handle| {
            format!(
                "Landing{handle} pass {pass} ({}{}{}) took {seconds:.0} s and ended without landing: \
                 {cause}. {limit}{}{}Pass {} starts now.",
                self.mode.words(),
                self.turn,
                self.queued,
                self.checked
                    .map_or_else(String::new, |(reused, ran)| format!(
                        "It reused {reused} check results and ran {ran} checks. "
                    )),
                if steps.is_empty() {
                    String::new()
                } else {
                    format!("Its longest steps outside checks and waits: {steps}. ")
                },
                pass + 1
            )
        }) {
            comment.post();
        }
    }

    /// The lines for the turns in the release queue that the limit ended, as of `now`.
    fn limit_lines(&self, now: Timestamp) -> impl Iterator<Item = (String, String)> + '_ {
        let running = self
            .queue_turn_ends
            .filter(|until| now >= *until)
            .map(|_| self.ended.len() + 1);
        self.limited_passes
            .iter()
            .copied()
            .chain(running)
            .map(|pass| {
                line(
                    "queue",
                    format!("in pass {pass}: {}", limit_ended().trim_end()),
                )
            })
    }

    /// The lines that account for the landing's time up to `now`, given that the last pass's
    /// gate, or express run, took `gate_s` seconds.
    pub(super) fn lines(&self, now: Timestamp, gate_s: f64) -> Vec<(String, String)> {
        let total = now.seconds_since(self.began).max(0.0);
        let earlier: f64 = self.ended.iter().map(|(seconds, _)| seconds).sum();
        let last = self
            .pass_began
            .map_or(0.0, |began| now.seconds_since(began).max(0.0));
        let mut lines = Vec::new();
        for (index, (seconds, cause)) in self.ended.iter().enumerate() {
            lines.push(line(
                "pass",
                format!("{} took {seconds:.0} s and ended: {cause}", index + 1),
            ));
        }
        if let Some((prior, restarted)) = &self.retry {
            let gap = restarted.seconds_since(prior.at);
            let checks = prior
                .checks
                .iter()
                .map(ignite_core::ids::CheckName::as_str)
                .collect::<Vec<_>>()
                .join(", ");
            let checks = if checks.is_empty() {
                checks
            } else {
                format!(" for {checks}")
            };
            let breakdown = self.retry_gap.as_ref().map_or_else(String::new, |gap| {
                let commands = gap.by_command_words();
                let commands = if commands.is_empty() {
                    commands
                } else {
                    format!(" ({commands})")
                };
                format!(
                    ". Repair commands occupied {:.0} s{commands}, with {:.0} s unattributed",
                    gap.repair_s, gap.unattributed_s
                )
            });
            let ended = if prior.reason == NO_VERDICT {
                "ended without a verdict".to_owned()
            } else {
                format!("was refused{checks} ({})", prior.reason)
            };
            lines.push(line(
                "retry",
                format!(
                    "this command started {gap:.0} s after {} {ended}{breakdown}",
                    prior.handle
                ),
            ));
        }
        if self.resumed {
            lines.push(line(
                "resumed",
                "from the gate that an earlier run of this landing passed, without running it again",
            ));
        }
        lines.extend(self.limit_lines(now));
        let mut parts = Vec::new();
        if let Some(cut_off) = self.cut_off_s {
            parts.push(format!("{cut_off:.0} s in earlier runs that were cut off"));
        }
        if self.queued_s > 0.0 {
            parts.push(format!("{:.0} s in the release queue", self.queued_s));
        }
        if !self.ended.is_empty() {
            let passes = if self.ended.len() == 1 {
                "pass"
            } else {
                "passes"
            };
            parts.push(format!(
                "{earlier:.0} s in the {} {passes} before it",
                self.ended.len()
            ));
        }
        parts.push(format!(
            "{last:.0} s in pass {} ({gate_s:.0} s gating, {:.0} s in its other steps: \
             {}rebasing, formatting, the lease, the push)",
            self.ended.len() + 1,
            (last - gate_s).max(0.0),
            match self.mode {
                Mode::ExactTip | Mode::TrainRepair(_) => "",
                Mode::ByVerdict => "rechecking the replay, ",
            }
        ));
        lines.push(line(
            "landing",
            format!("took {total:.0} s: {}", parts.join(", ")),
        ));
        let steps = longest(self.began);
        if !steps.is_empty() {
            lines.push(line("steps", format!("outside checks and waits: {steps}")));
        }
        lines
    }

    /// The same account as JSON.
    pub(super) fn json(&self, now: Timestamp) -> Value {
        let mut waits = steps::current().map_or_default(|activity| activity.wait_intervals());
        json!({
            "started_at": self.began,
            "at": now,
            "train": match self.mode {
                Mode::TrainRepair(train) => Some(train),
                Mode::ExactTip | Mode::ByVerdict => None,
            },
            "took_s": now.seconds_since(self.began).max(0.0),
            "release_queue_s": self.queued_s,
            "cut_off_s": self.cut_off_s.unwrap_or(0.0),
            "hub_waits": waits.remove("hub").unwrap_or_default(),
            "core_waits": waits.remove("cores").unwrap_or_default(),
            "shared_build_waits": waits.remove("shared-build").unwrap_or_default(),
            "step_times": waits.remove(STEP).unwrap_or_default(),
            "interruptions": waits.remove(steps::uncovered::INTERRUPTED).unwrap_or_default(),
            "first_gate_at": self.first_gate,
            "retry": self.retry.as_ref().map(|(prior, restarted)| json!({
                "refusal": prior,
                "resumed_at": restarted,
                "gap_s": restarted.seconds_since(prior.at),
                "breakdown": self.retry_gap,
            })),
            "resumed": self.resumed,
            "passes": self.ended.iter().map(|(seconds, cause)| json!({
                "took_s": seconds, "ended": cause,
            })).chain(std::iter::once(json!({
                "took_s": self.pass_began.map_or(0.0, |b| now.seconds_since(b).max(0.0)),
            }))).collect::<Vec<_>>(),
        })
    }

    /// `reply`, a refusal at `now`, with the account inserted before its `rerun` or `next` line
    /// and added to its JSON.
    pub(super) fn onto(&self, now: Timestamp, mut reply: Reply, gate_s: f64) -> Reply {
        let added = render(&self.lines(now, gate_s));
        let at = ["rerun ", "next "]
            .iter()
            .filter_map(|label| {
                reply
                    .text
                    .match_indices(&format!("\n{label}"))
                    .next()
                    .map(|(at, _)| at + 1)
            })
            .min()
            .unwrap_or(reply.text.len());
        reply.text.insert_str(at, &added);
        if matches!(self.mode, Mode::TrainRepair(_)) && reply.json.is_none() {
            reply.json = Some(json!({}));
        }
        if let Some(Value::Object(fields)) = reply.json.as_mut() {
            fields.insert("landing".to_owned(), self.json(now));
        }
        reply
    }
}

/// Fleet polling can finish after the last gate built its reply. Take the actual wait
/// intervals here, once, whether the fleet answered, timed out or sent the change back.
pub(super) fn with_waits(mut reply: Reply, now: Timestamp) -> Reply {
    if let Some(landing) = reply
        .json
        .as_mut()
        .and_then(|j| j.get_mut("landing")?.as_object_mut())
    {
        if let Some(first) = landing
            .get("first_gate_at")
            .and_then(Value::as_str)
            .and_then(|at| Timestamp::parse(at).ok())
        {
            landing.insert(
                "since_first_gate_s".into(),
                json!(now.seconds_since(first).max(0.0)),
            );
        }
        let mut waits = steps::current().map_or_default(|a| a.wait_intervals());
        let verification = waits.remove("verification").unwrap_or_default();
        let seconds: f64 = verification
            .iter()
            .map(|w| w.at.seconds_since(w.started))
            .sum();
        if seconds > 0.0 {
            let at = reply
                .text
                .find("\nnext ")
                .map_or(reply.text.len(), |i| i + 1);
            reply.text.insert_str(
                at,
                &render(&[line(
                    "waited",
                    format!("{seconds:.0} s for fleet verification"),
                )]),
            );
        }
        landing.insert("verification_waits".into(), json!(verification));
        landing.insert(
            "comparison_waits".into(),
            json!(waits.remove("comparison").unwrap_or_default()),
        );
    }
    reply
}

/// What a pass comment and the landing's reply say of a turn that the limit ended.
fn limit_ended() -> String {
    format!(
        "The turn in the release queue ended at its {:.0}-minute limit. ",
        super::queue::HOLD_LIMIT_S / 60.0
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ignite_core::protocol::client::Exit;

    fn at(seconds: f64) -> Timestamp {
        Timestamp::parse("2026-11-20T00:26:08Z")
            .unwrap()
            .plus_seconds(seconds)
    }

    /// The refused landing of the report: begun 776 s before its last run by restarts, one pass
    /// lost to the tip, and a last pass whose gate took 28 s. The reply accounts for all 804 s.
    #[test]
    fn a_refusal_accounts_for_restarts_and_every_pass() {
        let timeline = Timeline {
            began: at(0.0),
            cut_off_s: Some(706.0),
            first_gate: None,
            retry: None,
            retry_gap: None,
            saved: None,
            resumed: false,
            pass_began: Some(at(776.0)),
            ended: vec![(70.0, "the tip moved from 5955ef1 to 7520466".to_owned())],
            ticket: None,
            mode: Mode::ExactTip,
            turn: String::new(),
            checked: None,
            queued_s: 0.0,
            queued: String::new(),
            queue_turn_ends: None,
            limited_passes: Vec::new(),
        };
        let refused = Reply {
            exit: Exit::CheckFailed,
            text: "gate     1 failed\nrerun    ignite test x\nnext     fix it\n".to_owned(),
            json: Some(json!({ "failures": [] })),
            handle: None,
        };

        let reply = timeline.onto(at(804.0), refused, 28.0);

        assert_eq!(
            reply.text,
            "gate     1 failed\n\
             pass     1 took 70 s and ended: the tip moved from 5955ef1 to 7520466\n\
             landing  took 804 s: 706 s in earlier runs that were cut off, 70 s in the 1 \
             pass before it, 28 s in pass 2 (28 s gating, 0 s in its other steps: rebasing, \
             formatting, the lease, the push)\n\
             rerun    ignite test x\n\
             next     fix it\n"
        );
        let landing = &reply.json.unwrap()["landing"];
        assert_eq!(landing["took_s"], 804.0);
        assert_eq!(landing["cut_off_s"], 706.0);
        assert_eq!(landing["passes"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn a_refusal_keeps_the_request_and_retry_separate_from_time_between_passes() {
        use crate::steps::{Kind, Steps, Work, waiting};
        use ignite_core::fakes::FakeClock;
        use std::sync::Arc;

        let clock = Arc::new(FakeClock::new(at(0.0)));
        let land = Steps::new(clock.clone()).begin(Kind::Verb("land".into()), Work::default());
        let _entered = land.enter();
        {
            let _wait = waiting("the hub for check history");
            clock.advance(20.0);
        }
        {
            let _cores = crate::steps::waiting_for_cores("4 cores");
            clock.advance(10.0);
        }
        clock.advance(590.0);
        let timeline = Timeline {
            began: at(0.0),
            cut_off_s: None,
            first_gate: None,
            retry: None,
            retry_gap: None,
            saved: None,
            resumed: false,
            pass_began: Some(at(620.0)),
            ended: vec![(620.0, "the tip moved".into())],
            ticket: None,
            mode: Mode::ExactTip,
            turn: String::new(),
            checked: None,
            queued_s: 0.0,
            queued: String::new(),
            queue_turn_ends: None,
            limited_passes: Vec::new(),
        };
        let _retry = waiting("the hub retry for POST /results/lookup");
        clock.advance(2.0);
        let mut refused = Reply::text(Exit::CheckFailed, "failed".to_owned());
        refused.json = Some(json!({}));
        let reply = timeline.onto(at(622.0), refused, 2.0);
        let landing = &reply.json.unwrap()["landing"];
        let cores = &landing["core_waits"];
        assert_eq!(cores.as_array().unwrap().len(), 1);
        assert_eq!(cores[0]["started"], json!(at(20.0)));
        assert_eq!(cores[0]["at"], json!(at(30.0)));
        let waits = &landing["hub_waits"];
        assert_eq!(waits.as_array().unwrap().len(), 2);
        assert_eq!(waits[0]["started"], json!(at(0.0)));
        assert_eq!(waits[0]["at"], json!(at(20.0)));
        assert_eq!(waits[1]["started"], json!(at(620.0)));
        assert_eq!(waits[1]["at"], json!(at(622.0)));
        assert_eq!(
            land.test_snapshot().by,
            [("cores".into(), 10.0), ("hub".into(), 22.0)]
        );
    }

    /// A landing that lands on its first pass, in its only run, has one line.
    #[test]
    fn a_landing_in_one_pass_has_one_line() {
        let timeline = Timeline {
            began: at(0.0),
            cut_off_s: None,
            first_gate: None,
            retry: None,
            retry_gap: None,
            saved: None,
            resumed: false,
            pass_began: Some(at(0.0)),
            ended: Vec::new(),
            ticket: None,
            mode: Mode::ByVerdict,
            turn: String::new(),
            checked: None,
            queued_s: 0.0,
            queued: String::new(),
            queue_turn_ends: None,
            limited_passes: Vec::new(),
        };
        assert_eq!(
            timeline.lines(at(40.0), 31.0),
            [line(
                "landing",
                "took 40 s: 40 s in pass 1 (31 s gating, 9 s in its other steps: rechecking \
                 the replay, rebasing, formatting, the lease, the push)"
            )]
        );
    }
}
