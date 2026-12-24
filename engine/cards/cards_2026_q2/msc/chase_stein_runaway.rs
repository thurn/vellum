// Generated from the card store by `just card header`: notes go below the end marker.
//! Chase Stein, Runaway {1}{R}
//! Legendary Creature — Human Hero, 2/2
//!
//! {T}, Discard a card: Exile the top card of your library. Until the end of your next turn, you
//! may play that card.
// End of the generated card header.
// Provisional (unread 83d48e6c1569, rulings, ui): `just set debt` says what is left to settle.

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
