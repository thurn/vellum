// Generated from the card store by `just card header`: notes go below the end marker.
//! Clash of Wills {X}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {X}.
// End of the generated card header.
// Phase draft b27f63a0690f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClashOfWills
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_pays(
            &counter(target()),
            its_controller(),
            mana("{X}"),
        ))])
    .card();
