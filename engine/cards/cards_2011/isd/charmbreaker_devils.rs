// Generated from the card store by `just card header`: notes go below the end marker.
//! Charmbreaker Devils {5}{R}
//! Creature — Devil, 4/4
//!
//! At the beginning of your upkeep, return an instant or sorcery card at random from your graveyard
//! to your hand.
//! Whenever you cast an instant or sorcery spell, this creature gets +4/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CharmbreakerDevils
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose_at_random(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            )),
            return_to_hand(those()),
        ])),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&modify(
            this(),
            &[Modification::ModifyPt(4, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Charmbreaker Devils gets +4/+0 when its controller casts an instant")
        .interaction(&[Card::GiantGrowth])
        .hand(P0, &[Card::GiantGrowth])
        .battlefield(P0, &[Card::CharmbreakerDevils, Card::Forest])
        .actions(&[
            ME.casts(Card::GiantGrowth),
            Resolve,
            Resolve,
            ME.pt(Card::CharmbreakerDevils, 11, 7),
        ])];
}
