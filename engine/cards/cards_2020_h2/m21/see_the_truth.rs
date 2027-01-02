// Generated from the card store by `just card header`: notes go below the end marker.
//! See the Truth {1}{U}
//! Sorcery
//!
//! Look at the top three cards of your library. Put one of those cards into your hand and the rest
//! on the bottom of your library in any order. If this spell was cast from anywhere other than your
//! hand, put each of those cards into your hand instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A copy was never cast. A cast from another player's hand or from outside the game is one
/// from anywhere other than your hand too.
const NOT_FROM_HAND: Condition = Condition::All(&[
    Condition::Cast(Objects::This),
    Condition::Not(&Condition::CastFrom(Objects::This, Zone::Hand)),
]);

pub static CARD: CardDef = Printed::SeeTheTruth
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        3,
        Taken::PutIf {
            base: 1,
            condition: &NOT_FROM_HAND,
            instead: 3,
        },
        LibraryOrder::Any,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "cast from another player's hand with Sen Triplets, puts all three cards into your hand",
    )
    .interaction(&[Card::SenTriplets])
    .at(2, P1, TurnStep::End)
    .battlefield(P0, &[Card::SenTriplets, Card::Island, Card::Island])
    .hand(P1, &[Card::SeeTheTruth])
    .library(P0, &[Card::Island; 4])
    .library(P1, &[Card::Swamp; 4])
    .actions(&[
        advance_to(3, TurnStep::PrecombatMain),
        ME.casts(Card::SeeTheTruth),
        Resolve,
        ME.has(Zone::Hand, Card::Island, 4),
    ])];
}
