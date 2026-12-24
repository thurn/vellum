// Generated from the card store by `just card header`: notes go below the end marker.
//! Annul {U}
//! Instant
//!
//! Counter target artifact or enchantment spell.
// End of the generated card header.
// Provisional (unread 1201209ad0e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Annul
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&counter(target()))])
    .card();
