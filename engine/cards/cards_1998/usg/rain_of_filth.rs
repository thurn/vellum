// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Filth {B}
//! Instant
//!
//! Until end of turn, lands you control gain "Sacrifice this land: Add {B}."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfFilth
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::mana(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        ManaSet::one(ManaColor::Black),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;



    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a tapped land can be sacrificed for black mana after Rain of Filth resolves",
    )
    .interaction(&[Card::DarkRitual])
    .battlefield(P0, &[Card::Swamp])
    .hand(P0, &[Card::RainOfFilth, Card::DarkRitual])
    .actions(&[
        ME.casts(Card::RainOfFilth),
        ME.tapped(Card::Swamp, 1),
        Resolve,
        ME.casts(Card::DarkRitual),
        ME.has(Zone::Graveyard, Card::Swamp, 1),
        Resolve,
        ME.mana(ManaColor::Black, 3),
    ])];
}
