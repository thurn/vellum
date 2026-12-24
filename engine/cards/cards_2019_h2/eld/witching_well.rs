// Generated from the card store by `just card header`: notes go below the end marker.
//! Witching Well {U}
//! Artifact
//!
//! When this artifact enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! {3}{U}, Sacrifice this artifact: Draw two cards.
// End of the generated card header.
// Provisional (unread 9c2faac43c97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchingWell
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::SACRIFICE]))
            .effect(&draw(you(), 2)),
    ])
    .card();
