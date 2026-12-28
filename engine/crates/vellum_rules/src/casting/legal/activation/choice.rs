//! Whether an activation can be paid for with some alternative of its choice of costs.
//!
//! Implements: none. Checks payments that `casting::cost_choice` makes.

use crate::card::{Ability, ObjectAbility};
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

use super::super::super::costs::activation_mana_choosing;
use super::super::super::{cost_choice, owed};
use super::super::Situation;
use super::activation_pays;

/// Whether the player can pay for the activation with some alternative of its choice of costs,
/// where they can't with the one that asks for the least mana: three Plains pay for "{3}, {T} or
/// {R}, {T}" (see [CR 118.3]): "A player can't pay a cost without having the necessary resources to
/// pay it fully." No for an ability without such a choice.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn some_choice_pays<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    x: u64,
) -> bool {
    let words = s.ability_words(t, slot, ability);
    (0u8..)
        .zip(cost_choice::among(a.cost().parts()))
        .any(|(index, alternative)| {
            let life = owed::life_of(alternative, 0);
            cost_choice::parts_payable(s, t, now.player, slot, alternative, words)
                && activation_mana_choosing(s, t, now.player, slot, a, x, index).is_ok_and(|cost| {
                    activation_pays(s, t, now, slot, ability, a, cost, x, life, Some(index))
                })
        })
}
