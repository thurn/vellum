// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinneret and Spiderling {R}
//! Legendary Creature — Spider Human Hero, 1/2
//!
//! Whenever you attack with two or more Spiders, put a +1/+1 counter on Spinneret and Spiderling.
//! Whenever Spinneret and Spiderling deals 4 or more damage, exile the top card of your library.
//! Until the end of your next turn, you may play that card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinneretAndSpiderling
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Subtype(Subtype::Spider),
            Declared::at_least(2),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::deals_at_least(vellum_card::Subject::This, 4)).effect(
            &sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPINNERET: &str = Card::SpinneretAndSpiderling;
    /// Three Spiders with no ability that matters here.
    const SPIDERS: [&str; 3] = [
        Card::BroodWeaver,
        Card::JungleWeaver,
        Card::StingerflingSpider,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Three other Spiders attacking put a counter on Spinneret and Spiderling")
            .interaction(&SPIDERS)
            .battlefield(P0, &[SPINNERET, SPIDERS[0], SPIDERS[1], SPIDERS[2]])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SPIDERS[0]),
                ME.attacks_with(SPIDERS[1]),
                ME.attacks_with(SPIDERS[2]),
                ME.done_attacking(),
                Resolve,
                ME.counters(SPINNERET, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("Spinneret and Spiderling attacking with one other creature is one Spider")
            .battlefield(P0, &[SPINNERET, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SPINNERET),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                ME.counters(SPINNERET, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("A card Spinneret and Spiderling exiled can be played on your next turn")
            .permanents(
                P0,
                &[Permanent::new(SPINNERET).counters(CounterKind::PlusOne, 3)],
            )
            .library(P0, &[Card::Forest, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SPINNERET),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.has(Zone::Exile, Card::Forest, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
            ]),
    ];
}
