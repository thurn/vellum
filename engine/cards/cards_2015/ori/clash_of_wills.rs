// Generated from the card store by `just card header`: notes go below the end marker.
//! Clash of Wills {X}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {X}.
// End of the generated card header.
// Provisional (unread b27f63a0690f, rulings, ui): `just set debt` says what is left to settle.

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
