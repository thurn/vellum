// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Intervention {6}{W}{W}
//! Enchantment
//!
//! This enchantment enters with two intervention counters on it.
//! At the beginning of your upkeep, remove an intervention counter from this enchantment.
//! When you remove the last intervention counter from this enchantment, the game is a draw.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "When you remove the last intervention counter from this enchantment."
const YOU_REMOVE_THE_LAST: &Trigger =
    &Trigger::last_counter_removed(CounterKind::Intervention).whose(Players::You);

pub static CARD: CardDef = Printed::DivineIntervention
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Intervention,
            &Amount::Fixed(2),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&remove_counters(this(), CounterKind::Intervention, 1)),
        Ability::triggered(YOU_REMOVE_THE_LAST).effect(&draw_game()),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DIVINE: &str = Card::DivineIntervention;
    const HEXMAGE: &str = Card::VampireHexmage;
    const LAST: CounterKind = CounterKind::Intervention;

    const ONE_LEFT: &[Permanent] = &[Permanent::new(DIVINE).counters(LAST, 1)];

    /// P0 has the enchantment with one counter left.
    const fn one_left(name: &'static str) -> Scenario {
        Scenario::new(name)
            .permanents(P0, ONE_LEFT)
            .library(P0, &[Card::Plains; 4])
            .library(P1, &[Card::Plains; 4])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("it enters with two counters, and your upkeep removes one")
            .battlefield(P0, &[Card::Plains; 8])
            .hand(P0, &[DIVINE])
            .library(P0, &[Card::Plains; 4])
            .library(P1, &[Card::Plains; 4])
            .actions(&[
                ME.casts(DIVINE),
                Resolve,
                ME.counters(DIVINE, LAST, 2),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.counters(DIVINE, LAST, 1),
                stack(0),
            ]),
        one_left("the game is a draw once your upkeep removes the last counter").actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            stack(1),
            Resolve,
            ends_in_draw(),
        ]),
        one_left("the game is a draw however you remove the last counter")
            .interaction(&[HEXMAGE])
            .battlefield(P0, &[HEXMAGE])
            .actions(&[
                ME.activates(HEXMAGE, 0),
                ME.targets(DIVINE),
                Resolve,
                Resolve,
                ends_in_draw(),
            ]),
        one_left("nothing happens when an opponent removes the last counter")
            .interaction(&[HEXMAGE])
            .battlefield(P1, &[HEXMAGE])
            .actions(&[
                THEM.activates(HEXMAGE, 0),
                THEM.targets(DIVINE),
                ME.counters(DIVINE, LAST, 0),
                stack(0),
                ME.controls(DIVINE, 1),
            ]),
    ];
}
