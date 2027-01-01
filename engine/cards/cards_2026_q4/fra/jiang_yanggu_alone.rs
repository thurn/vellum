// Generated from the card store by `just card header`: notes go below the end marker.
//! Jiang Yanggu, Alone {4}{R}
//! Legendary Creature — Human Berserker, 4/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever a creature you control attacks a player alone, discard a card, then draw a card. Then
//! put a +1/+1 counter on that creature for each card you've discarded this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const A_LONE_ATTACKER: Trigger = Trigger::attacks_a_player_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::JiangYangguAlone
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&A_LONE_ATTACKER).effect(&sequence(&[
        discard(you(), 1),
        draw(you(), 1),
        Effect::AddCounters {
            objects: that_card(),
            kind: CounterKind::PlusOne,
            count: Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Two creatures attacking different players alone each trigger Jiang Yanggu",
    )
    .interaction(&[Card::PillarfieldOx])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .seats(4)
    .life(P0, 40)
    .battlefield(P0, &[Card::JiangYangguAlone, Card::PillarfieldOx])
    .hand(P0, &[Card::Forest, Card::Forest])
    .library(P0, &[Card::Island; 20])
    .life(P1, 40)
    .library(P1, &[Card::Island; 20])
    .life(P2, 40)
    .library(P2, &[Card::Island; 20])
    .life(P3, 40)
    .library(P3, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::choose(P0, DecisionKind::Attacker, Card::JiangYangguAlone),
        Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P3 }),
        Action::choose(P0, DecisionKind::Attacker, Card::PillarfieldOx),
        Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P2 }),
        Action::choose(P0, DecisionKind::TriggerOrder, Card::JiangYangguAlone),
        Action::choose(P0, DecisionKind::ChooseObject, Card::Forest),
        Action::choose(P0, DecisionKind::ChooseObject, Card::Forest),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::JiangYangguAlone,
            kind: CounterKind::PlusOne,
            count: 1,
        }),
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::PillarfieldOx,
            kind: CounterKind::PlusOne,
            count: 2,
        }),
    ])];
}
