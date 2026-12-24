// Generated from the card store by `just card header`: notes go below the end marker.
//! Overrule {X}{W}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {X}. You gain X life.
// End of the generated card header.
// Provisional (unread 258e60b57e6b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overrule
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_pays(&counter(target()), its_controller(), mana("{X}")),
            Effect::GainLife {
                player: you(),
                amount: Amount::X,
            },
        ]))])
    .card();
