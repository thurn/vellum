// Generated from the card store by `just card header`: notes go below the end marker.
//! Shower of Arrows {2}{G}
//! Instant
//!
//! Destroy target artifact, enchantment, or creature with flying. Scry 1.
// End of the generated card header.
// Provisional (unread 48776d887330, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShowerOfArrows
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), scry(you(), 1)]))])
    .card();
