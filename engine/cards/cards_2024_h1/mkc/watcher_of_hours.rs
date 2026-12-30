// Generated from the card store by `just card header`: notes go below the end marker.
//! Watcher of Hours {5}{U}
//! Creature — Sphinx, 6/6
//!
//! Flying, ward {3}
//! Whenever you remove a time counter from this card while it's exiled, surveil 1.
//! Suspend 6—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it
//! with six time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, ZoneSet};

pub static CARD: CardDef = Printed::WatcherOfHours
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::triggered(
            &Trigger::each_counter_removed(CounterKind::Time, Subject::This).whose(Players::You),
        )
        .in_zones(ZoneSet::of(Zone::Exile))
        .effect(&surveil(you(), 1)),
        Ability::suspend(6, mana("{1}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WATCHER: &str = Card::WatcherOfHours;
    const SPIN: &str = Card::Clockspinning;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Only the time counter its owner removes makes them surveil")
                .interaction(&[SPIN])
                .battlefield(P0, &[Card::Island; 2])
                .hand(P0, &[WATCHER])
                .library(P0, &[Card::Forest, Card::Plains])
                .battlefield(P1, &[Card::Island])
                .hand(P1, &[SPIN])
                .actions(&[
                    ME.activates(WATCHER, 2),
                    THEM.casts(SPIN),
                    THEM.targets(WATCHER),
                    Resolve,
                    THEM.answers(DecisionKind::YesNo, Pick::No),
                    // The opponent removed that counter, so nothing triggered.
                    stack(0),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    stack(1),
                    Resolve,
                    ME.picks_up_to(Card::Forest),
                    ME.has(Zone::Graveyard, Card::Forest, 1),
                ]),
        ];
}
