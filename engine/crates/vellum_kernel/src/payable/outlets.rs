//! Outlet mana abilities: those whose cost takes objects their controller chooses.
//!
//! Implements: none. Recognizes the mana abilities whose cost takes chosen objects.

use vellum_card::{Ability, AbilityKind, Chosen, Cost, CostAction, CostPart, Measure, Term, Zone};

use super::ANY_COLOR;
use crate::pending::MOST_OUTLET_PAID;

/// What an outlet mana ability's cost takes besides `{T}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutletCost {
    /// One permanent sacrificed, or up to [`MOST_OUTLET_PAID`] tapped.
    One(CostAction, Chosen),
    /// Forage's two ways to pay (see CR 701.61a): three cards exiled from a graveyard, or a
    /// Food sacrificed. They take objects of different zones, so the first object chosen says
    /// which way is paid.
    Forage(&'static [Cost]),
}

impl OutletCost {
    /// Every way to pay it, in the order printed.
    pub fn ways(self) -> impl Iterator<Item = (CostAction, Chosen)> {
        let (one, costs) = match self {
            Self::One(action, chosen) => (Some((action, chosen)), &[][..]),
            Self::Forage(costs) => (None, costs),
        };
        one.into_iter()
            .chain(costs.iter().filter_map(|cost| match cost.parts() {
                [CostPart::Chosen(action, chosen)] => Some((*action, *chosen)),
                _ => None,
            }))
    }

    /// Whether some way to pay it takes cards from a graveyard.
    pub fn takes_from_graveyard(self) -> bool {
        self.ways()
            .any(|(_, chosen)| chosen.zone == Zone::Graveyard)
    }
}

/// What the cost of an outlet mana ability takes: a mana ability with no mana in its cost whose
/// cost is one [`CostPart::Chosen`] part that sacrifices one permanent on the battlefield or
/// taps up to [`MOST_OUTLET_PAID`], with or without `{T}`, or `{T}` and forage. It produces one
/// kind of mana, any one color, or two mana in any combination of colors ([`adds_two_colors`]).
/// [`outlet_takes`] says how many objects each way takes.
#[inline]
pub fn outlet_part(a: &Ability) -> Option<OutletCost> {
    if a.kind() != AbilityKind::Mana || !a.cost().mana.is_zero() {
        return None;
    }
    cost_of(a)
}

/// [`outlet_part`] of a mana ability with no mana in its cost. Out of line, so that the callers
/// that ask it of every ability are small.
fn cost_of(a: &Ability) -> Option<OutletCost> {
    let cost = match a.cost().parts() {
        [CostPart::Chosen(action, chosen)]
        | [CostPart::TAP, CostPart::Chosen(action, chosen)]
        | [CostPart::Chosen(action, chosen), CostPart::TAP] => OutletCost::One(*action, *chosen),
        [CostPart::TAP, part @ CostPart::OneOf(costs)]
        | [part @ CostPart::OneOf(costs), CostPart::TAP]
            if part.is_forage() && costs.len() == 2 =>
        {
            OutletCost::Forage(costs)
        }
        _ => return None,
    };
    let valid_part = match cost {
        OutletCost::One(action, chosen) => {
            matches!(action, CostAction::Sacrifice | CostAction::Tap)
                && chosen.zone == Zone::Battlefield
                && matches!(
                    (action, chosen.measure),
                    (_, Measure::Count(1))
                        | (CostAction::Tap, Measure::Count(2..=MOST_OUTLET_PAID))
                )
        }
        OutletCost::Forage(_) => true,
    };
    let kinds = a.produces().colors;
    let valid_product = kinds.is_power_of_two() || kinds == ANY_COLOR || adds_two_colors(a);
    (valid_part && valid_product).then_some(cost)
}

/// Whether the mana ability `a` adds "two mana in any combination of colors" and does nothing
/// more.
#[inline]
pub fn adds_two_colors(a: &Ability) -> bool {
    matches!(a.product(), [term] if *term == Term::each_of(ANY_COLOR, 2))
        && a.after_mana().is_empty()
}

/// How many objects an activation of an outlet mana ability takes, by the way `part` of paying
/// it ([`OutletCost::ways`]): two for "Tap two untapped creatures you control: Add one mana of
/// any color."
#[inline]
pub fn outlet_takes(part: &Chosen) -> u32 {
    let Measure::Count(n) = part.measure else {
        unreachable!("`outlet_part` accepts only a count of objects")
    };
    n.into()
}

/// Whether `a` is an outlet mana ability ([`outlet_part`]).
#[inline]
pub fn is_outlet_mana(a: &Ability) -> bool {
    outlet_part(a).is_some()
}
