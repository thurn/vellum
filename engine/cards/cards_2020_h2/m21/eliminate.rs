// Generated from the card store by `just card header`: notes go below the end marker.
//! Eliminate {1}{B}
//! Instant
//!
//! Destroy target creature or planeswalker with mana value 3 or less.
// End of the generated card header.
// Provisional (unread 614b796f5723, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Eliminate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
                Filter::All(&[Filter::Types(Types::PLANESWALKER), mana_value_at_most(3)]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
