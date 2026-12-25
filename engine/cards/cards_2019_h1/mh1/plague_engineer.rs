// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Engineer {2}{B}
//! Creature — Phyrexian Carrier, 2/2
//!
//! Deathtouch
//! As this creature enters, choose a creature type.
//! Creatures of the chosen type your opponents control get -1/-1.
// End of the generated card header.
// Provisional (unread ed04381465af, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueEngineer
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
    ])
    .card();
