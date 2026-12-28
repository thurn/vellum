//! What the mana abilities of a player take besides mana, for the payment reference.
//!
//! Implements: none. Reads the costs of mana abilities independently of the engine's solver.

use crate::card::{AbilityKind, CostAction, CostPart};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{CounterKind, State};
use crate::table::GameTable;

/// The symbols, not generic, of the prices of `player`'s mana abilities.
pub(super) fn price_symbols<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u64 {
    (s.battlefield().iter())
        .filter(|&&slot| s.controller(slot) == player)
        .flat_map(|&slot| s.abilities(t, slot))
        .filter(|(_, a)| a.kind() == AbilityKind::Mana && a.cost().does(CostAction::Tap))
        .map(|(_, a)| a.cost().mana.total(0) - u64::from(a.cost().mana.generic))
        .sum()
}

/// The life the parts of `cost` take.
pub(super) fn life_part(cost: &crate::card::Cost) -> u8 {
    (cost.parts().iter())
        .map(|part| if let CostPart::Life(n) = *part { n } else { 0 })
        .sum()
}

/// The life that the rules the permanent in `slot` says of its mana abilities add to each, read from
/// its static abilities.
pub(in crate::reference) fn life_added<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> u8 {
    (s.abilities(t, slot))
        .filter_map(|(_, a)| a.rule())
        .map(|rule| {
            if let vellum_card::Governed::ManaAbilitiesCostLife { life, .. } = rule.what {
                life
            } else {
                0
            }
        })
        .sum()
}

/// The energy counters the parts of `cost` take.
pub(super) fn energy_part(cost: &crate::card::Cost) -> u8 {
    (cost.parts().iter())
        .map(|part| {
            if let CostPart::PayCounters(CounterKind::Energy, n) = *part {
                n
            } else {
                0
            }
        })
        .sum()
}

/// Whether `player` controls a permanent with a mana ability that does more than add mana, as
/// "This land deals 2 damage to you." does, or an ability on the battlefield has a tap for mana do
/// more ([`vellum_card::Ability::after_added_mana`]).
pub(super) fn deals_damage<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    s.battlefield().iter().any(|&slot| {
        let yours = s.controller(slot) == player;
        s.abilities(t, slot).any(|(_, a)| {
            a.after_added_mana().is_some()
                || yours && a.kind() == AbilityKind::Mana && !a.after_mana().is_empty()
        })
    })
}
