// Generated from the card store by `just card header`: notes go below the end marker.
//! Airship Crash {2}{G}
//! Instant
//!
//! Destroy target artifact, enchantment, or creature with flying.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirshipCrash
    .abilities(&[
        Ability::spell()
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
            .effect(&destroy(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
