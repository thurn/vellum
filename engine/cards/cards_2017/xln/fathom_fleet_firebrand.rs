// Generated from the card store by `just card header`: notes go below the end marker.
//! Fathom Fleet Firebrand {1}{R}
//! Creature — Human Pirate, 2/2
//!
//! {1}{R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 4413b0b84d45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FathomFleetFirebrand
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
