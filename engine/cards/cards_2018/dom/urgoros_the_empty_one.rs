// Generated from the card store by `just card header`: notes go below the end marker.
//! Urgoros, the Empty One {4}{B}{B}
//! Legendary Creature — Specter, 4/3
//!
//! Flying
//! Whenever Urgoros deals combat damage to a player, that player discards a card at random. If the
//! player can't, you draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrgorosTheEmptyOne
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            discard_at_random(that_player(), Amount::Fixed(1)),
            if_then(Condition::Not(&Condition::Did), &draw(you(), 1)),
        ])),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .card();
