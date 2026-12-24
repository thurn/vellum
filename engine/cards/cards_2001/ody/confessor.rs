// Generated from the card store by `just card header`: notes go below the end marker.
//! Confessor {W}
//! Creature — Human Cleric, 1/1
//!
//! Whenever a player discards a card, you may gain 1 life.
// End of the generated card header.
// Provisional (unread 6e5a91f95d57, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Confessor
    .abilities(
        &[Ability::triggered(&Trigger::discards(Players::EachPlayer))
            .effect(&may(you(), &gain_life(you(), 1)))],
    )
    .card();
