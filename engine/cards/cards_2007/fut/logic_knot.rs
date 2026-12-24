// Generated from the card store by `just card header`: notes go below the end marker.
//! Logic Knot {X}{U}{U}
//! Instant
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Counter target spell unless its controller pays {X}.
// End of the generated card header.
// Phase draft f95c569e421c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LogicKnot
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_pays(
            &counter(target()),
            its_controller(),
            mana("{X}"),
        ))])
    .card();
