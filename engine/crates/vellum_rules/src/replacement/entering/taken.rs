//! The chain of copy effects a permanent enters with.
//!
//! Implements: none. Holds the entry copies that the parent module records on the sink.

use vellum_kernel::event::EnteringCopy;
use vellum_kernel::query::Copiable;

use crate::card::FaceIx;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::Duration;

/// The copiable values an entering permanent takes, in application order. Most copies are a
/// single effect (`earlier` is empty); chained entry copies with different durations keep each
/// earlier effect underneath the later one so that when the later copy ends, the earlier one
/// still applies (see CR 613.7, CR 616.1f).
pub(in crate::replacement) struct Taken<L: Layout> {
    earlier: Vec<(Copiable<L>, Duration)>,
    latest: (Copiable<L>, Duration),
}

impl<L: Layout> Taken<L> {
    pub(super) fn single(values: Copiable<L>, duration: Duration) -> Self {
        Self {
            earlier: Vec::new(),
            latest: (values, duration),
        }
    }

    pub(in crate::replacement) fn values(&self) -> Copiable<L> {
        self.latest.0
    }

    pub(super) fn set_values(&mut self, values: Copiable<L>) {
        self.latest.0 = values;
    }

    pub(super) fn layer(&mut self, values: Copiable<L>, duration: Duration) {
        if duration == Duration::Indefinite {
            self.earlier.clear();
        } else if self.latest.1 != duration {
            self.earlier.push(self.latest);
        }
        self.latest = (values, duration);
    }

    pub(super) fn extend(&mut self, other: Self) {
        for (values, duration) in other.earlier {
            self.layer(values, duration);
        }
        self.layer(other.latest.0, other.latest.1);
    }

    /// Records every copy effect of `self` on `sink.copies` in application order, replacing any
    /// earlier entry (such as a meld's combined back face) for `slot`.
    pub(super) fn record(
        self,
        slot: L::Slot,
        original_face: FaceIx,
        sink: &mut Sink<L>,
    ) -> Result<(), Full> {
        sink.copies.retain(|copy| copy.copier != slot);
        for (values, duration) in self.earlier {
            sink.copies.push(EnteringCopy {
                copier: slot,
                original_face,
                values,
                duration,
            })?;
        }
        let (values, duration) = self.latest;
        sink.copies.push(EnteringCopy {
            copier: slot,
            original_face,
            values,
            duration,
        })
    }
}
