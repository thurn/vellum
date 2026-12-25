// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural State {G}
//! Instant
//!
//! Destroy target artifact or enchantment with mana value 3 or less.
// End of the generated card header.
// Provisional (unread d1e9e11a6693, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturalState
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most(3)]),
                Filter::All(&[Filter::Types(Types::ENCHANTMENT), mana_value_at_most(3)]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
