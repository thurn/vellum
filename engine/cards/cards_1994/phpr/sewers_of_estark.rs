// Generated from the card store by `just card header`: notes go below the end marker.
//! Sewers of Estark {2}{B}{B}
//! Instant
//!
//! Choose target creature. If it's attacking, it can't be blocked this turn. If it's blocking,
//! prevent all combat damage that would be dealt this combat by it and each creature it's blocking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The target and each creature that it is blocking as the spell resolves.
const IT_AND_BLOCKED: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        creature(),
        Filter::InCombatWith(CombatSide::BlockedBy, &target()),
    ])),
);

pub static CARD: CardDef = Printed::SewersOfEstark
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            if_then(
                Condition::Is(target(), Filter::Attacking),
                &change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ),
            if_then(
                Condition::Is(target(), Filter::Blocking),
                &prevent_damage(
                    Recipients::Permanents(IT_AND_BLOCKED),
                    Prevention::AllThisCombat,
                    None,
                    PreventSide::By,
                    true,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).says_each()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEWERS: &str = Card::SewersOfEstark;
    const ASSAULT: &str = Card::RelentlessAssault;
    const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);
    const FOUR_SWAMPS: [&str; 5] = [
        Prop::GreenCreature,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sewers of Estark on an attacker keeps it from being blocked")
            .battlefield(P0, &FOUR_SWAMPS)
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[SEWERS])
            .actions(&[
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                ME.casts(SEWERS),
                ME.targets(Prop::GreenCreature),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
        Scenario::new("Sewers of Estark does nothing to a creature outside combat")
            .battlefield(P0, &FOUR_SWAMPS)
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .hand(P0, &[SEWERS])
            .actions(&[
                ME.casts(SEWERS),
                ME.targets(Prop::GreenCreature),
                Resolve,
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(Prop::GreenCreature, 0),
                THEM.life(20),
            ]),
        // The two deal no damage to each other in this combat, and as usual in the next.
        Scenario::new("Sewers of Estark on a blocker prevents damage for one combat")
            .interaction(&[ASSAULT])
            .battlefield(
                P0,
                &[
                    Prop::GreenCreature,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(
                P1,
                &[
                    Prop::GreenWhiteCreature,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[ASSAULT])
            .hand(P1, &[SEWERS])
            .actions(&[
                TO_COMBAT,
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(Prop::GreenCreature),
                THEM.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.passes(),
                THEM.casts(SEWERS),
                THEM.targets(Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(Prop::GreenCreature, 1),
                THEM.controls(Prop::GreenWhiteCreature, 1),
                ME.casts(ASSAULT),
                Resolve,
                TO_COMBAT,
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(Prop::GreenCreature, 0),
            ]),
    ];
}
