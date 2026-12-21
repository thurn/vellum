//! Step visibility samples in replay clock order.

use super::{Audit, Judged, ScriptRecord, Visibility, steps, subject_at};
use kit_ui::input::Size;

/// Steps before `first` have expired. Steps at or after `end` have yet to start.
/// If starts are out of order, scan the remaining steps in script order.
pub(super) struct Window {
    first: usize,
    end: usize,
}

impl Window {
    pub(super) fn new(judged: &[Judged]) -> Self {
        let ordered = judged.is_sorted_by_key(|step| step.from);
        Self {
            first: 0,
            end: if ordered { 0 } else { judged.len() },
        }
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
        while self.end < judged.len() && judged[self.end].from <= t {
            self.end += 1;
        }
        while self.first < self.end && judged[self.first].until <= t {
            self.first += 1;
        }
        // Overlapping steps can finish in either order.
        let judged = &mut judged[self.first..self.end];
        for step in judged.iter_mut().filter(|s| s.from <= t && t < s.until) {
            let slot = history[step.script].steps[step.step]
                .subject
                .expect("only steps with a subject are judged");
            if t <= step.to {
                step.evaluated = true;
                step.under_opening &= visibility.opening_up();
            }
            if let Some(s) = steps::sample(visibility, slot, t, size, audit) {
                step.samples.push(s);
                step.subject.get_or_insert_with(|| {
                    subject_at(visibility.frame(), visibility.card_of(slot), slot)
                });
            }
        }
    }
}
