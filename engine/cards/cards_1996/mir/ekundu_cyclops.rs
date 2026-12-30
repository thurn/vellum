// Generated from the card store by `just card header`: notes go below the end marker.
//! Ekundu Cyclops {3}{R}
//! Creature — Cyclops, 3/4
//!
//! If a creature you control attacks, this creature also attacks if able.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EkunduCyclops
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttacksIfOthersAttack(this()),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BASE: Scenario = Scenario::new("").battlefield(P0, &[Card::EkunduCyclops, Prop::Vanilla]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Ekundu Cyclops attacks once another creature does")
            .actions(&[
                // The Cyclops is then the only legal completion.
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(Card::EkunduCyclops, 1),
            ]),
        BASE.titled("Ekundu Cyclops stays home while nothing else attacks")
            .actions(&[
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(Card::EkunduCyclops, 0),
                THEM.life(20),
            ]),
        BASE.titled("Ekundu Cyclops may attack by itself")
            .actions(&[
                ME.attacks_with(Card::EkunduCyclops),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(Prop::Vanilla, 0),
                THEM.life(17),
            ]),
    ];
}
