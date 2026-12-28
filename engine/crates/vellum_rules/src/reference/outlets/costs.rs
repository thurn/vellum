//! What an outlet's cost takes and what the outlet adds, read off its card for the brute force.
//!
//! Implements: none. Reads costs for the reference in the parent module.

use vellum_card::{Amount, Filter, Kinds, Measure, Objects, Term};

use crate::card::{Ability, Chosen, CostAction, CostPart, ManaCost};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;

use super::super::sequences::{ReferenceChanges, changed_activation};

/// What one activation adds, a unit for each mana: units that pay anything, and units under a
/// restriction, which pay only the cost.
pub(super) type Units = (Vec<u8>, Vec<u8>);

/// An outlet as its cost reads: whether it taps or sacrifices its own permanent, what it does to
/// those chosen, how many and which objects it accepts, and what it adds.
pub(super) struct OutletCost {
    pub(super) taps_itself: bool,
    pub(super) sacrifices_itself: bool,
    pub(super) action: CostAction,
    pub(super) chosen: Chosen,
    pub(super) words: crate::card::Words,
    /// Whether the mana value of what it sacrifices or exiles says how much mana it adds.
    pub(super) by_value: bool,
    /// What it may add, by that mana value, or by 0 for any other outlet.
    pub(super) makes: Vec<(u64, Vec<Units>)>,
}

/// An outlet's cost: `None` for one with a part besides {T}, the sacrifice of its own permanent and
/// the permanents or the card of a hand it takes, or mana whose kinds or amount are not read here.
pub(super) fn outlet_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    a: &Ability,
    words: crate::card::Words,
    changes: &ReferenceChanges,
) -> Option<OutletCost> {
    let mut taps_itself = false;
    let mut sacrifices_itself = false;
    let mut chosen = None;
    for part in a.cost().parts() {
        if *part == CostPart::This(CostAction::Tap) {
            taps_itself = true;
        } else if *part == CostPart::This(CostAction::Sacrifice) {
            sacrifices_itself = true;
        } else if let CostPart::Chosen(action, c) = *part
            && matches!(
                (action, c.zone),
                (
                    CostAction::Sacrifice | CostAction::Tap | CostAction::Exile,
                    Zone::Battlefield
                ) | (CostAction::Discard | CostAction::Exile, Zone::Hand)
            )
            && let Measure::Count(n) = c.measure
            && (n == 1 || action == CostAction::Tap)
            && chosen.is_none()
        {
            chosen = Some((action, c));
        } else {
            return None;
        }
    }
    // An outlet whose controller chooses only who gets its mana takes no object.
    let no_object = Chosen {
        zone: Zone::Battlefield,
        filter: Filter::Any,
        other: true,
        measure: Measure::Count(0),
    };
    let (action, chosen) =
        chosen.or((a.is_for_chosen_player()).then_some((CostAction::Tap, no_object)))?;
    // What is added to the mana value of the permanent taken, for an outlet that counts it.
    let more = match a.product() {
        [
            Term {
                amount: Amount::ManaValue(Objects::Paid(_)),
                ..
            },
        ] => Some(0),
        [
            Term {
                amount: Amount::Plus(more, Amount::ManaValue(Objects::Paid(_))),
                ..
            },
        ] => Some(u64::from(*more)),
        _ => None,
    };
    let by_value = more.is_some();
    let mut values = vec![0];
    if by_value {
        let mine = s
            .battlefield()
            .iter()
            .filter(|&&slot| s.controller(slot) == player);
        values = mine.map(|&slot| s.mana_value(t, slot)).collect();
        values.sort_unstable();
        values.dedup();
    }
    let unchanged = ReferenceChanges::default();
    let changes = if taps_itself { changes } else { &unchanged };
    let mut makes = Vec::new();
    for value in values {
        let mut terms = Vec::new();
        for term in a.product() {
            let Kinds::Fixed(kinds) = term.kinds else {
                return None;
            };
            let amount = if let Amount::Fixed(n) = term.amount {
                n
            } else {
                u8::try_from(value + more?).ok()?
            };
            terms.push((kinds, amount, term.uniform));
        }
        let restricted = a.spend().is_some();
        let made = changed_activation(ManaCost::NONE, &terms, restricted, changes)?.makes;
        makes.push((value, made));
    }
    Some(OutletCost {
        taps_itself,
        sacrifices_itself,
        action,
        chosen,
        words,
        by_value,
        makes,
    })
}
