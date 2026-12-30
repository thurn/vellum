// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaosphere {2}{R}
//! World Enchantment
//!
//! Creatures with flying can block only creatures with flying.
//! Creatures without flying have reach. (They can block creatures with flying.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chaosphere
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ])),
                attackers: &Filter::Keywords(Keywords::FLYING),
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::REACH)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BASE: Scenario = Scenario::new("").battlefield(P0, &[Card::Chaosphere]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("A creature without flying blocks one with flying through Chaosphere")
            .battlefield(P0, &[Card::Chaosphere, Prop::Flier])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(Prop::Flier),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        BASE.titled("A creature given flying after Chaosphere entered can't block on the ground")
            .interaction(&[Card::Jump])
            .battlefield(P0, &[Card::Chaosphere, Prop::Vanilla, Card::Island])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::Jump])
            .actions(&[
                ME.casts(Card::Jump),
                ME.targets(Prop::GreenCreature),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
