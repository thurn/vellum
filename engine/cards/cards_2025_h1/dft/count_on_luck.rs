// Generated from the card store by `just card header`: notes go below the end marker.
//! Count on Luck {R}{R}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, exile the top card of your library. You may play that card this
//! turn.
// End of the generated card header.
// Provisional (unread 124a9dbba012, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CountOnLuck
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();
