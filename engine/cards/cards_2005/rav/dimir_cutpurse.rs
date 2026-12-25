// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Cutpurse {1}{U}{B}
//! Creature — Spirit, 2/2
//!
//! Whenever this creature deals combat damage to a player, that player discards a card and you draw
//! a card.
// End of the generated card header.
// Provisional (unread 9b6a2ceeaa7b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirCutpurse
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&sequence(&[discard(that_player(), 1), draw(you(), 1)])),
    ])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
