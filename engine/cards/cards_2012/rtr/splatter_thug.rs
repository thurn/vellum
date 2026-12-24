// Generated from the card store by `just card header`: notes go below the end marker.
//! Splatter Thug {2}{R}
//! Creature — Human Warrior, 2/2
//!
//! First strike
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 11873fbe9bc7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplatterThug
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::UNLEASH[0], Ability::UNLEASH[1]])
    .card();
