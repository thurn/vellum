// Generated from the card store by `just card header`: notes go below the end marker.
//! Glen Elendra Liege {1}{U/B}{U/B}{U/B}
//! Creature — Faerie Knight, 2/3
//!
//! Flying
//! Other blue creatures you control get +1/+1.
//! Other black creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread a53d2b4b829e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlenElendraLiege
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLUE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLACK),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
