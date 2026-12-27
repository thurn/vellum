// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Primordial {5}{G}{G}
//! Creature — Avatar, 6/8
//!
//! Reach
//! When this creature enters, for each opponent, destroy target noncreature permanent that player
//! controls. Search your library for up to X Forest cards, where X is the number of permanents
//! destroyed this way, put those cards onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE: Filter = Filter::Not(&Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::SylvanPrimordial
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::permanent(NONCREATURE).one_for_each_opponent())
        .effect(&sequence(&[
            destroy(target()),
            Effect::Search {
                player: Players::You,
                filter: Filter::Subtype(Subtype::Forest),
                count: Amount::DestroyedThisWay,
                found: Found::OntoBattlefieldTapped,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRIMORDIAL: &str = Card::SylvanPrimordial;
    const ISLAND: &str = Card::Island;
    const TRICKSTER: &str = Card::CosisTrickster;
    const FOREST: &str = Card::Forest;
    const SEVEN_FORESTS: &[&str] = &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST];

    pub const SCENARIOS: &[Scenario] = &[
        // The third player has only a creature, so no target is required of them.
        Scenario::new("Sylvan Primordial passes over an opponent with nothing to destroy")
            .seats(3)
            .hand(P0, &[PRIMORDIAL])
            .battlefield(P0, SEVEN_FORESTS)
            .battlefield(P1, &[ISLAND, Card::Mountain])
            .battlefield(P2, &[Prop::Vanilla])
            .library(P0, &[FOREST, FOREST])
            .actions(&[
                ME.casts(PRIMORDIAL),
                Resolve,
                ME.targets(ISLAND),
                Resolve,
                ME.picks_up_to(FOREST),
                THEM.has(Zone::Graveyard, ISLAND, 1),
                ME.controls(FOREST, 8),
            ]),
        // Nothing is destroyed, so X is 0: the library is still searched and shuffled, which
        // the opponent's Trickster sees.
        Scenario::new("Sylvan Primordial shuffles when nothing is destroyed")
            .interaction(&[TRICKSTER])
            .hand(P0, &[PRIMORDIAL])
            .battlefield(P0, SEVEN_FORESTS)
            .battlefield(P1, &[TRICKSTER])
            .library(P0, &[FOREST, FOREST])
            .actions(&[
                ME.casts(PRIMORDIAL),
                Resolve,
                Resolve,
                Resolve,
                THEM.yes(),
                THEM.counters(TRICKSTER, CounterKind::PlusOne, 1),
                ME.controls(FOREST, 7),
            ]),
    ];
}
