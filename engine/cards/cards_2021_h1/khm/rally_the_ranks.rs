// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally the Ranks {1}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Creatures you control of the chosen type get +1/+1.
// End of the generated card header.
// Phase draft b46d64e8f782: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RallyTheRanks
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
