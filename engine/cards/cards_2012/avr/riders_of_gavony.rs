// Generated from the card store by `just card header`: notes go below the end marker.
//! Riders of Gavony {2}{W}{W}
//! Creature — Human Knight, 3/3
//!
//! Vigilance
//! As this creature enters, choose a creature type.
//! Human creatures you control have protection from creatures of the chosen type.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RidersOfGavony
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Human),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(&Filter::All(
                &[
                    Filter::Types(Types::CREATURE),
                    Filter::Chosen(ChosenKind::CreatureType),
                ],
            )))],
        }),
    ])
    .card();
