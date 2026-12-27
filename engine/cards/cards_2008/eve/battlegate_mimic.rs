// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlegate Mimic {1}{R/W}
//! Creature — Shapeshifter, 2/1
//!
//! Whenever you cast a spell that's both red and white, this creature has base power and toughness
//! 4/2 until end of turn and gains first strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Filter = Filter::All(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::WHITE)]);

pub static CARD: CardDef = Printed::BattlegateMimic
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, BOTH)).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(2)),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
