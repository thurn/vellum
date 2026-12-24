// Generated from the card store by `just card header`: notes go below the end marker.
//! Chronicle of Victory {6}
//! Legendary Artifact
//!
//! As Chronicle of Victory enters, choose a creature type.
//! Creatures you control of the chosen type get +2/+2 and have first strike and trample.
//! Whenever you cast a spell of the chosen type, draw a card.
// End of the generated card header.
// Provisional (unread 660365f6261d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChronicleOfVictory
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE)),
            ],
        }),
        Ability::triggered(
            &const { Trigger::casts(Players::You, Filter::Chosen(ChosenKind::CreatureType)) },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
