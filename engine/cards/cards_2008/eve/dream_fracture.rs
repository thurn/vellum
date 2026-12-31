// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Fracture {1}{U}{U}
//! Instant
//!
//! Counter target spell. Its controller draws a card.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamFracture
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            draw(controller_of(target()), 1),
            draw(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("Countering an opponent's Shock with Dream Fracture draws a card for each player's Lorescale Coatl")
.interaction(&[Card::LorescaleCoatl, Card::Shock])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::Island, Card::Island, Card::Island, Card::LorescaleCoatl])
    .hand(P0, &[Card::DreamFracture])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Mountain, Card::LorescaleCoatl])
    .hand(P1, &[Card::Shock])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P1, Card::Shock),
        Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
        Action::cast(P0, Card::DreamFracture),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(Card::DreamFracture), count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(Card::Shock), count: 1 }),
        Action::assert(Assertion::Counters { player: P0, card: Card::LorescaleCoatl, kind: CounterKind::PlusOne, count: 1 }),
        Action::assert(Assertion::Counters { player: P1, card: Card::LorescaleCoatl, kind: CounterKind::PlusOne, count: 1 }),
        Action::assert(Assertion::Life { player: P0, life: 20 }),
        Action::assert(Assertion::Life { player: P1, life: 20 }),
    ]),
    ];
}
