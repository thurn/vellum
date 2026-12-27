// Generated from the card store by `just card header`: notes go below the end marker.
//! Halimar Wavewatch {1}{U}
//! Creature — Merfolk Soldier, 0/3
//!
//! Level up {2} ({2}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-4
//! 0/6
//! LEVEL 5+
//! 6/6
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HalimarWavewatch
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{2}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 4>(&[Modification::SetBasePt(
            &Amount::Fixed(0),
            &Amount::Fixed(6),
        )])),
        Ability::static_ability(&LayerSpec::leveled_from::<5>(&[
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
            Modification::AddKeywords(Keywords::ISLANDWALK),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
