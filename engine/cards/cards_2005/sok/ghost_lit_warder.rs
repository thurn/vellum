// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost-Lit Warder {1}{U}
//! Creature — Spirit, 1/1
//!
//! {3}{U}, {T}: Counter target spell unless its controller pays {2}.
//! Channel — {3}{U}, Discard this card: Counter target spell unless its controller pays {4}.
// End of the generated card header.
// Provisional (unread 6049762777b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostLitWarder
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{2}"))),
        Ability::channel(mana("{3}{U}"))
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{4}"))),
    ])
    .card();
