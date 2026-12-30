// Generated from the card store by `just card header`: notes go below the end marker.
//! Cait, Cage Brawler {R}{G}
//! Legendary Creature — Human Warrior, 1/1
//!
//! During your turn, Cait has indestructible.
//! Whenever Cait attacks, you and defending player each draw a card, then discard a card. Put two
//! +1/+1 counters on Cait if you discarded the card with the greatest mana value among those cards
//! or tied for greatest.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaitCageBrawler
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            draw(Players::YouAndDefendingPlayer, 1),
            discard(Players::YouAndDefendingPlayer, 1),
            if_then(
                Condition::All(&[
                    Condition::Compare(
                        Amount::DiscardedThisWayBy(Players::You),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    Condition::Compare(
                        Amount::Greatest(Stat::ManaValue, &Objects::DiscardedBy(&Players::You)),
                        Comparison::AtLeast,
                        Amount::Greatest(
                            Stat::ManaValue,
                            &Objects::DiscardedBy(&Players::DefendingPlayer),
                        ),
                    ),
                ]),
                &add_counters(this(), CounterKind::PlusOne, 2),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAIT: &str = Card::CaitCageBrawler;

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[CAIT])
    }

    pub const SCENARIOS: &[Scenario] = &[
        setup("Cait gets counters when her controller discards the higher mana value")
            .library(P0, &[Card::GrizzlyBears, Card::Island, Card::Island])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAIT),
                Resolve,
                ME.picks(Card::GrizzlyBears),
                ME.counters(CAIT, CounterKind::PlusOne, 2),
            ]),
        setup("Cait's controller still holds their discard while the defending player chooses")
            .library(P0, &[Card::GrizzlyBears, Card::Island, Card::Island])
            .hand(P1, &[Card::HillGiant])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAIT),
                Resolve,
                ME.picks(Card::GrizzlyBears),
                ME.has(Zone::Hand, Card::GrizzlyBears, 1),
                THEM.picks(Card::HillGiant),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                ME.counters(CAIT, CounterKind::PlusOne, 0),
            ]),
        setup("Cait compares a discard the defending player reveals and keeps on their library")
            .interaction(&[Card::NephaliaAcademy])
            .library(P0, &[Card::Island; 3])
            .battlefield(P1, &[Card::NephaliaAcademy])
            .library(P1, &[Card::GrizzlyBears, Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAIT),
                Resolve,
                THEM.yes(),
                THEM.has(Zone::Library, Card::GrizzlyBears, 1),
                ME.counters(CAIT, CounterKind::PlusOne, 0),
            ]),
        setup("Cait gets counters when both discard the same mana value")
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAIT),
                Resolve,
                ME.counters(CAIT, CounterKind::PlusOne, 2),
            ]),
        setup("Cait gets no counters when the defending player discards the higher mana value")
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::GrizzlyBears, Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAIT),
                Resolve,
                ME.counters(CAIT, CounterKind::PlusOne, 0),
            ]),
    ];
}
