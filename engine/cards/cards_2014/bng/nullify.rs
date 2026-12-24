// Generated from the card store by `just card header`: notes go below the end marker.
//! Nullify {U}{U}
//! Instant
//!
//! Counter target creature or Aura spell.
// End of the generated card header.
// Provisional (unread e18d9cc37231, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nullify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Aura),
            ]),
        ))
        .effect(&counter(target()))])
    .card();
