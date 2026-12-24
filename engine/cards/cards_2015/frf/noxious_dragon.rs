// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Dragon {4}{B}{B}
//! Creature — Dragon, 4/4
//!
//! Flying
//! When this creature dies, you may destroy target creature with mana value 3 or less.
// End of the generated card header.
// Provisional (unread d33d5e9826b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoxiousDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
