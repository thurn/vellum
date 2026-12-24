// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural End {2}{G}
//! Instant
//!
//! Destroy target artifact or enchantment. You gain 3 life.
// End of the generated card header.
// Provisional (unread 9effad4c689e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturalEnd
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
