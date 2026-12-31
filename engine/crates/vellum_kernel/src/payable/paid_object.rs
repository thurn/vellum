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
                    zone: Zone::Graveyard | Zone::Battlefield,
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

/// Whether `part` of the cost of `a` takes two or more objects by an action that `a` never refers to,
/// so that nothing is kept of them and what another part took is still the one object kept.
pub(super) fn is_unnamed_group(a: &Ability, part: &CostPart) -> bool {
    let CostPart::Chosen(action, Chosen { measure, .. }) = *part else {
        return false;
    };
    let mut unnamed = matches!(measure, Measure::Count(2..));
    a.walk(&mut |node| {
        if let vellum_card::Node::Objects(vellum_card::Objects::Paid(paid)) = node {
            unnamed &= *paid != action;
        }
    });
    unnamed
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

/// Whether the cost of `a` exiles the top card of its payer's library and chooses no other object,
/// so that its stack entry keeps that card, and `a` reads nothing else of what the cost took: "If
/// the exiled card is a snow land".
pub(super) fn keeps_exiled_top(a: &Ability) -> bool {
    let chooses = |part: &CostPart| {
        matches!(
            part,
            CostPart::Chosen(..)
                | CostPart::Materials(_)
                | CostPart::Choose(_)
                | CostPart::DiscardAtRandom(_)
                | CostPart::DiscardAtRandomX
                | CostPart::UnattachFromSource(_)
        )
    };
    a.cost().exiles_top() == Some(1)
        && !a.cost().parts().iter().any(chooses)
        && names_only(a, CostAction::Exile)
        && counts_paid(a) == 0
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

#[cfg(test)]
mod tests {
    use vellum_card::{Amount, Cost, Effect, Filter, Objects, Players, Types};

    use super::*;
    use crate::payable::{Unpayable, ability};

    const fn gains(amount: Amount) -> Effect {
        Effect::GainLife {
            player: Players::You,
            amount,
        }
    }

    /// "If the exiled card is a snow land": the one card a cost exiles from the top of a library is
    /// kept, unless the cost takes more of them or chooses an object too.
    #[test]
    fn an_ability_reads_the_one_card_its_cost_exiled_from_a_library() {
        const EXILED: Objects = Objects::Paid(CostAction::Exile);
        const SACRIFICE: CostPart = CostPart::sacrifice(Filter::Types(Types::CREATURE));
        static VALUE: Effect = gains(Amount::ManaValue(EXILED));
        static OF_SACRIFICED: Effect =
            gains(Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)));
        static COUNTS: Effect = gains(Amount::Count(&EXILED));
        static ONE: &[CostPart] = &[CostPart::ExileTop(1)];
        static TWO: &[CostPart] = &[CostPart::ExileTop(2)];
        static WITH_CREATURE: &[CostPart] = &[CostPart::ExileTop(1), SACRIFICE];
        let of = |parts, effect| ability(&Ability::activated(Cost::of_parts(parts)).effect(effect));
        assert_eq!(of(ONE, &VALUE), Ok(()));
        assert_eq!(of(ONE, &OF_SACRIFICED), Err(Unpayable::Named));
        assert_eq!(of(ONE, &COUNTS), Err(Unpayable::Named));
        assert_eq!(of(TWO, &VALUE), Err(Unpayable::Named));
        assert_eq!(of(WITH_CREATURE, &VALUE), Err(Unpayable::Named));
        assert_eq!(of(WITH_CREATURE, &OF_SACRIFICED), Ok(()));
    }
}
