// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion Plans {2}{R}
//! Enchantment
//!
//! All creatures block each combat if able.
//! The attacking player chooses how each creature blocks each combat.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvasionPlans
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksAnyIfAble(permanents(Filter::Types(Types::CREATURE))),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::AttackerChoosesBlocks,
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLANS: &str = Card::InvasionPlans;

    pub const SCENARIOS: &[Scenario] = &[
        // Each of the two has to block, and the attacking player has both block the 0/2.
        Scenario::new("its controller attacks and chooses what each creature blocks")
            .battlefield(P0, &[PLANS, Prop::Vanilla, Prop::ColorlessCreature])
            .battlefield(P1, &[Prop::Flier, Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::ColorlessCreature),
                ME.chooses(DecisionKind::BlockTarget, Prop::ColorlessCreature),
                ME.chooses(DecisionKind::BlockTarget, Prop::ColorlessCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::ColorlessCreature, 0),
            ]),
        // The attacking player changes each turn, whoever controls the enchantment.
        Scenario::new("an opponent who attacks chooses how its controller's creature blocks")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[PLANS, Prop::GreenWhiteCreature])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
                THEM.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
