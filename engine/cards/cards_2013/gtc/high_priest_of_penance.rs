// Generated from the card store by `just card header`: notes go below the end marker.
//! High Priest of Penance {W}{B}
//! Creature — Human Cleric, 1/1
//!
//! Whenever this creature is dealt damage, you may destroy target nonland permanent.
// End of the generated card header.
// Provisional (unread 0307083056a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighPriestOfPenance
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&may(you(), &destroy(target())))])
    .card();
