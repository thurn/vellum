// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien's Stampede {4}{G}{G}
//! Sorcery
//!
//! Each creature you control gains vigilance, trample, and melee until end of turn. (Whenever a
//! creature with melee attacks, it gets +1/+1 until end of turn for each opponent you attacked this
//! combat.)
//! At the beginning of the next main phase this turn, draw a card for each player who was dealt
//! combat damage this turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViviensStampede
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
            Modification::grant(0),
        ],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::MELEE])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
