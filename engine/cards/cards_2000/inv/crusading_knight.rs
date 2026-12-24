// Generated from the card store by `just card header`: notes go below the end marker.
//! Crusading Knight {2}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! Protection from black
//! This creature gets +1/+1 for each Swamp your opponents control.
// End of the generated card header.
// Phase draft 89a47c1093c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrusadingKnight
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
