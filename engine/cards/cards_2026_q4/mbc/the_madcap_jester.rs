// Generated from the card store by `just card header`: notes go below the end marker.
//! The Madcap Jester {1}{U}{B}{R}
//! Legendary Creature — Clown Wizard, 3/2
//!
//! Whenever The Madcap Jester attacks, each opponent exiles the top card of their library.
//! Whenever a spell or ability you control causes one or more cards to be exiled from an opponent's
//! library, you may play those cards until the end of your next turn. Mana of any type can be spent
//! to cast spells this way.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMadcapJester
    .abilities(&[
        whenever_attacks(&exile(top_of_library(&each_opponent(), 1))),
        Ability::triggered(&Trigger::exiled_from_library(
            Players::You,
            Players::EachOpponent,
        ))
        .effect(&permit_cast(
            you(),
            Objects::Carried,
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played().any_mana(),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JESTER: &str = Card::TheMadcapJester;
    const ELK: &str = Prop::Vanilla;
    const SEER: &str = Card::VisceraSeer;
    const LAELIA: &str = Card::LaeliaTheBladeReforged;

    pub const SCENARIOS: &[Scenario] = &[
        // Each library is an event of its own, and red mana pays for the black spell.
        Scenario::new("each of two opponents exiles a card, and you play both with any mana")
            .seats(3)
            .interaction(&[SEER])
            .battlefield(P0, &[JESTER, Card::Mountain])
            .library(P1, &[SEER, Card::Island])
            .library(P2, &[Card::Forest, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(JESTER),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                stack(1),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, JESTER),
                stack(2),
                THEM.has(Zone::Exile, SEER, 1),
                Player(P2).has(Zone::Exile, Card::Forest, 1),
                Resolve,
                Resolve,
                stack(0),
                advance_to(1, TurnStep::PostcombatMain),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
                ME.casts(SEER),
                Resolve,
                ME.controls(SEER, 1),
            ]),
        Scenario::new("a card exiled from your own library doesn't trigger The Madcap Jester")
            .interaction(&[LAELIA])
            .battlefield(P0, &[JESTER, LAELIA])
            .library(P0, &[ELK, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LAELIA),
                ME.done_attacking(),
                Resolve,
                ME.has(Zone::Exile, ELK, 1),
                stack(1),
                Resolve,
                ME.counters(LAELIA, CounterKind::PlusOne, 1),
                stack(0),
            ]),
        // The opponent's own Jester exiles from your library, and their ability causes it.
        Scenario::new("cards an opponent's ability exiles don't trigger your Madcap Jester")
            .seats(3)
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[JESTER])
            .battlefield(P1, &[JESTER])
            .library(P0, &[ELK, Card::Island])
            .library(P2, &[ELK, Card::Island])
            .actions(&[
                THEM.attacks_with(JESTER),
                THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                stack(1),
                Resolve,
                THEM.chooses(DecisionKind::TriggerOrder, JESTER),
                // Two of theirs, one for each library, and none of yours.
                stack(2),
                Resolve,
                Resolve,
                stack(0),
            ]),
    ];
}
