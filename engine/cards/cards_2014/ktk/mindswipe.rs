// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindswipe {X}{U}{R}
//! Instant
//!
//! Counter target spell unless its controller pays {X}. Mindswipe deals X damage to that spell's
//! controller.
// End of the generated card header.
// Provisional (unread 1ea991061548, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindswipe
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_pays(&counter(target()), its_controller(), mana("{X}")),
            Effect::DealDamage {
                to: Recipients::Players(controller_of(target())),
                amount: Amount::X,
            },
        ]))])
    .card();
