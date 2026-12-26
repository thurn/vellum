// Generated from the card store by `just card header`: notes go below the end marker.
//! Moon-Circuit Hacker {1}{U}
//! Enchantment Creature — Human Ninja, 2/1
//!
//! Ninjutsu {U} ({U}, Return an unblocked attacker you control to hand: Put this card onto the
//! battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard
//! a card unless this creature entered this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonCircuitHacker
    .abilities(&[
        Ability::ninjutsu(mana("{U}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(
                Condition::Did,
                &if_then(
                    Condition::Not(&Condition::EnteredThisTurn(this())),
                    &discard(you(), 1),
                ),
            ),
        ])),
    ])
    .card();
