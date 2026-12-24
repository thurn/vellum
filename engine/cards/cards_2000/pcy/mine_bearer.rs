// Generated from the card store by `just card header`: notes go below the end marker.
//! Mine Bearer {2}{W}
//! Creature — Human Soldier, 1/1
//!
//! {T}, Sacrifice this creature: Destroy target attacking creature.
// End of the generated card header.
// Provisional (unread 4cc335b0cf35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MineBearer
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&destroy(target()))])
    .card();
