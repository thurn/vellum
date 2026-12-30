// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnage Interpreter {1}{B/R}{B/R}
//! Creature — Devil Detective, 3/3
//!
//! When this creature enters, discard your hand, then investigate four times. (To investigate,
//! create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
//! As long as you have one or fewer cards in hand, this creature gets +2/+2 and has menace.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::CarnageInterpreter
    .abilities(&[
        when_enters(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            do_times(&Amount::Fixed(4), &investigate()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::AtMost,
                Amount::Fixed(1),
            )),
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
