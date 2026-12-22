// Generated from the card store by `just card header`: notes go below the end marker.
//! Instruments of War {4}
//! Artifact
//!
//! Flash
//! As this artifact enters, choose a creature type.
//! Creatures you control of the chosen type get +1/+1.
// End of the generated card header.
// Phase draft 0752416c8abb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InstrumentsOfWar
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
