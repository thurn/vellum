// Generated from the card store by `just card header`: notes go below the end marker.
//! Abolish {1}{W}{W}
//! Instant
//!
//! You may discard a Plains card rather than pay this spell's mana cost.
//! Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Abolish
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::discard(Filter::Subtype(Subtype::Plains))],
    )])
    .card();
