// Generated from the card store by `just card header`: notes go below the end marker.
//! Echoing Assault {4}{R}
//! Enchantment
//!
//! Creature tokens you control have menace.
//! Whenever you attack a player, choose target nontoken creature that's attacking that player.
//! Create a token that's a copy of that creature, except it's 1/1. The token enters tapped and
//! attacking that player. Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoingAssault
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::triggered(
            &const { Trigger::attack_with(Players::You, Filter::Any, Declared::ANY.at_player()) },
        )
        .target(
            &TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
            ]))
            .attacking_that_player(),
        )
        .effect(&sequence(&[
            create_copies_arriving(
                you(),
                target(),
                Amount::Fixed(1),
                Some(ExceptIx::new(0)),
                &Arrival::attacking_that_player(),
            ),
            delay_with(2, those()),
        ])),
        Ability::triggered(&const { Trigger::step(TurnStep::End, Players::EachPlayer).next() })
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .excepts(&[CopyException(&[CopyChange::PowerToughness(1, 1)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASSAULT: &str = Card::EchoingAssault;
    const ELK: &str = Prop::Vanilla;
    const BEARS: &str = Prop::GreenCreature;
    const FLIER: &str = Prop::Flier;
    const GIANT: &str = Card::HillGiant;
    const WALKER: &str = Prop::Planeswalker;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("only creatures attacking the triggering player can be copied")
                .seats(3)
                .battlefield(P0, &[ASSAULT, ELK, BEARS, FLIER, GIANT])
                .battlefield(P1, &[WALKER])
                .actions(&[
                    ME.attacks_with(ELK),
                    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                    ME.attacks_with(BEARS),
                    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                    ME.attacks_with(FLIER),
                    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                    ME.attacks_with(GIANT),
                    ME.chooses(DecisionKind::AttackTarget, WALKER),
                    ME.chooses(DecisionKind::TriggerOrder, ASSAULT),
                    ME.deciding(DecisionKind::Target, 2),
                    ME.targets(BEARS),
                    Resolve,
                    Resolve,
                    ME.controls(BEARS, 2),
                    ME.controls(FLIER, 2),
                    ME.attacking(BEARS, 2),
                    advance_to(1, TurnStep::PostcombatMain),
                    ME.passes(),
                    ME.chooses(DecisionKind::TriggerOrder, ASSAULT),
                    Resolve,
                    Resolve,
                    advance_to(2, TurnStep::PostcombatMain),
                    ME.controls(BEARS, 1),
                    ME.controls(FLIER, 1),
                ]),
        ];
}
