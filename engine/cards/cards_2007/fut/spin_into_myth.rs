// Generated from the card store by `just card header`: notes go below the end marker.
//! Spin into Myth {4}{U}
//! Instant
//!
//! Put target creature on top of its owner's library, then fateseal 2. (To fateseal 2, look at the
//! top two cards of an opponent's library, then put any number of them on the bottom of that
//! player's library and the rest on top in any order.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinIntoMyth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::Top),
            fateseal_n(you(), 2),
        ]))])
    .card();
