// Generated from the card store by `just card header`: notes go below the end marker.
//! Etched Champion {3}
//! Artifact Creature — Soldier, 2/2
//!
//! Metalcraft — This creature has protection from each color as long as you control three or more
//! artifacts.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtchedChampion
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::ALL))],
    })])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
