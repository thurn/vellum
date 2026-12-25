// Generated from the card store by `just card header`: notes go below the end marker.
//! Wasteland Raider {2}{B}{B}
//! Creature — Human Mercenary, 4/3
//!
//! Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! When this creature enters, each player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 3882995f1d4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WastelandRaider
    .abilities(&[
        Ability::SQUAD,
        when_enters(&sacrifice_chosen(
            each_player(),
            Filter::Types(Types::CREATURE),
            1,
        )),
    ])
    .casting(&[CastingOption::squad(mana("{2}"))])
    .card();
