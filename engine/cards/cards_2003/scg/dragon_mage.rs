// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Mage {5}{R}{R}
//! Creature — Dragon Wizard, 5/5
//!
//! Flying
//! Whenever this creature deals combat damage to a player, each player discards their hand, then
//! draws seven cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonMage
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::DiscardCards(hand_of(&Players::EachPlayer)),
            draw(each_player(), 7),
        ])),
    ])
    .card();
