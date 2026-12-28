// Generated from the card store by `just card header`: notes go below the end marker.
//! Painful Quandary {3}{B}{B}
//! Enchantment
//!
//! Whenever an opponent casts a spell, that player loses 5 life unless they discard a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PainfulQuandary
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(&unless(
            &lose_life(that_player(), 5),
            that_player(),
            Cost::of_parts(&[CostPart::discard(Filter::Any)]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const QUANDARY: &str = Card::PainfulQuandary;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The caster discards the last card of their hand and loses no life to Painful Quandary",
    )
    .hand(P0, &[Card::GrizzlyBears, Card::Island])
    .battlefield(P0, &[Card::Forest, Card::Forest])
    .battlefield(P1, &[QUANDARY])
    .actions(&[
        ME.casts(Card::GrizzlyBears),
        Resolve,
        ME.answers(DecisionKind::YesNo, Pick::Yes),
        ME.has(Zone::Graveyard, Card::Island, 1),
        ME.life(20),
        Resolve,
        ME.has(Zone::Battlefield, Card::GrizzlyBears, 1),
    ])];
}
