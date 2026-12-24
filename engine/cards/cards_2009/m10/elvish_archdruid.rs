// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Archdruid {1}{G}{G}
//! Creature — Elf Druid, 2/2
//!
//! Other Elf creatures you control get +1/+1.
//! {T}: Add {G} for each Elf you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishArchdruid
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elf),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Green,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Elf),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
