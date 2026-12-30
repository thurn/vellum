// Generated from the card store by `just card header`: notes go below the end marker.
//! The Twelfth Doctor {3}{U}{R}
//! Legendary Creature — Time Lord Doctor, 4/4
//!
//! The first spell you cast from anywhere other than your hand each turn has demonstrate. (When you
//! cast that spell, you may copy it. If you do, choose an opponent to also copy it. A copy of a
//! permanent spell becomes a token.)
//! Whenever you copy a spell, put a +1/+1 counter on The Twelfth Doctor.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The first spell you cast from anywhere other than your hand each turn has demonstrate."
static FIRST_FROM_ELSEWHERE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantFirstCastAbility {
        spells: Filter::CastFromOutsideHand,
        grant: GrantIx::new(0),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TheTwelfthDoctor
    .abilities(&[
        Ability::rule_change(&FIRST_FROM_ELSEWHERE),
        Ability::triggered(&Trigger::copies(Players::You, Filter::Any)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .grants(&[Ability::DEMONSTRATE])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOCTOR: &str = Card::TheTwelfthDoctor;
    const THINK: &str = Card::ThinkTwice;
    const TWINCAST: &str = Card::Twincast;
    const ISLAND: &str = Card::Island;

    /// `P0` casts Think Twice from the graveyard for its flashback cost.
    const FLASHES_BACK: Action = Action::Cast {
        player: P0,
        card: THINK,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // Think Twice is cast from the hand for {1}{U} and from the graveyard for {2}{U}.
        Scenario::new("the first spell cast from outside the hand is copied by both players")
            .interaction(&[THINK])
            .battlefield(P0, &[DOCTOR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[THINK])
            .library(P0, &[ISLAND; 5])
            .library(P1, &[ISLAND; 3])
            .actions(&[
                ME.casts(THINK),
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                FLASHES_BACK,
                stack(2),
                Resolve,
                ME.yes(),
                // The spell, two copies and the ability that triggered on the one copy that is yours.
                stack(4),
                Resolve,
                ME.counters(DOCTOR, CounterKind::PlusOne, 1),
                Resolve,
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 3),
                THEM.has_cards(Zone::Hand, 1),
                ME.has(Zone::Exile, THINK, 1),
            ]),
        Scenario::new("the second spell cast from outside the hand has no demonstrate")
            .interaction(&[THINK])
            .battlefield(
                P0,
                &[DOCTOR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .graveyard(P0, &[THINK, THINK])
            .library(P0, &[ISLAND; 5])
            .actions(&[
                FLASHES_BACK,
                stack(2),
                Resolve,
                ME.no(),
                Resolve,
                FLASHES_BACK,
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                THEM.has_cards(Zone::Hand, 0),
                ME.counters(DOCTOR, CounterKind::PlusOne, 0),
            ]),
        // Only the copy counts: neither spell cast from the hand puts a counter.
        Scenario::new("a spell copied some other way puts a counter on The Twelfth Doctor")
            .interaction(&[THINK, TWINCAST])
            .battlefield(P0, &[DOCTOR, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[THINK, TWINCAST])
            .library(P0, &[ISLAND; 5])
            .actions(&[
                ME.casts(THINK),
                ME.casts(TWINCAST),
                stack(2),
                Resolve,
                stack(3),
                Resolve,
                ME.counters(DOCTOR, CounterKind::PlusOne, 1),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
