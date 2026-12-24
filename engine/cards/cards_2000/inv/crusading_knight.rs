// Generated from the card store by `just card header`: notes go below the end marker.
//! Crusading Knight {2}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! Protection from black
//! This creature gets +1/+1 for each Swamp your opponents control.
// End of the generated card header.
// Provisional (unread 89a47c1093c8, rulings, ui): `just set debt` says what is left to settle.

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
