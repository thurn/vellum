// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Windrobber {U}
//! Creature — Merfolk Rogue, 1/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player mills a card. (They put the
//! top card of their library into their graveyard.)
//! Sacrifice this creature: Draw a card. Activate only if an opponent has eight or more cards in
//! their graveyard.
// End of the generated card header.
// Provisional (unread effc31d9ab8c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkWindrobber
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&mill(that_player(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&graveyard_of(&Players::You)),
                ),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
