// Generated from the card store by `just card header`: notes go below the end marker.
//! Okk {1}{R}
//! Creature — Goblin, 4/4
//!
//! This creature can't attack unless a creature with greater power also attacks.
//! This creature can't block unless a creature with greater power also blocks.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Okk
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UnlessGreaterPower {
            attack: true,
            block: true,
            creatures: Objects::This,
        },
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Okk attacks only with a creature of greater power")
            .interaction(&[Card::CrawWurm])
            .battlefield(P0, &[Card::Okk, Card::CrawWurm])
            .actions(&[
                // Once Okk is chosen, Craw Wurm is the only legal completion and attacks too.
                ME.attacks_with(Card::Okk),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(10),
            ]),
        Scenario::new("Two Okks with equal power cannot attack together")
            .battlefield(P0, &[Card::Okk, Card::Okk])
            .actions(&[advance_to(1, TurnStep::PostcombatMain), THEM.life(20)]),
        Scenario::new("Okk blocks when a creature with greater power also blocks")
            .interaction(&[Card::CrawWurm])
            .battlefield(P0, &[Card::CrawWurm, Prop::Vanilla])
            .battlefield(P1, &[Card::Okk, Card::CrawWurm])
            .actions(&[
                ME.attacks_with(Card::CrawWurm),
                ME.attacks_with(Prop::Vanilla),
                // Once Okk is chosen, Craw Wurm is the only legal completion and blocks too.
                THEM.chooses(DecisionKind::Blocker, Card::Okk),
                THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                THEM.chooses(DecisionKind::BlockTarget, Card::CrawWurm),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];
}
