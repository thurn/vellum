//! The objects and players a pick offers, including interchangeable cards.

use vellum_engine::{Layout, card::Purpose};

use super::{card, limits};
use crate::prompt::held::{Table, offered};
use crate::protocol::{Candidate, DecisionView, ObjectId, TargetRef};
use crate::script::Subject;

/// The cards whose zones determine the tray, and everything the player can select.
/// A pick can offer players alongside permanents without targeting either.
pub(super) fn on_table<L: Layout>(
    table: &Table<'_, L>,
    decision: &DecisionView,
    whether: bool,
) -> (Vec<ObjectId>, Vec<Subject>) {
    let cards = if whether {
        decision.prompt.about.clone()
    } else {
        limits::exact(table).unwrap_or_else(|| offered(decision))
    };
    let mut eligible: Vec<_> = cards.iter().copied().map(card).collect();
    if !whether {
        eligible.extend(decision.candidates.iter().filter_map(|c| match c.option {
            Candidate::Player { player } => Some(Subject::Player { player }),
            _ => None,
        }));
    }
    // Each attachment is used once. A card already picked can still be in its hand
    // or graveyard until the rest of the picks are made, and cannot stand in for another.
    // The multi-creature attachment also names exactly the creatures just created.
    let exact = table.record.purpose == Purpose::ChooseAttachment
        || (table.record.purpose == Purpose::Attach && table.record.count > 1);
    if !exact {
        with_stand_ins(table, &mut eligible);
    }
    (cards, eligible)
}

/// What `decision`, a choice of targets, offers to target, in its order, and the numbers of
/// targets it offers to announce: at a count, what each count lets the first target be.
pub(super) fn offered_targets(decision: &DecisionView) -> (Vec<Subject>, Vec<u8>) {
    let (mut offered, mut counts) = (Vec::new(), Vec::new());
    let mut offer = |on: Subject| {
        if !offered.contains(&on) {
            offered.push(on);
        }
    };
    for candidate in &decision.candidates {
        match candidate.option {
            Candidate::Object { slot } => offer(card(slot)),
            Candidate::Player { player } => offer(Subject::Player { player }),
            Candidate::Number { n } => counts.push(u8::try_from(n).unwrap_or(u8::MAX)),
            _ => {}
        }
        for target in &candidate.targets {
            offer(match *target {
                TargetRef::Object { slot } => card(slot),
                TargetRef::Player { player } => Subject::Player { player },
                TargetRef::Ability { .. } => continue,
            });
        }
    }
    (offered, counts)
}

/// Adds to `eligible`, what a decision offers, the cards that stand for one of its objects
/// ([`Table::stand_ins`]).
pub(super) fn with_stand_ins<L: Layout>(table: &Table<'_, L>, eligible: &mut Vec<Subject>) {
    let offered: Vec<ObjectId> = (eligible.iter())
        .filter_map(|on| match *on {
            Subject::Object { slot } => Some(slot),
            _ => None,
        })
        .collect();
    eligible.extend((table.stand_ins(&offered).into_iter()).map(|(stand_in, _)| card(stand_in)));
}
