// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Knight {3}{W}
//! Creature — Human Knight, 3/2
//!
//! This creature can't be blocked by black and/or red creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredKnight
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::AnyOf(&[
            Filter::Colors(Colors::BLACK),
            Filter::Colors(Colors::RED),
        ])),
    ))])
    .card();
