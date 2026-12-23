//! Step visibility samples in replay clock order.

use std::collections::BTreeSet;

use super::{
    Audit, Camera, Fault, Found, Judged, Rule, ScriptRecord, Subject, Visibility, agent, fault,
    step_nanoseconds, steps, subject_at,
};
use kit_ui::input::Size;
use vellum_protocol::script::Verb;

/// Steps before `first` have expired. Steps at or after `end` have yet to start.
/// If starts are out of order, scan the remaining steps in script order.
pub(super) struct Window {
    first: usize,
    end: usize,
    /// How much of each step is still to be sampled, when a step that is certain to pass needs
    /// no more samples ([`Window::settle_early`]); empty when every sample is taken.
    progress: Vec<Progress>,
}

/// What a step needs before "every step shown" is certain to pass it.
#[derive(Clone, Copy)]
struct Progress {
    /// How many samples are due while the step plays, and the time of the last of them.
    ticks: usize,
    last: Option<u64>,
    /// Whether the samples taken make it certain to pass, given its last (`steps::settled`).
    settled: bool,
}

impl Window {
    pub(super) fn new(judged: &[Judged]) -> Self {
        let ordered = judged.is_sorted_by_key(|step| step.from);
        Self {
            first: 0,
            end: if ordered { 0 } else { judged.len() },
            progress: Vec::new(),
        }
    }

    /// Takes no more samples of a step once it is certain to pass, of the times in `sampled`.
    pub(super) fn settle_early(&mut self, judged: &[Judged], sampled: &BTreeSet<u64>) {
        self.progress = (judged.iter())
            .map(|step| {
                let playing = sampled.range(step.from..=step.to.max(step.from));
                Progress {
                    last: playing.clone().next_back().copied(),
                    ticks: playing.count(),
                    settled: false,
                }
            })
            .collect();
    }

    /// Moves the window of steps that may be playing on to `t`.
    fn advance(&mut self, judged: &[Judged], t: u64) {
        while self.end < judged.len() && judged[self.end].from <= t {
            self.end += 1;
        }
        while self.first < self.end && judged[self.first].until <= t {
            self.first += 1;
        }
    }

    /// Whether a sample at `t` can still change what "every step shown" says of a step. `t` is
    /// never earlier than the time last given.
    pub(super) fn needs(&mut self, judged: &[Judged], t: u64) -> bool {
        self.advance(judged, t);
        if self.progress.is_empty() {
            return true;
        }
        (judged[self.first..self.end].iter())
            .zip(&self.progress[self.first..self.end])
            .filter(|(step, _)| step.from <= t && t < step.until)
            .any(|(step, progress)| {
                let playing = t <= step.to;
                // A step whose every frame drew the opening's screen is not judged.
                let screened = playing && step.under_opening;
                // An appearance is judged once it is whole, and a move while it plays.
                screened
                    || match step.verb {
                        Verb::Appear => !progress.settled && t >= step.to,
                        _ => playing && (!progress.settled || progress.last == Some(t)),
                    }
            })
    }

    pub(super) fn sample(
        &mut self,
        judged: &mut [Judged],
        history: &[ScriptRecord],
        visibility: &Visibility<'_>,
        t: u64,
        size: Size,
        audit: Audit,
    ) {
        self.advance(judged, t);
        // Overlapping steps can finish in either order.
        let playing = judged.iter_mut().enumerate();
        for (at, step) in playing.take(self.end).skip(self.first) {
            if !(step.from <= t && t < step.until) {
                continue;
            }
            let record = &history[step.script].steps[step.step];
            let slot = (record.subject).expect("only steps with a subject are judged");
            if t <= step.to {
                step.evaluated = true;
                step.under_opening &= visibility.opening_up();
            }
            if let Some(s) = steps::sample(visibility, slot, t, size, audit) {
                step.samples.push(s);
                step.subject.get_or_insert_with(|| {
                    subject_at(visibility.frame(), visibility.card_of(slot), slot)
                });
                if let Some(progress) = self.progress.get_mut(at).filter(|p| !p.settled) {
                    let over = (step.from, step.to);
                    progress.settled =
                        steps::settled(record, over, progress.ticks, &step.samples, audit);
                }
            }
        }
    }

    /// Whether a step for which samples were left out may have a fault: one that fails on the
    /// samples taken, or a move whose last frame, which says where it ends, did not draw it.
    pub(super) fn undecided(
        &self,
        judged: &[Judged],
        history: &[ScriptRecord],
        audit: Audit,
    ) -> bool {
        (judged.iter().zip(&self.progress))
            .filter(|(step, _)| step.evaluated && !step.under_opening)
            .any(|(step, progress)| {
                let ends = |t: u64| step.samples.iter().any(|sample| sample.t == t);
                let record = &history[step.script].steps[step.step];
                (progress.settled && step.verb == Verb::Fly && !progress.last.is_some_and(ends))
                    || steps::step_shown(record, step.from, step.to, &step.samples, audit).is_some()
            })
    }
}

/// Every step of `history` that "every step shown" judges: those with a subject whose verb it
/// judges, in scripts that started, except a step that brings its subject back to where it
/// started on the window `camera` shows (`steps::rests_in_place`).
pub(super) fn judged(history: &[ScriptRecord], camera: &Camera, audit: Audit) -> Vec<Judged> {
    let mut judged = Vec::new();
    for (number, script) in history.iter().enumerate() {
        if script.start.is_none() {
            continue;
        }
        for (index, step) in script.steps.iter().enumerate() {
            if step.subject.is_none()
                || !matches!(step.verb, Verb::Fly | Verb::Appear)
                || steps::rests_in_place(script, index, camera, audit)
            {
                continue;
            }
            let from = script.real(step.from).unwrap_or_default();
            let to = script.real(step.to).unwrap_or_default();
            judged.push(Judged {
                script: number,
                step: index,
                verb: step.verb,
                from,
                to,
                until: to + step_nanoseconds(audit),
                samples: Vec::new(),
                under_opening: true,
                subject: None,
                evaluated: false,
            });
        }
    }
    judged
}

/// Counts and reports the scripted steps whose subjects the replay sampled.
pub(super) fn check_shown_steps(
    judged: &[Judged],
    history: &[ScriptRecord],
    audit: Audit,
    tally: &mut agent::Judged,
    faults: &mut Vec<Fault>,
) {
    for step in (judged.iter()).filter(|step| step.evaluated && !step.under_opening) {
        tally.step_shown(step.samples.len());
        let record = &history[step.script].steps[step.step];
        if let Some(message) = steps::step_shown(record, step.from, step.to, &step.samples, audit) {
            let elements: Vec<Subject> = step.subject.clone().into_iter().collect();
            let found = Found {
                rule: Rule::StepShown,
                slots: record.subject.into_iter().collect(),
                at: step.from,
                message,
            };
            faults.push(fault(&found, elements));
        }
    }
}
