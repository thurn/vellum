// Generated from the card store by `just card header`: notes go below the end marker.
//! Riftburst Hellion {5}{R}{G}
//! Creature — Hellion, 6/7
//!
//! Reach
//! Disguise {4}{R/G}{R/G} (You may cast this card face down for {3} as a 2/2 creature with ward
//! {2}. Turn it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiftburstHellion
    .keywords(Keywords::REACH)
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{4}{R/G}{R/G}")))])
    .card();
