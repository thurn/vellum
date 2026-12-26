//! Whether a player has what the parts of an activated ability's cost take, mana aside: the
//! objects, the life, the counters and the cards of their library (see [CR 118.3]): "A player
//! can't pay a cost without having the necessary resources to pay it fully."
//!
//! Implements: none. Reads the costs `casting::parts` pays.
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use crate::card::{Ability, CostAction, CostPart, Words};
use crate::game::life;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

use super::super::parts;
use super::super::x_options::counters_cover_x;

/// Whether `player` has the objects to pay every part of the cost of the ability `a` of the object
/// in `slot` that is paid with objects, and for a crew or saddle ability enough creatures that can
/// crew or saddle ([`parts::has_crew`]).
pub(super) fn ability_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
    words: Words,
) -> bool {
    let parts = a.cost().parts();
    let payable = parts.iter().all(|part| match part {
        CostPart::Chosen(action, chosen) if *action != CostAction::Untap => {
            let chosen = parts::beside_source(*action, chosen, parts);
            parts::payable_through(s, t, player, slot, *action, &chosen, words)
        }
        CostPart::Materials(chosen) => parts::materials_payable(s, t, player, slot, chosen, words),
        CostPart::Behold(quality) => parts::behold_payable(s, t, player, slot, quality, words),
        CostPart::This(CostAction::PutCounters(kind, _)) => {
            !crate::continuous::rule_change::permanent_cant_get_counters(s, t, slot, *kind)
        }
        // Its mana abilities may tap the permanents an untap part untaps, so that is asked with
        // the mana ([`super::activation`]).
        CostPart::Chosen(..)
        | CostPart::This(_)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::Life(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::PayCounters(..)
        | CostPart::PayCountersX(_)
        | CostPart::PayCountersFor(..)
        | CostPart::OneOf(_)
        | CostPart::Mill(_)
        | CostPart::Choose(_)
        | CostPart::DiscardHand
        | CostPart::DiscardAtRandom(_)
        // `granter_payable` says whether it is there.
        | CostPart::ItsManaCost
        | CostPart::Granter(_) => true,
    });
    payable && parts::has_crew(s, t, player, slot, a, words)
}

/// Whether `player` can pay the parts that cost life or counters. [`life::can_pay_to_cast`]
/// checks payments of life (see [CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194)): "If a
/// cost or effect allows a player to pay an amount of life greater than 0, the player may do
/// so only if their life total is greater than or equal to the amount of the payment."
pub(super) fn player_resources_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    parts: &[CostPart],
    least_x: u8,
) -> bool {
    parts.iter().all(|part| match part {
        CostPart::LifeFor(_) | CostPart::GenericFor(_) | CostPart::PayCountersFor(..) => {
            unreachable!("the card table refuses a cost the engine cannot pay")
        }
        CostPart::Life(n) => life::can_pay_to_cast(s, t, player, *n),
        // The least X may be; the X offered then stops at the player's life.
        CostPart::LifeX => life::can_pay_to_cast(s, t, player, least_x),
        CostPart::PayCounters(kind, _) => {
            parts::counter_parts_fit(s, t, player, *kind, || parts.iter())
        }
        // As for life: the X offered then stops at the player's counters.
        CostPart::PayCountersX(kind) => {
            counters_cover_x(s, t, player, parts, *kind, least_x.into())
        }
        CostPart::Mill(n) => parts::can_mill(s, player, *n),
        CostPart::This(_)
        | CostPart::Chosen(..)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::OneOf(_)
        | CostPart::DiscardHand
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::Behold(_)
        | CostPart::ItsManaCost
        | CostPart::Granter(_) => true,
    })
}
