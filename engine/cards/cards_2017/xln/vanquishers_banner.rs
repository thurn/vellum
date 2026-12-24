// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanquisher's Banner {5}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! Creatures you control of the chosen type get +1/+1.
//! Whenever you cast a creature spell of the chosen type, draw a card.
// End of the generated card header.
// Provisional (unread cbcef799149c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Chosen(ChosenKind::CreatureType),
        ])
    },
);

pub static CARD: CardDef = Printed::VanquishersBanner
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
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .card();
