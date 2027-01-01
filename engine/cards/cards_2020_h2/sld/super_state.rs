// Generated from the card store by `just card header`: notes go below the end marker.
//! Super State {7}
//! Legendary Enchantment — Aura
//!
//! Enchant creature you control
//! Enchanted creature has base power and toughness 9/9 and has flying, first strike, trample, and
//! haste.
//! Whenever enchanted creature deals combat damage to an opponent, it deals that much damage to
//! each other opponent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo};

/// The opponents other than the one dealt combat damage.
const OTHER_OPPONENTS: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

pub static CARD: CardDef = Printed::SuperState
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(9), &Amount::Fixed(9)),
                Modification::AddKeywords(
                    Keywords::FLYING
                        .union(Keywords::FIRST_STRIKE)
                        .union(Keywords::TRAMPLE)
                        .union(Keywords::HASTE),
                ),
            ],
        }),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::DealsDamage {
                    dealing: Dealing::Combat,
                    to: DealtTo::Player,
                    at_least: None,
                    exactly_toughness: false,
                },
                vellum_card::Subject::AttachedTo,
            )
            .whose(Players::EachOpponent),
        )
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: Objects::TriggeredOn,
            to: &Recipients::Players(OTHER_OPPONENTS),
            amount: Amount::Carried,
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The opponent who was not dealt the damage is dealt as much, once")
                .seats(3)
                .hand(P0, &[Card::SuperState])
                .battlefield(
                    P0,
                    &[
                        Prop::GreenCreature,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .actions(&[
                    ME.casts(Card::SuperState),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::GreenCreature),
                    ME.answers(
                        DecisionKind::AttackTarget,
                        Pick::Player {
                            player: THEM.seat(),
                        },
                    ),
                    advance_to(1, TurnStep::PostcombatMain),
                    ME.life(20),
                    THEM.life(11),
                    Player(P2).life(11),
                ]),
        ];
}
