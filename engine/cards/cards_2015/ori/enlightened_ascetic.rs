// Generated from the card store by `just card header`: notes go below the end marker.
//! Enlightened Ascetic {1}{W}
//! Creature — Cat Monk, 1/1
//!
//! When this creature enters, you may destroy target enchantment.
// End of the generated card header.
// Provisional (unread 3f33db04600f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnlightenedAscetic
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
