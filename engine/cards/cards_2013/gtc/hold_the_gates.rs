// Generated from the card store by `just card header`: notes go below the end marker.
//! Hold the Gates {2}{W}
//! Enchantment
//!
//! Creatures you control get +0/+1 for each Gate you control and have vigilance.
// End of the generated card header.
// Provisional (unread 7afb8c141651, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoldTheGates
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[
            Modification::pt_by(
                &Amount::Fixed(0),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Gate),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            ),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .card();
