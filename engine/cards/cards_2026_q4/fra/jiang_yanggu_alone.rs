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

const A_LONE_ATTACKER: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::AttackingPlayer(&Players::EachPlayer),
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
