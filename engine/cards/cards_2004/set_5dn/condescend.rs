// Generated from the card store by `just card header`: notes go below the end marker.
//! Condescend {X}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {X}. Scry 2. (Look at the top two cards of your
//! library, then put any number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 494c0c01ad61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Condescend
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_pays(&counter(target()), its_controller(), mana("{X}")),
            scry(you(), 2),
        ]))])
    .card();
