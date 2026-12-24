// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark-Dweller Oracle {1}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! {1}, Sacrifice a creature: Exile the top card of your library. You may play that card this turn.
//! (You still pay its costs. You can play a land this way only if you have an available land play
//! remaining.)
// End of the generated card header.
// Provisional (unread d6bb573eca39, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkDwellerOracle
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&sequence(&[
        exile(top_of_library(&you(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played().worded_this_turn(),
        ),
    ]))])
    .card();
