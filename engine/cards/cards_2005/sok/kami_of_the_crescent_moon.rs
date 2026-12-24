// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of the Crescent Moon {U}{U}
//! Legendary Creature — Spirit, 1/3
//!
//! At the beginning of each player's draw step, that player draws an additional card.
// End of the generated card header.
// Provisional (unread 6347f81fb9c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfTheCrescentMoon
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer))
            .effect(&draw(that_player(), 1)),
    ])
    .card();
