// Generated from the card store by `just card header`: notes go below the end marker.
//! Disembowel {X}{B}
//! Instant
//!
//! Destroy target creature with mana value X.
// End of the generated card header.
// Provisional (unread 7e767e632428, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disembowel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is_x()]),
        ))
        .effect(&destroy(target()))])
    .card();
