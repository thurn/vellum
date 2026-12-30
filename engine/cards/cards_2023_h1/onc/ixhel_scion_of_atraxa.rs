// Generated from the card store by `just card header`: notes go below the end marker.
//! Ixhel, Scion of Atraxa {1}{W}{B}{G}
//! Legendary Creature — Phyrexian Angel, 2/5
//!
//! Flying, vigilance, toxic 2
//! Corrupted — At the beginning of your end step, each opponent who has three or more poison
//! counters exiles the top card of their library face down. You may look at and play those cards
//! for as long as they remain exiled, and you may spend mana as though it were mana of any color to
//! cast those spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each opponent who has three or more poison counters", read as the ability resolves.
const CORRUPTED_OPPONENTS: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Compare(
        Amount::PlayerCounters(Players::You, CounterKind::Poison),
        Comparison::AtLeast,
        Amount::Fixed(3),
    ),
);

pub static CARD: CardDef = Printed::IxhelScionOfAtraxa
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::toxic(2),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: top_of_library(&CORRUPTED_OPPONENTS, 1),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_color(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const IXHEL: &str = Card::IxhelScionOfAtraxa;
    const BOLT: &str = Card::LightningBolt;
    const ISLAND: &str = Card::Island;

    const fn poison(count: u8) -> Counters {
        Counters {
            kind: CounterKind::Poison,
            count,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only an opponent with three poison counters loses a card to Ixhel")
            .interaction(&[BOLT])
            .seats(3)
            .battlefield(P0, &[IXHEL, ISLAND])
            .player_counters(P1, &[poison(3)])
            .player_counters(P2, &[poison(2)])
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[Card::Forest, ISLAND, ISLAND])
            .library(P2, &[BOLT, ISLAND, ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                Player(P1).has_cards(Zone::Exile, 1),
                Player(P2).has_cards(Zone::Exile, 0),
            ]),
        Scenario::new("A land Ixhel exiled can be played on a later turn")
            .battlefield(P0, &[IXHEL])
            .player_counters(P1, &[poison(3)])
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[Card::Forest, ISLAND, ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
            ]),
        // An Island pays for the red spell, though Ixhel has left the battlefield.
        Scenario::new("A card Ixhel exiled can be cast after Ixhel leaves, with any color")
            .interaction(&[BOLT, Card::Unsummon])
            .battlefield(P0, &[IXHEL, ISLAND, ISLAND])
            .hand(P0, &[Card::Unsummon])
            .player_counters(P1, &[poison(3)])
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[BOLT, ISLAND, ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.casts(Card::Unsummon),
                Resolve,
                ME.controls(IXHEL, 0),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
    ];
}
