// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashes of the Fallen {2}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! Each creature card in your graveyard has the chosen creature type in addition to its other
//! types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshesOfTheFallen
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                creature(),
                yours(),
                Filter::InZone(Zone::Graveyard),
            ])),
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: false,
            }],
        }),
    ])
    .card();
