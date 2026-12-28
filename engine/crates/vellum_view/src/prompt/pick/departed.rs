//! A choice of a source of damage, one of which has no card on the table to click: it left the zone
//! it was in, and what it became is a different object ([CR 400.7]): "An object that moves from one
//! zone to another becomes a new object with no memory of, or relation to, its previous existence."
//! The sources on the table are picked where they lie, as when none has left, and each other one
//! by a button.
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007

use vellum_engine::Layout;
use vellum_engine::card::Purpose;

use super::sight::lie_in_sight;
use super::{ButtonId, Candidate, DecisionView, Objects, PromptButton, Subject, Table, labelled};

/// Whether `decision` offers a source that left its zone, which the engine offers by number.
pub(in crate::prompt) fn offered(purpose: Purpose, decision: &DecisionView) -> bool {
    purpose == Purpose::Choose
        && (decision.candidates.iter()).any(|c| matches!(c.option, Candidate::Number { .. }))
}

impl Objects {
    /// The choice among the sources on the table, with a button for each that is not there.
    pub(super) fn sources<L: Layout>(table: &Table<'_, L>, decision: &DecisionView) -> Objects {
        let purpose = Purpose::Choose;
        let seen = |slot| lie_in_sight(table, purpose, &[slot]);
        let mut sources = Objects::on_table(table, purpose, decision);
        sources.tray.clear();
        (sources.eligible).retain(|on| !matches!(*on, Subject::Object { slot } if !seen(slot)));
        sources.elsewhere = (decision.candidates.iter().enumerate())
            .filter(|(_, c)| !matches!(c.option, Candidate::Object { slot } if seen(slot)))
            .map(|(i, c)| {
                let index = u16::try_from(i).expect("at most 64 candidates");
                labelled(ButtonId::Option { index }, c.label.clone(), true, false)
            })
            .collect::<Vec<PromptButton>>();
        sources
    }
}
