// Generated from the card store by `just card header`: notes go below the end marker.
//! Scattershot {2}{R}
//! Instant
//!
//! Scattershot deals 1 damage to target creature.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Provisional (unread e6778e0eeefd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scattershot
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
        Ability::storm(),
    ])
    .card();
