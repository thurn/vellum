// Generated from the card store by `just card header`: notes go below the end marker.
//! Don't Make a Sound {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2}. If they do, surveil 2. (Look at the top two
//! cards of your library, then put any number of them into your graveyard and the rest on top of
//! your library in any order.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DontMakeASound
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{2}")),
            if_then(Condition::Did, &surveil(you(), 2)),
        ]))])
    .card();
