// Generated from the card store by `just card header`: notes go below the end marker.
//! Marauding Knight {2}{B}{B}
//! Creature — Phyrexian Zombie Knight, 2/2
//!
//! Protection from white
//! This creature gets +1/+1 for each Plains your opponents control.
// End of the generated card header.
// Phase draft a67402ac1edb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraudingKnight
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
