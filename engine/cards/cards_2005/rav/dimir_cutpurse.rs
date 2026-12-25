// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Cutpurse {1}{U}{B}
//! Creature — Spirit, 2/2
//!
//! Whenever this creature deals combat damage to a player, that player discards a card and you draw
//! a card.
// End of the generated card header.
// Provisional (unread 7c1bc2208327, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirCutpurse
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .says_you()
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[discard(that_player(), 1), draw(you(), 1)])),
    ])
    .card();
