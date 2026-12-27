// Generated from the card store by `just card header`: notes go below the end marker.
//! Concussive Bolt {3}{R}{R}
//! Sorcery
//!
//! Concussive Bolt deals 4 damage to target player or planeswalker.
//! Metalcraft — If you control three or more artifacts, creatures controlled by that player or by
//! that planeswalker's controller can't block this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::SpecIx;

use crate::prelude::*;

/// The creatures of the player the rule change is for.
const THEIR_CREATURES: Governed = Governed::Block(permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::ConcussiveBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            deal_damage_to_any_target(4),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                // Only one of the two names anyone: a player has no controller.
                &sequence(&[
                    change_rule(
                        &RuleChange {
                            players: Players::Target(SpecIx::new(0)),
                            what: THEIR_CREATURES,
                            when: When::Never,
                        },
                        Duration::EndOfTurn,
                    ),
                    change_rule(
                        &RuleChange {
                            players: controller_of(target()),
                            what: THEIR_CREATURES,
                            when: When::Never,
                        },
                        Duration::EndOfTurn,
                    ),
                ]),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Metalcraft")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOLT: &str = Card::ConcussiveBolt;
    const MOUNTAIN: &str = Card::Mountain;
    const ISLAND: &str = Card::Island;
    const ARTIFACT: &str = Prop::Artifact;
    const ATTACKER: &str = Prop::GreenWhiteCreature;
    const BLOCKER: &str = Prop::Vanilla;
    const LATE: &str = Prop::FlashCreature;

    const METALCRAFT: &[&str] = &[
        MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ATTACKER, ARTIFACT, ARTIFACT, ARTIFACT,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: "the set of affected creatures isn't locked in as the spell resolves".
        Scenario::new("With three artifacts, even a later creature of the target can't block")
            .hand(P0, &[BOLT])
            .battlefield(P0, METALCRAFT)
            .battlefield(P1, &[BLOCKER, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[LATE])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(16),
                ME.passes(),
                THEM.casts(LATE),
                THEM.controls(LATE, 1),
                ME.attacks_with(ATTACKER),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(13),
                ME.controls(ATTACKER, 1),
            ]),
        Scenario::new("With three artifacts, the planeswalker's controller can't block")
            .hand(P0, &[BOLT])
            .battlefield(P0, METALCRAFT)
            .battlefield(P1, &[BLOCKER, ISLAND])
            .permanents(
                P1,
                &[Permanent::new(Prop::Planeswalker).counters(CounterKind::Loyalty, 3)],
            )
            .actions(&[
                ME.casts(BOLT),
                ME.targets(Prop::Planeswalker),
                Resolve,
                THEM.controls(Prop::Planeswalker, 0),
                THEM.life(20),
                ME.passes(),
                ME.attacks_with(ATTACKER),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
                THEM.controls(BLOCKER, 1),
            ]),
        Scenario::new("With two artifacts, the targeted player can block")
            .hand(P0, &[BOLT])
            .battlefield(
                P0,
                &[
                    MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ATTACKER, ARTIFACT, ARTIFACT,
                ],
            )
            .battlefield(P1, &[BLOCKER])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.passes(),
                ME.attacks_with(ATTACKER),
                THEM.chooses(DecisionKind::Blocker, BLOCKER),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
    ];
}
