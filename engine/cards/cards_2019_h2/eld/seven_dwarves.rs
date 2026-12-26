// Generated from the card store by `just card header`: notes go below the end marker.
//! Seven Dwarves {1}{R}
//! Creature — Dwarf, 2/2
//!
//! This creature gets +1/+1 for each other creature named Seven Dwarves you control.
//! A deck can have up to seven cards named Seven Dwarves.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SevenDwarves
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Named("Seven Dwarves"),
                ])))),
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Named("Seven Dwarves"),
                ])))),
                PtSigns::Plus,
            )],
        }),
        Ability::up_to_in_deck(7),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
