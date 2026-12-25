// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraben Exorcism {1}{W}
//! Instant
//!
//! Exile target Spirit, creature with disturb, or enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrabenExorcism
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::HasDisturb]),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
