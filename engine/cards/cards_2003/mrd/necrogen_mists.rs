// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrogen Mists {2}{B}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player discards a card.
// End of the generated card header.
// Provisional (unread 429688160e7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecrogenMists
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&discard(that_player(), 1)),
    ])
    .card();
