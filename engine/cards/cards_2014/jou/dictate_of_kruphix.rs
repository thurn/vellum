// Generated from the card store by `just card header`: notes go below the end marker.
//! Dictate of Kruphix {1}{U}{U}
//! Enchantment
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! At the beginning of each player's draw step, that player draws an additional card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DictateOfKruphix
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer))
            .effect(&draw(that_player(), 1)),
    ])
    .card();
