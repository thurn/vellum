// Generated from the card store by `just card header`: notes go below the end marker.
//! Realmwright {U}
//! Creature — Vedalken Wizard, 1/1
//!
//! As this creature enters, choose a basic land type.
//! Lands you control are the chosen type in addition to their other types.
// End of the generated card header.
// Provisional (unread 782a24f1bc12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Realmwright
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::BasicLandType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::BasicLandType,
                set: false,
            }],
        }),
    ])
    .card();
