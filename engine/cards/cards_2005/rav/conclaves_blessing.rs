// Generated from the card store by `just card header`: notes go below the end marker.
//! Conclave's Blessing {3}{W}
//! Enchantment — Aura
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Enchant creature
//! Enchanted creature gets +0/+2 for each other creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConclavesBlessing
    .keywords(Keywords::CONVOKE)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Fixed(0),
                &Amount::Times(
                    2,
                    &Amount::Count(&Objects::ExceptThose(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])))),
                ),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
