// Generated from the card store by `just card header`: notes go below the end marker.
//! Obelisk of Urd {6}
//! Artifact
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! As this artifact enters, choose a creature type.
//! Creatures you control of the chosen type get +2/+2.
// End of the generated card header.
// Phase draft 6acd8d6fe48a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObeliskOfUrd
    .keywords(Keywords::CONVOKE)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();
