// Generated from the card store by `just card header`: notes go below the end marker.
//! The Third Doctor {2}{G}{U}
//! Legendary Creature — Time Lord Doctor, 2/2
//!
//! Trample
//! The Third Doctor gets +1/+1 for each noncreature token you control.
//! When The Third Doctor enters, create your choice of a Clue token, a Food token, or a Treasure
//! token.
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::{CLUE, FOOD, TREASURE};

/// "Noncreature token you control."
const NONCREATURE_TOKENS: Objects = permanents(Filter::All(&[
    Filter::Not(&Filter::Types(Types::CREATURE)),
    Filter::Whose(&Players::You),
    Filter::Token,
]));

pub static CARD: CardDef = Printed::TheThirdDoctor
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Count(&NONCREATURE_TOKENS),
                &Amount::Count(&NONCREATURE_TOKENS),
            )],
        }),
        when_enters(&one_of(&[
            create_tokens(you(), &CLUE, 1),
            create_tokens(you(), &FOOD, 1),
            create_tokens(you(), &TREASURE, 1),
        ])),
    ])
    .card()
    .creating(&[&CLUE, &FOOD, &TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
