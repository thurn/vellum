// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironclaw Curse {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -0/-1.
//! Enchanted creature can't block creatures with power equal to or greater than the enchanted
//! creature's toughness.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronclawCurse
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, -1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::AttachedTo,
                attackers: &Filter::WEAKER_THAN_BLOCKERS_TOUGHNESS,
            },
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// Craw Wurm, a 6/4, with the Curse on it is a 6/3.
    const CURSED: Scenario = Scenario::new("")
        .interaction(&[Card::CrawWurm, Card::HillGiant, Card::BalduvianBears])
        .battlefield(P0, &[Card::HillGiant, Card::BalduvianBears, Card::Mountain])
        .battlefield(P1, &[Card::CrawWurm])
        .hand(P0, &[Card::IronclawCurse]);

    pub const SCENARIOS: &[Scenario] = &[
        CURSED
            .titled(
                "A creature with Ironclaw Curse can't block power equal to its lowered toughness",
            )
            .actions(&[
                ME.casts(Card::IronclawCurse),
                ME.targets(Card::CrawWurm),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::HillGiant),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
        CURSED
            .titled("A creature with Ironclaw Curse blocks power less than its toughness")
            .actions(&[
                ME.casts(Card::IronclawCurse),
                ME.targets(Card::CrawWurm),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::BalduvianBears),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, Card::CrawWurm),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.has(Zone::Graveyard, Card::BalduvianBears, 1),
            ]),
    ];
}
