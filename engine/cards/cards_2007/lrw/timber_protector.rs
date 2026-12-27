// Generated from the card store by `just card header`: notes go below the end marker.
//! Timber Protector {4}{G}
//! Creature — Treefolk Warrior, 4/6
//!
//! Other Treefolk creatures you control get +1/+1.
//! Other Treefolk and Forests you control have indestructible.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimberProtector
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Treefolk),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Treefolk),
                    Filter::Subtype(Subtype::Forest),
                ]),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
    ])
    .card();
