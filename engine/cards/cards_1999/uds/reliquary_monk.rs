// Generated from the card store by `just card header`: notes go below the end marker.
//! Reliquary Monk {2}{W}
//! Creature — Human Monk Cleric, 2/2
//!
//! When this creature dies, destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 5ab17a099919, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReliquaryMonk
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
