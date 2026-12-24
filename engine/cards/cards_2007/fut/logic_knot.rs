// Generated from the card store by `just card header`: notes go below the end marker.
//! Logic Knot {X}{U}{U}
//! Instant
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Counter target spell unless its controller pays {X}.
// End of the generated card header.
// Provisional (unread f95c569e421c, rulings, ui): `just set debt` says what is left to settle.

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
