// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Silcaw {1}{U}
//! Creature — Bird, 1/2
//!
//! Flying
//! Metalcraft — Whenever this creature deals combat damage to a player, if you control three or
//! more artifacts, that player mills four cards.
// End of the generated card header.
// Provisional (unread 47db8d952b3b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreechingSilcaw
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&mill(that_player(), 4)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
