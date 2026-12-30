// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Conscripts {R}
//! Creature — Orc, 2/2
//!
//! This creature can't attack unless at least two other creatures attack.
//! This creature can't block unless at least two other creatures block.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishConscripts
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UnlessOthers {
            attack: true,
            block: true,
            creatures: this(),
            others: 2,
        },
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONSCRIPTS: &str = Card::OrcishConscripts;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Orcish Conscripts stay home beside only one other creature")
            .battlefield(P0, &[CONSCRIPTS, CONSCRIPTS])
            .actions(&[advance_to(1, TurnStep::PostcombatMain), THEM.life(20)]),
        Scenario::new("Three Orcish Conscripts attack together")
            .battlefield(P0, &[CONSCRIPTS, CONSCRIPTS, CONSCRIPTS])
            .actions(&[
                // Once one is declared, all three are the only legal declaration.
                ME.attacks_with(CONSCRIPTS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
            ]),
        Scenario::new("Orcish Conscripts can't block beside only one other blocker")
            .battlefield(P0, &[Prop::Vanilla])
            .battlefield(P1, &[CONSCRIPTS, CONSCRIPTS])
            .actions(&[
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
