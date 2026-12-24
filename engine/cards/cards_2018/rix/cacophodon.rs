// Generated from the card store by `just card header`: notes go below the end marker.
//! Cacophodon {3}{G}
//! Creature — Dinosaur, 2/5
//!
//! Enrage — Whenever this creature is dealt damage, untap target permanent.
// End of the generated card header.
// Provisional (unread 6f16b39509d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cacophodon
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&Effect::Untap(target()))])
    .card();
