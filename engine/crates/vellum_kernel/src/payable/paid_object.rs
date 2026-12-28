//! Which one object a spell's cost took that the spell keeps for its effect to read.
//!
//! Implements: none. Checks whether the engine supports the costs in a card definition.

use vellum_card::{Ability, AbilityKind, Chosen, CostAction, CostPart, Face, Measure, Zone};

use super::paid_power::{self, counts_paid};

/// A spell keeps one object chosen, tapped, sacrificed, discarded, revealed or exiled for its cost
/// (see CR 608.2k). For an object that moved, the effect can read its last-known information.
pub(super) fn keeps(face: &Face, a: &Ability) -> bool {
    // What an optional additional cost chose is kept too: "you may reveal a Dragon card from your
    // hand or choose a Dragon you control".
    let optional = (face.casting.iter())
        .flat_map(|option| option.parts())
        .filter(|part| matches!(part, CostPart::Choose(_)));
    let mut with_objects = (face.additional_cost.iter())
        .filter(|part| matches!(part, CostPart::Chosen(..) | CostPart::Choose(_)))
        .chain(optional);
    let action = match (with_objects.next(), with_objects.next()) {
        (Some(CostPart::Choose(_)), None) => CostAction::Choose,
        (
            Some(CostPart::Chosen(
                action @ (CostAction::Sacrifice | CostAction::Discard | CostAction::Tap),
                Chosen {
                    measure: Measure::Count(1),
                    ..
                },
            )),
            None,
        ) => *action,
        (
            Some(CostPart::Chosen(
                CostAction::Exile,
                Chosen {
                    zone: Zone::Graveyard,
                    measure: Measure::Count(1),
                    ..
                },
            )),
            None,
        ) => CostAction::Exile,
        (
            Some(CostPart::Chosen(
                CostAction::Reveal,
                Chosen {
                    zone: Zone::Hand,
                    measure: Measure::Count(1),
                    ..
                },
            )),
            None,
        ) => CostAction::Reveal,
        _ => return false,
    };
    a.kind() == AbilityKind::Spell
        && names_only(a, action)
        && counts_paid(a) == 0
        && !paid_power::reads(a)
}

/// Whether every reference of `a` to what a cost took names what `action` was done to.
pub(super) fn names_only(a: &Ability, action: CostAction) -> bool {
    let mut named = true;
    a.walk(&mut |node| {
        if let vellum_card::Node::Objects(vellum_card::Objects::Paid(paid)) = node {
            named &= *paid == action;
        }
    });
    named
}

/// Whether every reference of `a` to what a cost took is to how many `action` was done to.
pub(super) fn names_only_how_many(a: &Ability, action: CostAction) -> bool {
    let mut references = 0;
    a.walk(&mut |node| {
        if let vellum_card::Node::Objects(vellum_card::Objects::Paid(_)) = node {
            references += 1;
        }
    });
    names_only(a, action) && references == counts_paid(a)
}
