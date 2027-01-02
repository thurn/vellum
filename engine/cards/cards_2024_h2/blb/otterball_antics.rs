// Generated from the card store by `just card header`: notes go below the end marker.
//! Otterball Antics {1}{U}
//! Sorcery
//!
//! Create a 1/1 blue and red Otter creature token with prowess. If this spell was cast from
//! anywhere other than your hand, put a +1/+1 counter on that creature. (Whenever you cast a
//! noncreature spell, a creature with prowess gets +1/+1 until end of turn.)
//! Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static OTTER: CardDef = Token::OtterToken.abilities(&[Ability::prowess()]).card();

/// A copy was never cast. A cast from another player's hand or from outside the game is one
/// from anywhere other than your hand too.
const NOT_FROM_HAND: Condition = Condition::All(&[
    Condition::Cast(Objects::This),
    Condition::Not(&Condition::CastFrom(Objects::This, Zone::Hand)),
]);

pub static CARD: CardDef = Printed::OtterballAntics
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &OTTER, 1),
        if_then(
            NOT_FROM_HAND,
            &add_counters(those(), CounterKind::PlusOne, 1),
        ),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}"),
        parts: &[],
    }])
    .card()
    .creating(&[&OTTER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OTTER: &str = "Otter Token";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "cast from another player's hand with Sen Triplets, puts a +1/+1 counter on the Otter",
    )
    .interaction(&[Card::SenTriplets])
    .at(2, P1, TurnStep::End)
    .battlefield(P0, &[Card::SenTriplets, Card::Island, Card::Island])
    .hand(P1, &[Card::OtterballAntics])
    .library(P0, &[Card::Island; 4])
    .library(P1, &[Card::Swamp; 4])
    .actions(&[
        advance_to(3, TurnStep::PrecombatMain),
        ME.casts(Card::OtterballAntics),
        Resolve,
        ME.controls(OTTER, 1),
        ME.counters(OTTER, CounterKind::PlusOne, 1),
    ])];
}
