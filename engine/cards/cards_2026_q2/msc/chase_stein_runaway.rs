// Generated from the card store by `just card header`: notes go below the end marker.
//! Chase Stein, Runaway {1}{R}
//! Legendary Creature — Human Hero, 2/2
//!
//! {T}, Discard a card: Exile the top card of your library. Until the end of your next turn, you
//! may play that card.
// End of the generated card header.
// Phase draft 83d48e6c1569: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaseSteinRunaway
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&sequence(&[
        exile(top_of_library(&you(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .card();
