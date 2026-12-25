// Generated from the card store by `just card header`: notes go below the end marker.
//! Feast of Dreams {1}{B}
//! Instant
//!
//! Destroy target enchanted creature or enchantment creature.
// End of the generated card header.
// Provisional (unread 73d15d75db6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeastOfDreams
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Enchanted { ours: false },
                ]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Types(Types::CREATURE),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
