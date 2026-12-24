// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwynen, Gilt-Leaf Daen {2}{G}{G}
//! Legendary Creature — Elf Warrior, 3/4
//!
//! Reach (This creature can block creatures with flying.)
//! Other Elf creatures you control get +1/+1.
//! Whenever Dwynen attacks, you gain 1 life for each attacking Elf you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwynenGiltLeafDaen
    .keywords(Keywords::REACH)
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
        whenever_attacks(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Elf),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ]))),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
