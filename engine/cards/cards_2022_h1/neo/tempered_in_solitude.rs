// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempered in Solitude {1}{R}
//! Enchantment
//!
//! Whenever a creature you control attacks alone, exile the top card of your library. You may play
//! that card this turn.
// End of the generated card header.
// Phase draft 5687f4056860: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::TemperedInSolitude
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        exile(top_of_library(&you(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played().worded_this_turn(),
        ),
    ]))])
    .card();
