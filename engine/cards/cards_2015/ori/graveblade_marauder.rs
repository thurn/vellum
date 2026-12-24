// Generated from the card store by `just card header`: notes go below the end marker.
//! Graveblade Marauder {2}{B}
//! Creature — Human Warrior, 1/4
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Whenever this creature deals combat damage to a player, that player loses life equal to the
//! number of creature cards in your graveyard.
// End of the generated card header.
// Provisional (unread c7832698e223, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravebladeMarauder
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .recipient_first()
            .effect(&Effect::LoseLife {
                player: that_player(),
                amount: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
            }),
    ])
    .card();
