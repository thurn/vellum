// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnath, Locus of Creation {R}{G}{W}{U}
//! Legendary Creature — Elemental, 4/4
//!
//! When Omnath enters, draw a card.
//! Landfall — Whenever a land you control enters, you gain 4 life if this is the first time this
//! ability has resolved this turn. If it's the second time, add {R}{G}{W}{U}. If it's the third
//! time, Omnath deals 4 damage to each opponent and each planeswalker you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TriggerEvent};

/// "The `n`th time this ability has resolved this turn".
const fn time(n: u8) -> Condition {
    Condition::Compare(
        Amount::TimesResolvedThisTurn,
        Comparison::Equal,
        Amount::Fixed(n),
    )
}

/// "Each planeswalker you don't control".
const THEIR_PLANESWALKERS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::PLANESWALKER),
    Filter::Not(&Filter::Whose(&Players::You)),
]));

pub static CARD: CardDef = Printed::OmnathLocusOfCreation
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&sequence(&[
            if_then(time(1), &gain_life(you(), 4)),
            if_then(
                time(2),
                &sequence(&[
                    add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
                    add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(1)),
                    add_mana_of_kind(you(), ManaColor::White, Amount::Fixed(1)),
                    add_mana_of_kind(you(), ManaColor::Blue, Amount::Fixed(1)),
                ]),
            ),
            if_then(
                time(3),
                &Effect::DealDamage {
                    to: Recipients::Both(Players::EachOpponent, THEIR_PLANESWALKERS),
                    amount: Amount::Fixed(4),
                },
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OMNATH: &str = Card::OmnathLocusOfCreation;
    const AZUSA: &str = Card::AzusaLostButSeeking;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Omnath gains life, then adds mana, then deals damage, then does nothing")
            .interaction(&[Card::AzusaLostButSeeking, Card::Explore])
            .battlefield(P0, &[OMNATH, AZUSA, Card::Forest, Card::Forest])
            .hand(
                P0,
                &[
                    Card::Explore,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::Explore),
                Resolve,
                ME.plays(Card::Forest),
                Resolve,
                ME.life(24),
                ME.plays(Card::Forest),
                Resolve,
                ME.life(24),
                THEM.life(20),
                ME.plays(Card::Forest),
                Resolve,
                THEM.life(16),
                ME.plays(Card::Forest),
                Resolve,
                ME.life(24),
                THEM.life(16),
            ]),
        // A countered ability did not resolve, so the next one is still the second.
        Scenario::new("A countered Omnath trigger is not counted as a resolution")
            .interaction(&[Card::AzusaLostButSeeking, Card::Stifle])
            .battlefield(P0, &[OMNATH, AZUSA])
            .battlefield(P1, &[Card::Island])
            .hand(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .hand(P1, &[Card::Stifle])
            .actions(&[
                ME.plays(Card::Forest),
                Resolve,
                ME.life(24),
                ME.plays(Card::Forest),
                THEM.casts(Card::Stifle),
                ME.plays(Card::Forest),
                Resolve,
                ME.life(24),
                THEM.life(20),
            ]),
    ];
}
