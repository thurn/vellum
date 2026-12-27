//! Whether an ability can be activated whose cost exiles a card and asks for its mana cost
//! ([`CostPart::PaidCardManaCost`](vellum_card::CostPart::PaidCardManaCost)).
//!
//! Implements: none. Reads the cards and the mana for the parent module.

use crate::card::{Ability, ObjectAbility};
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

use super::super::super::own_mana_cost;
use super::super::super::parts::paid_card;
use super::super::Situation;
use super::mana_or_life_payable;

/// Whether some card that the cost of `a`, the `ability` of the object in `slot`, may exile has a
/// mana cost that the player can pay now. The ability is asked about as though that mana were
/// printed in its cost, so what raises or reduces the cost of an ability applies to it.
#[cold]
#[inline(never)]
pub(super) fn payable<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    let words = s.ability_words(t, slot, ability);
    paid_card::cards(s, t, now.player, slot, a, words).any(|card| {
        let asking = a.with_paid_card_mana(own_mana_cost::of_card(s, t, card));
        match paid_card::exiled_first(s, t, now.player, card) {
            Ok(None) => mana_or_life_payable(s, t, now, slot, ability, &asking, 0),
            Ok(Some(after)) => {
                let now = Situation::<L, TARGETS>::of(now.player);
                mana_or_life_payable(&after, t, &now, slot, ability, &asking, 0)
            }
            Err(_) => {
                now.probe.mark_incomplete();
                false
            }
        }
    })
}
