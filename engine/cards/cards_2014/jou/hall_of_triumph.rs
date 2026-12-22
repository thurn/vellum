// Generated from the card store by `just card header`: notes go below the end marker.
//! Hall of Triumph {3}
//! Legendary Artifact
//!
//! As Hall of Triumph enters, choose a color.
//! Creatures you control of the chosen color get +1/+1.
// End of the generated card header.
// Phase draft a0ec3776aaa5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallOfTriumph
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::Color),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
