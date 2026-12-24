// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Cloudchaser {3}{W}
//! Creature — Bird Soldier, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, destroy target enchantment.
// End of the generated card header.
// Provisional (unread 0031c759b978, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenCloudchaser
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
