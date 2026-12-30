// Generated from the card store by `just card header`: notes go below the end marker.
//! Aspect of Wolf {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +X/+Y, where X is half the number of Forests you control, rounded down,
//! and Y is half the number of Forests you control, rounded up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of Forests you control".
static FORESTS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Forest),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::AspectOfWolf
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPtBy {
                power: &Amount::Half {
                    of: &FORESTS,
                    round_up: false,
                },
                toughness: &Amount::Half {
                    of: &FORESTS,
                    round_up: true,
                },
                signs: PtSigns::Plus,
            }],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
