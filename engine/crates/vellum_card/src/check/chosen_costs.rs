//! The checks of a choice between a discard and a sacrifice, and of a cost that settles X.

use super::Checked;
use super::Malformed;
use super::costs::no_mana;
use crate::cost::{Chosen, CostAction, CostPart, Measure};
use crate::ids::Zone;
use crate::{Cost, Face};

/// How many of `alternatives` are discards.
pub(super) const fn discards(alternatives: &[Cost]) -> usize {
    let mut i = 0;
    let mut found = 0;
    while i < alternatives.len() {
        if let [CostPart::Chosen(CostAction::Discard, _)] = alternatives[i].parts() {
            found += 1;
        }
        i += 1;
    }
    found
}

/// Whether a choice among `alternatives` has a discard of several cards, which only the
/// "unless" of one player takes.
pub(super) const fn takes_several(alternatives: &[Cost]) -> bool {
    let mut i = 0;
    while i < alternatives.len() {
        if let [
            CostPart::Chosen(
                _,
                Chosen {
                    measure: Measure::Count(2..),
                    ..
                },
            ),
        ] = alternatives[i].parts()
        {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether an ability whose X its cost settles ([`crate::Ability::x_from_cost`]) has the cost
/// that says it, and no other ability's cost compares a sacrificed permanent with an X it does
/// not announce ([`Malformed::XFromCost`]).
pub(super) const fn x_from_cost(face: &Face, ability: &crate::Ability) -> Checked {
    let cost = ability.cost();
    // A spell's part is in its face's additional cost.
    let spell = matches!(ability.kind(), crate::AbilityKind::Spell) && ability.takes_x_from_cost();
    // Or the one alternative cost of its face, which is paid rather than its {X}.
    let alternative = match face.casting {
        [
            crate::CastingOption::Alternative {
                condition: None,
                cost: alternative,
                parts,
            },
        ] if spell && face.additional_cost.is_empty() && alternative.is_empty() => Some(*parts),
        _ => None,
    };
    let parts = if let Some(parts) = alternative {
        parts
    } else if spell {
        face.additional_cost
    } else {
        cost.parts()
    };
    let mut settled = 0;
    let mut takes_card = false;
    let mut chosen = 0;
    let mut i = 0;
    while i < parts.len() {
        let part = &parts[i];
        if let CostPart::Chosen(
            action,
            Chosen {
                zone,
                measure: Measure::Count(1),
                filter,
                ..
            },
        ) = part
            && (alternative.is_none()
                && matches!((action, zone), (CostAction::Sacrifice, Zone::Battlefield))
                || !spell
                    && matches!(
                        (action, zone),
                        (CostAction::Discard, Zone::Hand)
                            | (CostAction::Exile, Zone::Graveyard)
                            | (CostAction::Choose, Zone::Exile)
                    )
                || alternative.is_some()
                    && matches!((action, zone), (CostAction::Exile, Zone::Hand)))
            && filter.equal_to_x().is_some()
        {
            settled += 1;
            takes_card = matches!(
                action,
                CostAction::Discard | CostAction::Exile | CostAction::Choose
            );
        }
        if matches!(
            part,
            CostPart::Chosen(..)
                | CostPart::Materials(_)
                | CostPart::OneOf(_)
                | CostPart::Choose(_)
        ) {
            chosen += 1;
        }
        i += 1;
    }
    let fits = if ability.takes_x_from_cost() {
        settled == 1
            && chosen == 1
            && (if alternative.is_some() {
                face.cost.x == 1 && parts.len() == 1
            } else if spell {
                face.cost.x == 0 && face.casting.is_empty() && parts.len() == 1
            } else {
                no_mana(cost) || takes_card && one_x(&cost.mana)
            })
            && !cost.pays_x_life()
            && cost.pays_x_counters().is_none()
            && cost.removes_counted().is_none()
    } else {
        settled == 0
    };
    if fits {
        Ok(())
    } else {
        Err(Malformed::XFromCost)
    }
}

/// Whether the mana cost `mana` has {X} once and no Phyrexian symbol, which is paid with life or
/// mana as its player says once X is announced. The card that such a cost also discards says what
/// X is ([CR 601.2b]): "If the spell has a variable cost that will be paid as it's being cast (such
/// as an {X} in its mana cost; see rule 107.3), the player announces the value of that variable."
///
/// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
const fn one_x(mana: &crate::ManaCost) -> bool {
    mana.x == 1 && mana.hybrid.phyrexian() == 0
}
