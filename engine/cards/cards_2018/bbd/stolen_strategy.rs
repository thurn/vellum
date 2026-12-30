// Generated from the card store by `just card header`: notes go below the end marker.
//! Stolen Strategy {4}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, exile the top card of each opponent's library. Until end of
//! turn, you may cast spells from among those exiled cards, and you may spend mana as though it
//! were mana of any color to cast those spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StolenStrategy
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            exile(top_of_library(&Players::EachOpponent, 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.any_color(),
            ),
        ])),
    ])
    .card();
