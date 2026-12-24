// Generated from the card store by `just card header`: notes go below the end marker.
//! Amazing Spider-Girl {3}{W}{W}
//! Legendary Creature — Spider Human Hero, 5/4
//!
//! Web-slinging {2}{W} (You may cast this spell for {2}{W} if you also return a tapped creature you
//! control to its owner's hand.)
//! Flying, vigilance
// End of the generated card header.
// Provisional (unread 6e079d6cba07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmazingSpiderGirl
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .casting(&[CastingOption::keyed(
        CostKeyword::WebSlinging,
        mana("{2}{W}"),
    )])
    .card();
